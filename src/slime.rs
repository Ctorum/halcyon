//! Slime: vagueia, pula na direção do personagem, apanha, voa quando lançado, morre e volta depois.
//! Também resolve os golpes (`Strike`) em dano, impacto, número, empurrão e espadas de luz.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    Step,
    assets::Art,
    fx::{self, Dt, Feel},
    level::{self, Level, TILE},
    player::Player,
};

const HEALTH: i32 = 160;
const FEET: Vec2 = Vec2::new(7.0, 4.0);
const SIGHT: f32 = 130.0;
const RESPAWN: f32 = 10.0;
const GRAVITY: f32 = 620.0;
const LAUNCH: f32 = 230.0;
/// Base do slime a 28 px do topo do quadro de 32.
const ANCHOR: Anchor = Anchor(Vec2::new(0.0, -12.0 / 32.0));

const SPAWNS: &[(f32, f32)] = &[
    (19.0, 24.0),
    (29.0, 24.0),
    (24.0, 29.0),
    (12.0, 26.0),
    (36.0, 26.0),
    (21.0, 12.5),
    (28.0, 12.5),
    (10.0, 8.0),
];

/// Um golpe a ser resolvido.
#[derive(Message, Clone, Copy)]
pub enum Strike {
    /// Golpe `step` (0-5) do combo de seis: 0 kesa, 1 gyaku-kesa, 2 varrida, 3 giro, 4 corte de cima, 5 estocada que empurra.
    Blade {
        from: Vec2,
        aim: Vec2,
        step: usize,
        imbued: bool,
    },
    /// Golpe logo após o dash: corta de baixo para cima e lança o inimigo ao ar.
    Rise { from: Vec2, aim: Vec2, imbued: bool },
    /// Espada de luz que chega ao alvo.
    Sword { at: Vec2 },
    Pillar { at: Vec2 },
}

/// (alcance, abertura em graus para cada lado), por golpe do combo
const BLADE_REACH: [(f32, f32); 6] = [(38.0, 80.0), (38.0, 80.0), (44.0, 110.0), (40.0, 180.0), (46.0, 40.0), (56.0, 30.0)];
const BLADE_POWER: [i32; 6] = [10, 11, 13, 15, 18, 26];

impl Strike {
    pub fn reaches(&self, target: Vec2) -> bool {
        let cone = |from: Vec2, aim: Vec2, range: f32, spread: f32| {
            let to = target - from;
            to.length() <= 10.0 || to.length() <= range && aim.angle_to(to).abs() <= spread.to_radians()
        };
        match *self {
            Strike::Blade { from, aim, step, .. } => cone(from, aim, BLADE_REACH[step].0, BLADE_REACH[step].1),
            Strike::Rise { from, aim, .. } => cone(from, aim, 44.0, 100.0),
            Strike::Sword { at } => target.distance(at) <= 22.0,
            Strike::Pillar { at } => {
                // área achatada, como o anel no chão
                let d = target - at;
                Vec2::new(d.x, d.y * 2.0).length() <= 38.0
            }
        }
    }

    /// Dano antes da variação e do crítico.
    pub fn power(&self) -> i32 {
        let light = |base: i32, imbued: bool| if imbued { base * 8 / 5 } else { base };
        match *self {
            Strike::Blade { step, imbued, .. } => light(BLADE_POWER[step], imbued),
            Strike::Rise { imbued, .. } => light(20, imbued),
            Strike::Sword { .. } => 18,
            Strike::Pillar { .. } => 48,
        }
    }

    /// Velocidade do empurrão: leve em todo golpe, forte na estocada final.
    fn shove(&self) -> f32 {
        match *self {
            Strike::Blade { step: 5, .. } => 210.0,
            Strike::Blade { .. } => 30.0,
            Strike::Rise { .. } => 20.0,
            Strike::Sword { .. } => 0.0,
            Strike::Pillar { .. } => 90.0,
        }
    }

    fn launches(&self) -> bool {
        matches!(self, Strike::Rise { .. })
    }

    /// Estocada final e golpe ascendente, quando imbuídos, chamam duas espadas de luz.
    fn summons_swords(&self) -> bool {
        matches!(self, Strike::Blade { step: 5, imbued: true, .. } | Strike::Rise { imbued: true, .. })
    }

