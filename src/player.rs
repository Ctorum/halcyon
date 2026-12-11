//! Personagem: movimento em 8 direções, dash, combo de 6 golpes, golpe ascendente após o dash, katana imbuída e pilar de luz.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    Step, WorldCamera,
    assets::Art,
    fx::{self, Dt, Feel, Ghost},
    keys::{self, Keys},
    level::{self, Level, TILE},
    slime::{Slime, Strike},
};

const RUN_SPEED: f32 = 92.0;
const DASH_SPEED: f32 = 330.0;
const DASH_TIME: f32 = 0.18;
const DASH_COOLDOWN: f32 = 0.45;
const IMBUE_TIME: f32 = 8.0;
const IMBUE_COOLDOWN: f32 = 12.0;
const PILLAR_COOLDOWN: f32 = 3.0;
/// Quanto o pilar procura um alvo sozinho.
const PILLAR_RANGE: f32 = 150.0;
const FEET: Vec2 = Vec2::new(5.0, 3.0);
/// Pés dentro do quadro de 64x64.
const ANCHOR: Anchor = Anchor(Vec2::new(0.0, -27.0 / 64.0));

/// Duração dos cinco quadros de cada golpe: preparo, golpe, impacto, seguimento, recuo.
const COMBO: [[f32; 5]; 6] = [
    [0.07, 0.05, 0.05, 0.05, 0.07],
    [0.07, 0.05, 0.05, 0.05, 0.07],
    [0.09, 0.05, 0.06, 0.06, 0.08],
    [0.08, 0.06, 0.06, 0.06, 0.08],
    [0.10, 0.05, 0.07, 0.07, 0.09],
    [0.12, 0.05, 0.08, 0.08, 0.12],
];
/// Quanto o corpo avança em cada golpe (px/s durante o golpe e o impacto).
const LUNGE: [f32; 6] = [50.0, 50.0, 50.0, 0.0, 60.0, 130.0];
/// Golpe ascendente após o dash.
const RISE: [f32; 5] = [0.06, 0.05, 0.06, 0.07, 0.10];
/// Janela depois do dash em que o ataque vira golpe ascendente.
const RISE_WINDOW: f32 = 0.3;
/// Colunas da folha de ações.
const COL_DASH: usize = 30;
const COL_IMBUE: usize = 32;
const COL_PILLAR: usize = 36;
const COL_RISE: usize = 40;
const ACTION_COLS: usize = 45;
const CAST_FRAME: f32 = 0.1;

/// Direção de 8 vias: coluna da folha (S, SE, L, NE, N) e espelhamento.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Facing {
    pub row: usize,
    pub flip: bool,
}

