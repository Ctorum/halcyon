mod assets;
mod demo;
mod fx;
mod keys;
mod level;
mod player;
mod slime;

use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    prelude::*,
    render::render_resource::TextureFormat,
    window::{WindowResized, WindowResolution},
};

pub const VIEW_W: u32 = 640;
pub const VIEW_H: u32 = 360;
const SCREEN: RenderLayers = RenderLayers::layer(1);

/// Ordem das fases de cada quadro.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Step {
    Act,
    Resolve,
    Draw,
}

/// Imagem 640x360 onde o mundo é desenhado antes de ser ampliado por um fator inteiro.
#[derive(Resource)]
pub struct Canvas(pub Handle<Image>);

#[derive(Component)]
pub struct WorldCamera;

#[derive(Component)]
struct ScreenCamera;

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(ImagePlugin::default_nearest())
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Halcyon".into(),
                    resolution: WindowResolution::new(VIEW_W * 2, VIEW_H * 2),
                    ..default()
                }),
                ..default()
            }),
    )
    .insert_resource(ClearColor(Color::BLACK))
    .insert_resource(keys::Keys::load())
    .configure_sets(Update, (Step::Act, Step::Resolve, Step::Draw).chain())
    .add_systems(PreStartup, (setup_cameras, assets::load).chain())
    .add_systems(Update, fit_canvas)
    .add_plugins((level::plugin, player::plugin, slime::plugin, fx::plugin));
    demo::plugin(&mut app);
    app.run();
}

fn setup_cameras(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let canvas = images.add(Image::new_target_texture(
        VIEW_W,
        VIEW_H,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            ..default()
        },
        RenderTarget::Image(canvas.clone().into()),
        Msaa::Off,
        WorldCamera,
    ));
    commands.spawn((Sprite::from_image(canvas.clone()), SCREEN));
    commands.spawn((Camera2d, Msaa::Off, ScreenCamera, SCREEN));
    commands.insert_resource(Canvas(canvas));
}

/// Amplia o canvas só por múltiplos inteiros, para todos os pixels terem o mesmo tamanho.
fn fit_canvas(
    mut resized: MessageReader<WindowResized>,
    mut projection: Single<&mut Projection, With<ScreenCamera>>,
) {
    let Projection::Orthographic(projection) = &mut **projection else {
        return;
    };
    for window in resized.read() {
        let scale = (window.width / VIEW_W as f32)
            .min(window.height / VIEW_H as f32)
            .floor()
            .max(1.0);
        projection.scale = 1.0 / scale;
    }
}
