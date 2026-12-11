//! Efeitos de um tiro só, texto com a fonte do pdrop, números de dano e o tremor/pausa de impacto.

use bevy::prelude::*;

use crate::{Step, assets::Art, assets::Sheet};

/// Pausa curta no impacto e tremor de câmera.
#[derive(Resource, Default)]
pub struct Feel {
    pub freeze: f32,
    pub shake: f32,
}

impl Feel {
    pub fn hit(&mut self, strength: f32) {
        self.freeze = self.freeze.max(0.03 * strength);
        self.shake = self.shake.max(0.08 * strength);
    }
}

/// Tempo do jogo neste quadro (zero durante a pausa de impacto).
#[derive(Resource, Default)]
pub struct Dt(pub f32);

#[derive(Component)]
pub struct OneShot {
    frames: usize,
    frame_time: f32,
    age: f32,
}

pub fn one_shot(
    commands: &mut Commands,
    sheet: &Sheet,
    frames: usize,
    frame_time: f32,
    at: Vec3,
    flip: bool,
) -> Entity {
    let mut sprite = sheet.sprite(0);
    sprite.flip_x = flip;
    commands
        .spawn((
            sprite,
            Transform::from_translation(at.round()),
            OneShot {
                frames,
                frame_time,
                age: 0.0,
            },
        ))
        .id()
}

/// Imagem que some aos poucos (rastro do dash).
#[derive(Component)]
pub struct Ghost(pub f32);

#[derive(Component)]
pub struct Floating {
    age: f32,
    from: Vec2,
}

/// Escreve `text` centrado em `at`, um sprite por letra (só ASCII).
pub fn text(
    commands: &mut Commands,
    art: &Art,
    text: &str,
    at: Vec3,
    scale: f32,
    color: Color,
) -> Entity {
    let advance = 7.0 * scale;
    let width = advance * text.len() as f32;
    // a célula tem 13 px de altura: em escala ímpar o centro cai em meio pixel e a amostragem come linhas
    let lift = if (13.0 * scale) as i32 % 2 == 1 { 0.5 } else { 0.0 };
    commands
        .spawn((Transform::from_translation(at.round()), Visibility::default()))
        .with_children(|parent| {
            for (i, c) in text.chars().enumerate() {
                let index = (c as usize).saturating_sub(32);
                if c == ' ' || index >= 95 {
                    continue;
                }
                let mut sprite = art.font.sprite(index);
                sprite.color = color;
                let x = (i as f32 * advance - width / 2.0 + advance / 2.0).round();
                parent.spawn((
                    sprite,
                    Transform::from_xyz(x, lift, 0.0).with_scale(Vec3::new(scale, scale, 1.0)),
                ));
            }
        })
        .id()
}

pub fn damage_number(commands: &mut Commands, art: &Art, amount: u32, at: Vec2, color: Color, crit: bool) {
    // espalha os números para não empilharem quando vários golpes acertam o mesmo alvo
    let at = at + Vec2::new(((amount * 7) % 15) as f32 - 7.0, ((amount * 3) % 7) as f32);
    let label = amount.to_string();
    let scale = if crit { 2.0 } else { 1.0 };
    let id = text(commands, art, &label, at.extend(40.0), scale, color);
    commands.entity(id).insert(Floating { age: 0.0, from: at });
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Feel>()
        .init_resource::<Dt>()
        .add_systems(PreUpdate, clock)
        .add_systems(Update, (play, fade, float).in_set(Step::Resolve));
}

fn clock(time: Res<Time>, mut feel: ResMut<Feel>, mut dt: ResMut<Dt>) {
    let real = time.delta_secs().min(0.05);
    feel.shake = (feel.shake - real).max(0.0);
    if feel.freeze > 0.0 {
        feel.freeze -= real;
        dt.0 = 0.0;
    } else {
        dt.0 = real;
    }
}

fn play(mut commands: Commands, dt: Res<Dt>, mut effects: Query<(Entity, &mut OneShot, &mut Sprite)>) {
    for (entity, mut effect, mut sprite) in &mut effects {
        effect.age += dt.0;
        let frame = (effect.age / effect.frame_time) as usize;
        if frame >= effect.frames {
            commands.entity(entity).despawn();
        } else if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = frame;
        }
    }
}

fn fade(mut commands: Commands, dt: Res<Dt>, mut ghosts: Query<(Entity, &mut Ghost, &mut Sprite)>) {
    for (entity, mut ghost, mut sprite) in &mut ghosts {
        ghost.0 -= dt.0;
        if ghost.0 <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            sprite.color = Color::srgba(0.35, 0.9, 0.9, ghost.0 * 3.0);
        }
    }
}

fn float(mut commands: Commands, dt: Res<Dt>, mut numbers: Query<(Entity, &mut Floating, &mut Transform)>) {
    for (entity, mut number, mut transform) in &mut numbers {
        number.age += dt.0;
        // salta e desacelera
        let t = (number.age / 0.5).min(1.0);
        let rise = 18.0 * (1.0 - (1.0 - t) * (1.0 - t));
        transform.translation.y = (number.from.y + rise).round();
        if number.age > 0.75 {
            commands.entity(entity).despawn();
        }
    }
}
