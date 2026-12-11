//! Texturas e recortes carregados uma vez. A ordem das células é definida pelos scripts em `tools/`.

use bevy::prelude::*;

#[derive(Clone)]
pub struct Sheet {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}

impl Sheet {
    pub fn sprite(&self, index: usize) -> Sprite {
        Sprite::from_atlas_image(
            self.image.clone(),
            TextureAtlas {
                layout: self.layout.clone(),
                index,
            },
        )
    }
}

/// Folhas de um personagem.
#[derive(Clone)]
pub struct Hero {
    pub base: Sheet,
    pub base_glow: Sheet,
    pub actions: Sheet,
    pub actions_glow: Sheet,
}

#[derive(Resource)]
pub struct Art {
    pub heroes: [Hero; 2],
    pub terrain: Sheet,
    pub temple: Sheet,
    pub canopy: Sheet,
    /// `slash[imbuído][golpe][direção]`; golpes 0-5 do combo e 6 o golpe após o dash
    pub slash: [[Vec<Sheet>; 7]; 2],
    pub sword_light: Sheet,
    pub impact: Sheet,
    pub impact_light: Sheet,
    pub dust: Sheet,
    pub aura: Sheet,
    pub pillar: Sheet,
    pub slime: Sheet,
    pub font: Sheet,
}

pub fn load(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut sheet = |path: String, cell: (u32, u32), cols: u32, rows: u32| Sheet {
        image: server.load(path),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(cell.0, cell.1),
            cols,
            rows,
            None,
            None,
        )),
    };
    let mut hero = |name: &str| {
        let p = |suffix: &str| format!("characters/{name}_{suffix}.png");
        Hero {
            base: sheet(p("sheet"), (64, 64), 4, 10),
            base_glow: sheet(p("sheet_glow"), (64, 64), 4, 10),
            actions: sheet(p("actions"), (64, 64), 45, 5),
            actions_glow: sheet(p("actions_glow"), (64, 64), 45, 5),
        }
    };
    let heroes = [hero("heroina"), hero("heroi")];
    let slash = ["slash", "slash_light"].map(|kind| {
        [1, 2, 3, 4, 5, 6, 7].map(|n| {
            ["S", "SE", "E", "NE", "N"]
                .iter()
                .map(|d| sheet(format!("fx/{kind}{n}_{d}.png"), (72, 72), 4, 1))
                .collect()
        })
    });
    commands.insert_resource(Art {
        heroes,
        slash,
        terrain: sheet("tiles/terrain.png".into(), (16, 16), 8, 6),
        temple: sheet("tiles/temple.png".into(), (16, 16), 8, 5),
        canopy: sheet("tiles/canopy.png".into(), (16, 16), 6, 1),
        sword_light: sheet("fx/sword_light.png".into(), (48, 48), 8, 1),
        impact: sheet("fx/impact.png".into(), (32, 32), 5, 1),
        impact_light: sheet("fx/impact_light.png".into(), (48, 48), 6, 1),
        dust: sheet("fx/dust.png".into(), (32, 32), 4, 1),
        aura: sheet("fx/aura.png".into(), (64, 64), 6, 1),
        pillar: sheet("fx/pillar.png".into(), (64, 128), 8, 1),
        slime: sheet("enemies/slime.png".into(), (32, 32), 17, 1),
        font: sheet("font/damage.png".into(), (8, 13), 16, 8),
    });
}