    fn is_light(&self) -> bool {
        !matches!(self, Strike::Blade { imbued: false, .. } | Strike::Rise { imbued: false, .. })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Idle,
    Hop,
    Hurt,
    Air,
    Dying,
    Gone,
}

#[derive(Component)]
pub struct Slime {
    pub pos: Vec2,
    home: Vec2,
    health: i32,
    state: State,
    t: f32,
    velocity: Vec2,
    seed: u32,
    /// altura do corpo acima do chão (px) e velocidade vertical
    pub height: f32,
    vz: f32,
}

impl Slime {
    pub fn alive(&self) -> bool {
        !matches!(self.state, State::Dying | State::Gone)
    }

    fn enter(&mut self, state: State) {
        self.state = state;
        self.t = 0.0;
    }

    /// Sorteio simples e próprio de cada slime.
    fn roll(&mut self, n: u32) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed % n
    }

    /// Aplica um golpe; devolve (dano, crítico).
    fn take(&mut self, strike: &Strike) -> (i32, bool) {
        let crit = self.roll(100) < 15;
        let mut amount = strike.power() + self.roll(5) as i32 - 2;
        if crit {
            amount = amount * 9 / 5;
        }
        self.health -= amount;
        let from = match *strike {
            Strike::Blade { from, .. } | Strike::Rise { from, .. } => from,
            Strike::Sword { at } | Strike::Pillar { at } => at,
        };
        let away = (self.pos - from).normalize_or(Vec2::NEG_Y);
        if strike.shove() > 0.0 {
            self.velocity = away * strike.shove();
        }
        if strike.launches() {
            self.vz = LAUNCH;
            self.height = self.height.max(0.5);
        }
        if self.health <= 0 {
            self.enter(State::Dying);
        } else if strike.launches() {
            self.enter(State::Air);
        } else if self.state == State::Air {
            // já no ar: cada golpe mantém no ar um pouco mais
            self.vz = self.vz.max(110.0);
        } else {
            self.enter(State::Hurt);
        }
        (amount, crit)
    }
}

/// Espada de luz a caminho de um slime.
#[derive(Component)]
struct Flight {
    target: Entity,
    dir: usize,
    delay: f32,
    t: f32,
}

const FLIGHT_TIME: f32 = 0.13;
const FLIGHT_DISTANCE: f32 = 96.0;

#[derive(Component)]
struct Shadow(Entity);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn)
        .add_systems(Update, think.in_set(Step::Act))
        .add_systems(Update, (hit, fly).chain().in_set(Step::Resolve))
        .add_systems(Update, draw.in_set(Step::Draw));
}

fn spawn(mut commands: Commands, art: Res<Art>) {
    // na floresta, ao longo da trilha
    let forest = [38, 43, 48, 53].map(|row| (level::path_col(row) as f32, row as f32));
    for (i, (col, row)) in SPAWNS.iter().copied().chain(forest).enumerate() {
        let home = level::world(col * TILE, row * TILE);
        let id = commands
            .spawn((
                Slime {
                    pos: home,
                    home,
                    health: HEALTH,
                    state: State::Idle,
                    t: i as f32 * 0.17,
                    velocity: Vec2::ZERO,
                    seed: 0x9e37_79b9 ^ ((i as u32 + 1) * 2_654_435),
                    height: 0.0,
                    vz: 0.0,
                },
                art.slime.sprite(0),
                ANCHOR,
                Transform::from_translation(home.extend(level::depth(home.y))),
            ))
            .id();
        commands.spawn((
            Sprite::from_color(Color::srgba(0.05, 0.04, 0.1, 0.35), Vec2::new(14.0, 5.0)),
            Transform::from_translation(home.extend(level::depth(home.y) - 0.0004)),
            Shadow(id),
        ));
    }
}

