//! Autoteste visual: `HALCYON_DEMO=<pasta> cargo run` joga sozinho pelas teclas reais,
//! salva capturas do canvas (640x360) na pasta e fecha.

use bevy::{
    input::InputSystems,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

use crate::{Canvas, player::Player, slime::Slime};

#[derive(Clone, Copy)]
enum Do {
    Tap(KeyCode),
    Hold(KeyCode),
    Release(KeyCode),
    Shot(&'static str),
    /// Põe o personagem a `dist` px do primeiro slime vivo, no lado indicado, olhando para ele.
    Approach(Vec2, f32),
    /// Põe o personagem no tile (coluna, linha).
    Goto(f32, f32),
    Quit,
}

/// (segundos depois do passo anterior, o que fazer)
fn script() -> Vec<(f32, Do)> {
    use Do::*;
    use KeyCode::*;
    let hero = if std::env::var("HALCYON_HERO").as_deref() == Ok("2") { Digit2 } else { Digit1 };
    let mut steps = vec![
        (2.5, Shot("01_titulo")),
        (0.3, Tap(hero)),
        (0.8, Shot("02_floresta")),
        (0.1, Hold(KeyD)),
        (0.35, Shot("03_correndo")),
        (0.05, Release(KeyD)),
        (0.1, Hold(KeyA)),
        (0.05, Tap(Space)),
        (0.09, Shot("04_dash")),
        (0.2, Release(KeyA)),
        // combo de seis golpes
        (0.2, Approach(Vec2::X, 24.0)),
        (0.3, Tap(KeyO)),
        (0.1, Shot("05_kesa")),
        (0.12, Tap(KeyO)),
        (0.1, Shot("06_gyaku")),
        (0.12, Tap(KeyO)),
        (0.1, Shot("07_varrida")),
        (0.12, Tap(KeyO)),
        (0.1, Shot("08_giro")),
        (0.12, Tap(KeyO)),
        (0.1, Shot("09_corte_de_cima")),
        (0.12, Tap(KeyO)),
        (0.17, Shot("10_estocada")),
        (0.12, Shot("11_empurrao")),
        // dash + ataque: lança o inimigo
        (0.8, Approach(Vec2::X, 62.0)),
        (0.2, Tap(Space)),
        (0.08, Tap(KeyO)),
        (0.12, Shot("12_ascendente")),
        (0.1, Shot("13_no_ar")),
        (0.1, Shot("13b_no_ar")),
        (0.1, Shot("13c_no_ar")),
        (0.1, Shot("13d_no_ar")),
        // imbuída: combo inteiro e dash
        (1.0, Approach(Vec2::NEG_Y, 24.0)),
        (0.2, Tap(Digit1)),
        (0.7, Shot("14_imbuida")),
        (0.3, Tap(KeyO)),
        (0.22, Tap(KeyO)),
        (0.22, Tap(KeyO)),
        (0.22, Tap(KeyO)),
        (0.22, Tap(KeyO)),
        (0.22, Tap(KeyO)),
        (0.18, Shot("15_espadas_de_luz")),
        (0.08, Shot("16_espadas_de_luz_2")),
        (0.08, Shot("16b_espadas_de_luz_3")),
        (0.1, Shot("16c_espadas_de_luz_4")),
        (0.1, Shot("16d_espadas_de_luz_5")),
        (0.6, Approach(Vec2::X, 62.0)),
        (0.2, Tap(Space)),
        (0.08, Tap(KeyO)),
        (0.3, Shot("17_dash_imbuido")),
        (0.2, Shot("18_dash_imbuido_2")),
        (0.8, Approach(Vec2::Y, 24.0)),
        (0.2, Tap(Digit2)),
        (0.52, Shot("19_pilar")),
        // subida: da floresta ao templo
        (0.5, Goto(24.0, 21.0)),
        (0.1, Hold(KeyW)),
        (1.5, Shot("20_escadaria")),
        (2.5, Shot("21_templo")),
        (0.1, Release(KeyW)),
        (0.5, Goto(5.0, 7.0)),
        (0.4, Shot("22_borda_da_montanha")),
        (1.0, Quit),
    ];
    // tempos absolutos
    let mut at = 0.0;
    for step in &mut steps {
        at += step.0;
        step.0 = at;
    }
    steps
}

#[derive(Resource)]
struct Demo {
    dir: String,
    steps: Vec<(f32, Do)>,
    next: usize,
    release: Vec<KeyCode>,
}

pub fn plugin(app: &mut App) {
    let Ok(dir) = std::env::var("HALCYON_DEMO") else {
        return;
    };
    app.insert_resource(Demo {
        dir,
        steps: script(),
        next: 0,
        release: Vec::new(),
    })
    .add_systems(PreUpdate, drive.after(InputSystems));
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    time: Res<Time>,
    canvas: Res<Canvas>,
    mut demo: ResMut<Demo>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut player: Query<&mut Player>,
    slimes: Query<&Slime>,
    mut exit: MessageWriter<AppExit>,
) {
    for key in std::mem::take(&mut demo.release) {
        keys.release(key);
    }
    while let Some(&(at, step)) = demo.steps.get(demo.next) {
        if time.elapsed_secs() < at {
            break;
        }
        demo.next += 1;
        match step {
            Do::Tap(key) => {
                keys.press(key);
                demo.release.push(key);
            }
            Do::Hold(key) => keys.press(key),
            Do::Release(key) => keys.release(key),
            Do::Shot(name) => {
                let path = format!("{}/{name}.png", demo.dir);
                commands
                    .spawn(Screenshot::image(canvas.0.clone()))
                    .observe(save_to_disk(path));
                let alive = slimes.iter().filter(|s| s.alive()).count();
                info!("demo {name}: slimes vivos {alive}");
            }
            Do::Approach(side, dist) => {
                if let (Ok(mut p), Some(slime)) = (player.single_mut(), slimes.iter().find(|s| s.alive())) {
                    p.pos = slime.pos - side * dist;
                    p.aim = side;
                }
            }
            Do::Goto(col, row) => {
                if let Ok(mut p) = player.single_mut() {
                    p.pos = crate::level::world(col * crate::level::TILE + 8.0, row * crate::level::TILE);
                }
            }
            Do::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }
}