impl Facing {
    /// `dir` no mundo do Bevy (y para cima).
    pub fn from(dir: Vec2) -> Facing {
        let octant = (dir.y.atan2(dir.x) / std::f32::consts::FRAC_PI_4).round() as i32;
        let (row, flip) = match octant.rem_euclid(8) {
            0 => (2, false),
            1 => (3, false),
            2 => (4, false),
            3 => (3, true),
            4 => (2, true),
            5 => (1, true),
            6 => (0, false),
            _ => (1, false),
        };
        Facing { row, flip }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Move,
    Dash,
    Attack(usize),
    /// golpe ascendente logo após o dash: lança o inimigo ao ar
    Rise,
    Imbue,
    Pillar,
}

#[derive(Component)]
pub struct Player {
    pub hero: usize,
    pub pos: Vec2,
    pub aim: Vec2,
    pub action: Action,
    /// tempo desde o começo da ação (ou de animação, andando)
    pub t: f32,
    moving: bool,
    queued: bool,
    fired: bool,
    ghost_timer: f32,
    pub imbued: f32,
    since_dash: f32,
    pub cd_dash: f32,
    pub cd_imbue: f32,
    pub cd_pillar: f32,
}

#[derive(Component)]
struct Glow;
#[derive(Component)]
struct Aura;

/// Pilar a caminho: bate quando o contador zera.
#[derive(Component)]
struct Falling {
    left: f32,
    at: Vec2,
}

#[derive(Component)]
struct Hud;
#[derive(Component)]
struct Title;

pub fn plugin(app: &mut App) {
    app.add_message::<Strike>()
        .add_systems(Startup, title)
        .add_systems(
            Update,
            (choose, control, pillar_lands).chain().in_set(Step::Act),
        )
        .add_systems(Update, (draw, camera, hud).in_set(Step::Draw));
}

fn start_position() -> Vec2 {
    level::start()
}

fn title(mut commands: Commands, art: Res<Art>) {
    let at = start_position();
    let mut ids = vec![
        fx::text(&mut commands, &art, "HALCYON", (at + Vec2::new(0.0, 96.0)).extend(60.0), 3.0, Color::srgb(0.77, 1.0, 0.94)),
        fx::text(&mut commands, &art, "1 - ELA      2 - ELE", (at + Vec2::new(0.0, -34.0)).extend(60.0), 1.0, Color::WHITE),
        fx::text(&mut commands, &art, "ESCOLHA QUEM VAI SUBIR AO TEMPLO", (at + Vec2::new(0.0, 66.0)).extend(60.0), 1.0, Color::srgb(1.0, 0.85, 0.52)),
    ];
    for (hero, x) in [(0, -40.0), (1, 40.0)] {
        ids.push(
            commands
                .spawn((
                    art.heroes[hero].base.sprite(0),
                    ANCHOR,
                    Transform::from_translation((at + Vec2::new(x, -14.0)).extend(50.0)),
                ))
                .id(),
        );
    }
    for id in ids {
        commands.entity(id).insert(Title);
    }
}

fn choose(
    mut commands: Commands,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    art: Res<Art>,
    player: Query<(), With<Player>>,
    title: Query<Entity, With<Title>>,
) {
    let hero = if keys.just_pressed(KeyCode::Digit1) {
        0
    } else if keys.just_pressed(KeyCode::Digit2) {
        1
    } else {
        return;
    };
    if !player.is_empty() {
        return;
    }
    for entity in &title {
        commands.entity(entity).despawn();
    }
    // a mesma tecla é a habilidade 1/2: não deixar valer duas vezes
    keys.clear_just_pressed(if hero == 0 { KeyCode::Digit1 } else { KeyCode::Digit2 });
    let glow = commands
        .spawn((art.heroes[hero].base_glow.sprite(0), ANCHOR, Transform::from_xyz(0.0, 0.0, 0.0001), Visibility::Hidden, Glow))
        .id();
    let aura = commands
        .spawn((art.aura.sprite(0), ANCHOR, Transform::from_xyz(0.0, 0.0, 0.0002), Visibility::Hidden, Aura))
        .id();
    let pos = start_position();
    commands
        .spawn((
            Player {
                hero,
                pos,
                aim: Vec2::NEG_Y,
                action: Action::Move,
                t: 0.0,
                moving: false,
                queued: false,
                fired: false,
                ghost_timer: 0.0,
                imbued: 0.0,
                since_dash: 9.0,
                cd_dash: 0.0,
                cd_imbue: 0.0,
                cd_pillar: 0.0,
            },
            art.heroes[hero].base.sprite(0),
            ANCHOR,
            Transform::from_translation(pos.extend(level::depth(pos.y))),
        ))
        .add_children(&[glow, aura]);
}

fn direction(input: &ButtonInput<KeyCode>, binds: &Keys) -> Vec2 {
    let axis = |neg: &[KeyCode], pos: &[KeyCode]| keys::pressed(input, pos) as i32 as f32 - keys::pressed(input, neg) as i32 as f32;
    Vec2::new(axis(&binds.left, &binds.right), axis(&binds.down, &binds.up)).normalize_or_zero()
}

impl Player {
    fn start(&mut self, action: Action) {
        self.action = action;
        self.t = 0.0;
        self.fired = false;
        self.queued = false;
        self.moving = false;
    }
}

#[allow(clippy::too_many_arguments)]
fn control(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    binds: Res<Keys>,
    mouse: Res<ButtonInput<MouseButton>>,
    dt: Res<Dt>,
    art: Res<Art>,
    level: Res<Level>,
    mut strikes: MessageWriter<Strike>,
    mut feel: ResMut<Feel>,
    player: Option<Single<(&mut Player, &Sprite)>>,
    slimes: Query<&Slime>,
) {
    let Some(player) = player else { return };
    let (mut player, sprite) = player.into_inner();
    let p: &mut Player = &mut player;
    let dt = dt.0;
    let input = direction(&keys, &binds);
    let attack = keys::just_pressed(&keys, &binds.attack) || mouse.just_pressed(MouseButton::Left);
    let dash = keys::just_pressed(&keys, &binds.dash);
    p.t += dt;
    p.since_dash += dt;
    for timer in [&mut p.imbued, &mut p.cd_dash, &mut p.cd_imbue, &mut p.cd_pillar] {
        *timer = (*timer - dt).max(0.0);
    }

    // o dash interrompe qualquer coisa
    if dash && p.cd_dash == 0.0 && p.action != Action::Dash {
        if input != Vec2::ZERO {
            p.aim = input;
        }
        p.start(Action::Dash);
        p.cd_dash = DASH_COOLDOWN;
        p.ghost_timer = 0.0;
        let at = p.pos.extend(level::depth(p.pos.y) - 0.0005) + Vec3::Y * 8.0;
        fx::one_shot(&mut commands, &art.dust, 4, 0.07, at, p.aim.x < 0.0);
    }

    match p.action {
        Action::Move => {
            let was = p.moving;
            p.moving = input != Vec2::ZERO;
            if was != p.moving {
                p.t = 0.0;
            }
            if p.moving {
                p.aim = input;
                p.pos = level.slide(p.pos, input * RUN_SPEED * dt, FEET);
            }
            if attack {
                if input != Vec2::ZERO {
                    p.aim = input;
                }
                p.start(if p.since_dash < RISE_WINDOW { Action::Rise } else { Action::Attack(0) });
            } else if keys::just_pressed(&keys, &binds.skills[0]) && p.cd_imbue == 0.0 {
                p.start(Action::Imbue);
            } else if keys::just_pressed(&keys, &binds.skills[1]) && p.cd_pillar == 0.0 {
                // mira o slime mais próximo antes de erguer o braço
                if let Some(target) = nearest(&slimes, p.pos) {
                    p.aim = (target - p.pos).normalize_or(p.aim);
                }
                p.start(Action::Pillar);
            }
        }
        Action::Dash => {
            let delta = p.aim * DASH_SPEED * dt;
            p.pos = level.slide(p.pos, delta, FEET);
            p.ghost_timer -= dt;
            if p.ghost_timer <= 0.0 && dt > 0.0 {
                p.ghost_timer = 0.035;
                commands.spawn((
                    sprite.clone(),
                    ANCHOR,
                    Transform::from_translation(p.pos.round().extend(level::depth(p.pos.y) - 0.0005)),
                    Ghost(0.22),
                ));
            }
            if attack {
                p.start(Action::Rise);
            } else if p.t >= DASH_TIME {
                p.since_dash = 0.0;
                p.start(Action::Move);
            }
        }
        Action::Attack(n) => {
            let times = COMBO[n];
            let total: f32 = times.iter().sum();
            if attack && p.t > times[0] {
                p.queued = true;
            }
            // passo à frente no golpe
            if p.t > times[0] && p.t < times[0] + times[1] + times[2] {
                let delta = p.aim * LUNGE[n] * dt;
                p.pos = level.slide(p.pos, delta, FEET);
            }
            if !p.fired && p.t >= times[0] {
                p.fired = true;
                let imbued = p.imbued > 0.0;
                let facing = Facing::from(p.aim);
                let centre = p.pos + Vec2::new(0.0, 22.0);
                fx::one_shot(
                    &mut commands,
                    &art.slash[imbued as usize][n][facing.row],
                    4,
                    0.05,
                    centre.extend(level::depth(p.pos.y) + 0.002),
                    facing.flip,
                );
                strikes.write(Strike::Blade {
                    from: p.pos,
                    aim: p.aim,
                    step: n,
                    imbued,
                });
            }
            let chain = p.queued && n < 5 && p.t >= times[0] + times[1] + times[2] * 0.5;
            if chain {
                if input != Vec2::ZERO {
                    p.aim = input;
                }
                p.start(Action::Attack(n + 1));
            } else if p.t >= total {
                p.start(Action::Move);
            }
        }
        Action::Rise => {
            let total: f32 = RISE.iter().sum();
            if p.t > RISE[0] && p.t < RISE[0] + RISE[1] + RISE[2] {
                p.pos = level.slide(p.pos, p.aim * 120.0 * dt, FEET);
            }
            if !p.fired && p.t >= RISE[0] {
                p.fired = true;
                let imbued = p.imbued > 0.0;
                let facing = Facing::from(p.aim);
                let centre = p.pos + Vec2::new(0.0, 22.0);
                fx::one_shot(
                    &mut commands,
                    &art.slash[imbued as usize][6][facing.row],
                    4,
                    0.05,
                    centre.extend(level::depth(p.pos.y) + 0.002),
                    facing.flip,
                );
                strikes.write(Strike::Rise {
                    from: p.pos,
                    aim: p.aim,
                    imbued,
                });
            }
            if p.t >= total {
                p.start(Action::Move);
            }
        }
        Action::Imbue => {
            if !p.fired && p.t >= CAST_FRAME * 2.0 {
                p.fired = true;
                p.imbued = IMBUE_TIME;
                p.cd_imbue = IMBUE_COOLDOWN;
                feel.hit(1.0);
                let at = (p.pos + Vec2::new(0.0, 20.0)).extend(level::depth(p.pos.y) + 0.003);
                fx::one_shot(&mut commands, &art.impact_light, 6, 0.05, at, false);
            }
            if p.t >= CAST_FRAME * 4.0 {
                p.start(Action::Move);
            }
        }
        Action::Pillar => {
            if !p.fired && p.t >= CAST_FRAME * 2.0 {
                p.fired = true;
                p.cd_pillar = PILLAR_COOLDOWN;
                let at = nearest(&slimes, p.pos).unwrap_or(p.pos + p.aim * 64.0);
                // a base do pilar fica a 112 px do topo do quadro de 128
                fx::one_shot(
                    &mut commands,
                    &art.pillar,
                    8,
                    0.075,
                    (at + Vec2::new(0.0, 48.0)).extend(level::depth(at.y) + 0.004),
                    false,
                );
                commands.spawn(Falling { left: 0.075 * 3.0, at });
            }
            if p.t >= CAST_FRAME * 4.5 {
                p.start(Action::Move);
            }
        }
    }
}

fn nearest(slimes: &Query<&Slime>, from: Vec2) -> Option<Vec2> {
    slimes
        .iter()
        .filter(|s| s.alive())
        .map(|s| s.pos)
        .filter(|pos| pos.distance(from) <= PILLAR_RANGE)
        .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
}

fn pillar_lands(
    mut commands: Commands,
    dt: Res<Dt>,
    mut falling: Query<(Entity, &mut Falling)>,
    mut strikes: MessageWriter<Strike>,
    mut feel: ResMut<Feel>,
) {
    for (entity, mut pillar) in &mut falling {
        pillar.left -= dt.0;
        if pillar.left <= 0.0 {
            strikes.write(Strike::Pillar { at: pillar.at });
            feel.hit(2.0);
            commands.entity(entity).despawn();
        }
    }
}

/// Índice na folha de ações (45 colunas por direção) ou na de idle/corrida (4 colunas, 10 linhas).
fn frame(p: &Player, row: usize) -> (bool, usize) {
    let cast = |base: usize| base + ((p.t / CAST_FRAME) as usize).min(3);
    let step = |times: &[f32; 5]| {
        let mut end = 0.0;
        times
            .iter()
            .position(|d| {
                end += d;
                p.t < end
            })
            .unwrap_or(4)
    };
    let col = match p.action {
        Action::Move => {
            let (anim, rate) = if p.moving { (5, 0.12) } else { (0, 0.22) };
            return (false, (row + anim) * 4 + (p.t / rate) as usize % 4);
        }
        Action::Dash => COL_DASH + (p.t > DASH_TIME / 2.0) as usize,
        Action::Attack(n) => n * 5 + step(&COMBO[n]),
        Action::Rise => COL_RISE + step(&RISE),
        Action::Imbue => cast(COL_IMBUE),
        Action::Pillar => cast(COL_PILLAR),
    };
    (true, row * ACTION_COLS + col)
}

type PlayerSprite = (With<Player>, Without<Glow>, Without<Aura>);

#[allow(clippy::type_complexity)]
fn draw(
    time: Res<Time>,
    art: Res<Art>,
    player: Option<Single<(&Player, &mut Sprite, &mut Transform), PlayerSprite>>,
    glow: Option<Single<(&mut Sprite, &mut Visibility), (With<Glow>, Without<Aura>)>>,
    aura: Option<Single<(&mut Sprite, &mut Visibility), (With<Aura>, Without<Glow>)>>,
) {
    let (Some(player), Some(glow), Some(aura)) = (player, glow, aura) else {
        return;
    };
    let (p, mut sprite, mut transform) = player.into_inner();
    let facing = Facing::from(p.aim);
    let (acting, index) = frame(p, facing.row);
    let hero = &art.heroes[p.hero];
    let (body, light) = if acting {
        (&hero.actions, &hero.actions_glow)
    } else {
        (&hero.base, &hero.base_glow)
    };
    *sprite = body.sprite(index);
    sprite.flip_x = facing.flip;
    transform.translation = p.pos.round().extend(level::depth(p.pos.y));

    let visible = if p.imbued > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let (mut glow_sprite, mut glow_visible) = glow.into_inner();
    *glow_sprite = light.sprite(index);
    glow_sprite.flip_x = facing.flip;
    *glow_visible = visible;
    let (mut aura_sprite, mut aura_visible) = aura.into_inner();
    *aura_sprite = art.aura.sprite((time.elapsed_secs() * 12.0) as usize % 6);
    *aura_visible = visible;
}

fn camera(
    time: Res<Time>,
    feel: Res<Feel>,
    player: Option<Single<&Player>>,
    mut camera: Single<&mut Transform, With<WorldCamera>>,
) {
    let target = player.map_or(start_position(), |p| p.pos + Vec2::new(0.0, 20.0));
    let half = Vec2::new(crate::VIEW_W as f32, crate::VIEW_H as f32) / 2.0;
    let size = Vec2::new(level::COLS as f32, level::ROWS as f32) * TILE;
    let mut at = Vec2::new(
        target.x.clamp(half.x, size.x - half.x),
        target.y.clamp(-size.y + half.y, -half.y),
    );
    if feel.shake > 0.0 {
        let phase = (time.elapsed_secs() * 60.0) as i32;
        at += Vec2::new((phase % 3 - 1) as f32, ((phase / 2) % 3 - 1) as f32) * 2.0;
    }
    camera.translation = at.round().extend(0.0);
}

/// Linha de comandos com as recargas, presa à câmera.
fn hud(
    mut commands: Commands,
    art: Res<Art>,
    binds: Res<Keys>,
    player: Option<Single<&Player>>,
    camera: Single<&Transform, With<WorldCamera>>,
    mut shown: Local<(String, Option<Entity>)>,
) {
    let Some(p) = player else { return };
    let cd = |t: f32| {
        if t > 0.0 {
            format!("{}", t.ceil() as u32)
        } else {
            "OK".into()
        }
    };
    let k = |list: &[KeyCode]| Keys::label(list);
    let label = format!(
        "{}{}{}{} MOVER  {} DASH {}  {} ATACAR  {} IMBUIR {}  {} PILAR {}",
        k(&binds.up),
        k(&binds.left),
        k(&binds.down),
        k(&binds.right),
        k(&binds.dash),
        cd(p.cd_dash.floor()),
        k(&binds.attack),
        k(&binds.skills[0]),
        if p.imbued > 0.0 {
            format!("ATIVA {}", p.imbued.ceil() as u32)
        } else {
            cd(p.cd_imbue)
        },
        k(&binds.skills[1]),
        cd(p.cd_pillar),
    );
    let at = camera.translation.truncate() - Vec2::new(0.0, crate::VIEW_H as f32 / 2.0 - 8.0);
    if shown.0 != label || shown.1.is_none() {
        if let Some(old) = shown.1 {
            commands.entity(old).despawn();
        }
        let id = fx::text(&mut commands, &art, &label, at.extend(70.0), 1.0, Color::WHITE);
        let strip = commands
            .spawn((
                Sprite::from_color(Color::srgba(0.1, 0.08, 0.15, 0.75), Vec2::new(crate::VIEW_W as f32, 16.0)),
                Transform::from_xyz(0.0, 0.0, -1.0),
            ))
            .id();
        commands.entity(id).insert(Hud).add_child(strip);
        *shown = (label, Some(id));
    } else if let Some(id) = shown.1 {
        commands.entity(id).insert(Transform::from_translation(at.round().extend(70.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_directions_map_to_five_rows_and_a_mirror() {
        let f = |x, y| Facing::from(Vec2::new(x, y));
        assert_eq!(f(0.0, -1.0), Facing { row: 0, flip: false });
        assert_eq!(f(1.0, -1.0), Facing { row: 1, flip: false });
        assert_eq!(f(-1.0, -1.0), Facing { row: 1, flip: true });
        assert_eq!(f(-1.0, 0.0), Facing { row: 2, flip: true });
        assert_eq!(f(1.0, 1.0), Facing { row: 3, flip: false });
        assert_eq!(f(0.0, 1.0), Facing { row: 4, flip: false });
    }
}