fn think(dt: Res<Dt>, level: Res<Level>, player: Option<Single<&Player>>, mut slimes: Query<&mut Slime>) {
    let dt = dt.0;
    let target = player.map(|p| p.pos);
    for mut s in &mut slimes {
        s.t += dt;
        if s.height > 0.0 {
            s.vz -= GRAVITY * dt;
            s.height += s.vz * dt;
            if s.height <= 0.0 {
                s.height = 0.0;
                s.vz = 0.0;
                if s.state == State::Air {
                    s.enter(State::Idle);
                }
            }
        }
        match s.state {
            State::Idle => {
                if s.t > 0.7 {
                    let chase = target
                        .map(|p| p - s.pos)
                        .filter(|d| d.length() < SIGHT && d.length() > 14.0);
                    let toward = match chase {
                        Some(d) => d.normalize(),
                        None => {
                            let angle = s.roll(360) as f32;
                            let home = s.home - s.pos;
                            if home.length() > 48.0 {
                                home.normalize()
                            } else {
                                Vec2::from_angle(angle.to_radians())
                            }
                        }
                    };
                    s.velocity = toward * if chase.is_some() { 52.0 } else { 30.0 };
                    s.enter(State::Hop);
                }
            }
            State::Hop => {
                // só se move enquanto está no ar
                if (0.08..0.4).contains(&s.t) {
                    s.pos = level.slide(s.pos, s.velocity * dt, FEET);
                }
                if s.t > 0.48 {
                    s.enter(State::Idle);
                }
            }
            State::Hurt | State::Dying | State::Air => {
                s.velocity *= (1.0 - 8.0 * dt).max(0.0);
                s.pos = level.slide(s.pos, s.velocity * dt, FEET);
                if s.state == State::Hurt && s.t > 0.28 {
                    s.enter(State::Idle);
                } else if s.state == State::Dying && s.t > 0.55 && s.height == 0.0 {
                    s.enter(State::Gone);
                }
            }
            State::Gone => {
                if s.t > RESPAWN {
                    s.pos = s.home;
                    s.health = HEALTH;
                    s.enter(State::Idle);
                }
            }
        }
    }
}

fn hit(
    mut commands: Commands,
    art: Res<Art>,
    mut feel: ResMut<Feel>,
    mut strikes: MessageReader<Strike>,
    mut slimes: Query<(Entity, &mut Slime)>,
) {
    for strike in strikes.read() {
        for (entity, mut s) in &mut slimes {
            if !s.alive() || !strike.reaches(s.pos) {
                continue;
            }
            let (amount, crit) = s.take(strike);
            let body = s.pos + Vec2::new(0.0, 8.0 + s.height);
            let at = body.extend(level::depth(s.pos.y) + 0.005);
            let light = strike.is_light();
            if light {
                fx::one_shot(&mut commands, &art.impact_light, 6, 0.05, at, false);
            } else {
                fx::one_shot(&mut commands, &art.impact, 5, 0.05, at, false);
            }
            let color = match (strike, crit) {
                (_, true) => Color::srgb(1.0, 0.62, 0.3),
                (Strike::Pillar { .. }, _) => Color::srgb(1.0, 0.85, 0.52),
                _ if light => Color::srgb(0.6, 1.0, 0.93),
                _ => Color::WHITE,
            };
            fx::damage_number(&mut commands, &art, amount.max(0) as u32, body + Vec2::new(0.0, 14.0), color, crit);
            let finisher = matches!(strike, Strike::Blade { step: 5, .. } | Strike::Rise { .. });
            feel.hit(if crit || finisher { 2.0 } else { 1.0 });
            if strike.summons_swords() {
                for n in 0..2 {
                    let dir = s.roll(8) as usize;
                    commands.spawn((
                        art.sword_light.sprite(dir),
                        Visibility::Hidden,
                        Transform::default(),
                        Flight {
                            target: entity,
                            dir,
                            delay: 0.14 + 0.2 * n as f32,
                            t: 0.0,
                        },
                    ));
                }
            }
        }
    }
}

/// Cada espada espera, atravessa o ar até o alvo (que pode ter sido empurrado) e então causa o golpe.
fn fly(
    mut commands: Commands,
    dt: Res<Dt>,
    mut strikes: MessageWriter<Strike>,
    slimes: Query<&Slime>,
    mut swords: Query<(Entity, &mut Flight, &mut Transform, &mut Visibility)>,
) {
    for (entity, mut flight, mut transform, mut visible) in &mut swords {
        let Ok(target) = slimes.get(flight.target) else {
            commands.entity(entity).despawn();
            continue;
        };
        if flight.delay > 0.0 {
            flight.delay -= dt.0;
            continue;
        }
        flight.t += dt.0;
        let goal = target.pos + Vec2::new(0.0, 8.0 + target.height);
        let k = (flight.t / FLIGHT_TIME).min(1.0);
        let angle = (flight.dir as f32 * 45.0).to_radians();
        // o sprite aponta (no mundo do Bevy, y para cima) para onde viaja
        let travel = Vec2::new(angle.cos(), -angle.sin());
        let at = goal - travel * FLIGHT_DISTANCE * (1.0 - k * k);
        transform.translation = at.round().extend(60.0);
        *visible = Visibility::Inherited;
        if k >= 1.0 {
            strikes.write(Strike::Sword { at: target.pos });
            commands.entity(entity).despawn();
        }
    }
}

/// Quadros da folha: 0-3 parado, 4-9 pulo, 10-11 atingido, 12-16 morte.
fn draw(
    mut slimes: Query<(&Slime, &mut Sprite, &mut Transform, &mut Visibility), Without<Shadow>>,
    mut shadows: Query<(&Shadow, &mut Transform, &mut Visibility), Without<Slime>>,
    owners: Query<&Slime>,
) {
    for (s, mut sprite, mut transform, mut visibility) in &mut slimes {
        let index = match s.state {
            State::Idle => (s.t / 0.17) as usize % 4,
            State::Hop => 4 + ((s.t / 0.08) as usize).min(5),
            State::Hurt => 10 + (s.t > 0.09) as usize,
            State::Air => 7,
            State::Dying => 12 + ((s.t / 0.11) as usize).min(4),
            State::Gone => 16,
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = index;
        }
        sprite.flip_x = s.velocity.x < 0.0;
        transform.translation = (s.pos + Vec2::new(0.0, s.height)).round().extend(level::depth(s.pos.y));
        *visibility = if s.state == State::Gone {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    for (shadow, mut transform, mut visibility) in &mut shadows {
        let Ok(s) = owners.get(shadow.0) else { continue };
        // a sombra fica no chão e encolhe com a altura
        let scale = (1.0 - s.height / 90.0).max(0.4);
        transform.translation = (s.pos + Vec2::new(0.0, 1.0)).round().extend(level::depth(s.pos.y) - 0.0004);
        transform.scale = Vec3::new(scale, scale, 1.0);
        *visibility = if s.state == State::Gone {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blade(step: usize, imbued: bool) -> Strike {
        Strike::Blade {
            from: Vec2::ZERO,
            aim: Vec2::X,
            step,
            imbued,
        }
    }

    fn slime(pos: Vec2) -> Slime {
        Slime {
            pos,
            home: Vec2::ZERO,
            health: HEALTH,
            state: State::Idle,
            t: 0.0,
            velocity: Vec2::ZERO,
            seed: 7,
            height: 0.0,
            vz: 0.0,
        }
    }

    #[test]
    fn blades_hit_in_front_the_spin_hits_all_around_and_the_thrust_reaches_furthest() {
        assert!(blade(0, false).reaches(Vec2::new(30.0, 0.0)));
        assert!(!blade(0, false).reaches(Vec2::new(-30.0, 0.0)));
        assert!(!blade(0, false).reaches(Vec2::new(46.0, 0.0)));
        assert!(blade(3, false).reaches(Vec2::new(-30.0, 0.0)), "o giro pega atrás");
        assert!(blade(5, false).reaches(Vec2::new(54.0, 0.0)));
        assert!(!blade(5, false).reaches(Vec2::new(10.0, 28.0)));
    }

    #[test]
    fn imbued_hits_harder_and_enough_damage_kills() {
        assert!(blade(0, true).power() > blade(0, false).power());
        let mut s = slime(Vec2::new(20.0, 0.0));
        let pillar = Strike::Pillar { at: s.pos };
        let (first, _) = s.take(&pillar);
        assert!(first >= 46 && s.alive());
        for _ in 0..3 {
            s.take(&pillar);
        }
        assert!(!s.alive());
    }

    #[test]
    fn last_hit_pushes_the_rise_launches_and_only_imbued_finishers_call_swords() {
        let mut pushed = slime(Vec2::new(30.0, 0.0));
        pushed.take(&blade(5, false));
        assert!(pushed.velocity.x > 150.0 && pushed.height == 0.0);
        let mut flung = slime(Vec2::new(30.0, 0.0));
        flung.take(&Strike::Rise { from: Vec2::ZERO, aim: Vec2::X, imbued: false });
        assert_eq!(flung.state, State::Air);
        assert!(flung.vz > 0.0);
        assert!(blade(5, true).summons_swords() && !blade(5, false).summons_swords() && !blade(4, true).summons_swords());
        assert!(Strike::Rise { from: Vec2::ZERO, aim: Vec2::X, imbued: true }.summons_swords());
    }
}
