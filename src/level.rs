//! A fase: o terraço do templo no alto da montanha, a escadaria e o pátio de ruínas, cercados pelo mar.

use bevy::prelude::*;

use crate::{assets::Art, assets::Sheet};

pub const TILE: f32 = 16.0;
pub const COLS: i32 = 48;
pub const ROWS: i32 = 60;

/// Fileiras que dividem a fase (de cima para baixo).
const SHORE_TOP: i32 = 2;
const LIP: i32 = 15;
const STAIRS: std::ops::RangeInclusive<i32> = 22..=25;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    /// copa de floresta muito abaixo do platô (fora do mapa jogável)
    Canopy,
    Grass,
    Dirt,
    Floor,
    Stairs,
    Cliff,
    Wall,
}

impl Cell {
    pub fn walkable(self) -> bool {
        matches!(self, Cell::Grass | Cell::Dirt | Cell::Floor | Cell::Stairs)
    }
}

/// Objeto alto: posição dos pés (px do mapa, y para baixo) e caixa de colisão (meia largura, altura).
#[derive(Clone)]
pub struct Prop {
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    block: Option<(f32, f32)>,
}

const fn prop(name: &'static str, col: f32, row: f32, block: Option<(f32, f32)>) -> Prop {
    Prop {
        name,
        x: col * TILE,
        y: row * TILE,
        block,
    }
}

const PILLAR_BOX: Option<(f32, f32)> = Some((6.0, 8.0));
const PROPS: &[Prop] = &[
    prop("temple_gate", 24.0, 9.0, Some((62.0, 40.0))),
    prop("brazier", 19.0, 10.0, Some((6.0, 6.0))),
    prop("brazier", 29.0, 10.0, Some((6.0, 6.0))),
    prop("column", 17.0, 11.0, PILLAR_BOX),
    prop("column", 31.0, 11.0, PILLAR_BOX),
    prop("column_broken", 17.0, 14.5, PILLAR_BOX),
    prop("column", 31.0, 14.8, PILLAR_BOX),
    prop("statue", 20.5, 19.5, Some((11.0, 8.0))),
    prop("statue", 27.5, 19.5, Some((11.0, 8.0))),
    prop("tree", 7.0, 8.0, Some((6.0, 8.0))),
    prop("tree", 41.0, 9.0, Some((6.0, 8.0))),
    prop("tree", 8.0, 28.0, Some((6.0, 8.0))),
    prop("tree", 39.0, 22.0, Some((6.0, 8.0))),
    prop("tree", 36.0, 30.0, Some((6.0, 8.0))),
    prop("column", 14.0, 24.0, PILLAR_BOX),
    prop("column_broken", 14.0, 28.0, PILLAR_BOX),
    prop("column_broken", 33.0, 24.0, PILLAR_BOX),
    prop("column", 33.0, 28.0, PILLAR_BOX),
    prop("bush", 5.5, 20.0, Some((11.0, 7.0))),
    prop("bush", 42.0, 29.0, Some((11.0, 7.0))),
    prop("bush", 11.0, 6.0, Some((11.0, 7.0))),
    prop("bush", 37.0, 6.0, Some((11.0, 7.0))),
    prop("bush", 12.0, 20.0, Some((11.0, 7.0))),
    prop("rubble_a", 10.0, 23.0, None),
    prop("rubble_b", 30.0, 21.0, None),
    prop("rubble_a", 35.0, 13.0, None),
    prop("rubble_b", 12.0, 12.0, None),
    prop("rubble_a", 19.0, 29.0, None),
    prop("flowers_a", 9.0, 19.0, None),
    prop("flowers_b", 16.0, 30.0, None),
    prop("flowers_a", 31.0, 31.0, None),
    prop("flowers_b", 40.0, 19.0, None),
    prop("flowers_a", 9.0, 11.0, None),
    prop("flowers_b", 38.0, 11.0, None),
];

#[derive(Resource)]
pub struct Level {
    cells: Vec<Cell>,
    pub props: Vec<Prop>,
    /// retângulos sólidos dos objetos, em px do mundo
    blocks: Vec<Rect>,
}

/// Pixel do mapa (y para baixo) para o mundo do Bevy (y para cima).
pub fn world(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, -y)
}

/// Quem está mais abaixo na tela é desenhado por cima.
pub fn depth(y: f32) -> f32 {
    10.0 - y * 0.001
}

impl Level {
    pub fn new() -> Self {
        let mut cells = vec![Cell::Canopy; (COLS * ROWS) as usize];
        for row in 0..ROWS {
            for col in 0..COLS {
                cells[(row * COLS + col) as usize] = layout(col, row);
            }
        }
        let props: Vec<Prop> = PROPS.iter().cloned().chain(forest()).collect();
        let blocks = props
            .iter()
            .filter_map(|p| {
                let (half, height) = p.block?;
                Some(Rect::from_corners(
                    world(p.x - half, p.y),
                    world(p.x + half, p.y - height),
                ))
            })
            .collect();
        Self { cells, props, blocks }
    }

    pub fn cell(&self, col: i32, row: i32) -> Cell {
        if col < 0 || row < 0 || col >= COLS || row >= ROWS {
            Cell::Canopy
        } else {
            self.cells[(row * COLS + col) as usize]
        }
    }

    /// A caixa dos pés (centro `pos`, meia largura `half`) cabe aqui?
    pub fn free(&self, pos: Vec2, half: Vec2) -> bool {
        let area = Rect::from_center_half_size(pos, half);
        let tiles = [
            area.min,
            area.max,
            Vec2::new(area.min.x, area.max.y),
            Vec2::new(area.max.x, area.min.y),
        ];
        tiles.iter().all(|p| {
            self.cell((p.x / TILE).floor() as i32, (-p.y / TILE).floor() as i32)
                .walkable()
        }) && self.blocks.iter().all(|b| b.intersect(area).is_empty())
    }

    /// Anda um eixo de cada vez, para deslizar ao longo das paredes.
    pub fn slide(&self, mut pos: Vec2, delta: Vec2, half: Vec2) -> Vec2 {
        let steps = (delta.length() / 4.0).ceil().max(1.0);
        let step = delta / steps;
        for _ in 0..steps as i32 {
            for axis in [Vec2::new(step.x, 0.0), Vec2::new(0.0, step.y)] {
                if self.free(pos + axis, half) {
                    pos += axis;
                }
            }
        }
        pos
    }
}

/// Coluna do caminho de terra na floresta: serpenteia para cima, como uma trilha de subida.
pub fn path_col(row: i32) -> i32 {
    24 + (4.0 * (row as f32 * 0.28).sin()).round() as i32
}

/// Onde o personagem começa: no pé da trilha, no fundo da floresta.
pub fn start() -> Vec2 {
    let row = ROWS - 4;
    world(path_col(row) as f32 * TILE + 8.0, row as f32 * TILE)
}

const FOREST: i32 = 32;

fn layout(col: i32, row: i32) -> Cell {
    if !(3..=44).contains(&col) || !(SHORE_TOP..=ROWS - 3).contains(&row) {
        return Cell::Canopy;
    }
    // penhasco entre o terraço e o pátio, com a escadaria no meio
    if (LIP..=LIP + 2).contains(&row) {
        return if STAIRS.contains(&col) {
            Cell::Stairs
        } else {
            Cell::Cliff
        };
    }
    if col == 3 || col == 44 {
        return Cell::Cliff;
    }
    // muros em ruína no terraço
    let wall_row = matches!(row, 9 | 10);
    if wall_row && ((12..=18).contains(&col) && col != 15 || (30..=36).contains(&col) && col != 33) {
        return Cell::Wall;
    }
    if (15..=32).contains(&col) && (7..LIP).contains(&row) {
        return Cell::Floor;
    }
    let path = (22..=25).contains(&col) && row > LIP + 2 && row < FOREST
        || (26..=30).contains(&row) && (12..=35).contains(&col)
        || (21..=26).contains(&col) && (18..=19).contains(&row)
        || row >= FOREST && (col - path_col(row)).abs() <= 1;
    if path { Cell::Dirt } else { Cell::Grass }
}

/// Floresta densa no pé da montanha: quanto mais ao sul, mais árvores fecham em volta da trilha.
fn forest() -> Vec<Prop> {
    let mut trees = Vec::new();
    for row in FOREST + 1..ROWS - 2 {
        for col in 5..=42 {
            if (col - path_col(row)).abs() <= 2 {
                continue;
            }
            let density = 7 + (row - FOREST) as usize * 2 / 3;
            if noise(col * 7 + 1, row * 5 + 3) < density {
                let jitter = noise(col + 40, row) as f32 % 9.0 - 4.0;
                trees.push(Prop {
                    name: "tree",
                    x: col as f32 * TILE + 8.0 + jitter,
                    y: row as f32 * TILE + 16.0,
                    block: Some((6.0, 8.0)),
                });
            }
        }
    }
    trees
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Level::new())
        .add_systems(Startup, spawn);
}

/// Escolha estável de variação por posição.
fn noise(col: i32, row: i32) -> usize {
    let h = (col as u32).wrapping_mul(73_856_093) ^ (row as u32).wrapping_mul(19_349_663);
    ((h >> 7) % 97) as usize
}

/// Quanto mais ao sul (mais embaixo na montanha), mais fechado e escuro.
fn shade(row: f32) -> Color {
    let t = ((row - LIP as f32) / (ROWS - LIP) as f32).clamp(0.0, 1.0);
    let f = 1.0 - 0.4 * t;
    Color::srgb(f, f, (f * 1.05).min(1.0))
}

fn tile(commands: &mut Commands, sheet: &Sheet, index: usize, at: Vec2, z: f32, tint: Color) {
    let mut sprite = sheet.sprite(index);
    sprite.color = tint;
    commands.spawn((sprite, Transform::from_translation(at.extend(z))));
}

fn spawn(mut commands: Commands, art: Res<Art>, level: Res<Level>, server: Res<AssetServer>) {
    for row in 0..ROWS {
        for col in 0..COLS {
            let at = world(col as f32 * TILE + 8.0, row as f32 * TILE + 8.0);
            let n = noise(col, row);
            let tint = shade(row as f32);
            let mut tile = |sheet: &Sheet, index: usize, z: f32, tint: Color| tile(&mut commands, sheet, index, at, z, tint);
            // grama onde há "outra coisa": usado para as bordas invadidas
            let edges = |kind: Cell| {
                [(0, -1, 1), (1, 0, 2), (0, 1, 4), (-1, 0, 8)]
                    .iter()
                    .filter(|(dx, dy, _)| {
                        let other = level.cell(col + dx, row + dy);
                        other == Cell::Grass && other != kind
                    })
                    .map(|(_, _, bit)| bit)
                    .sum::<usize>()
            };
            let left = level.cell(col - 1, row);
            let right = level.cell(col + 1, row);
            match level.cell(col, row) {
                Cell::Canopy => tile(&art.canopy, n % 6, 0.0, Color::WHITE),
                Cell::Grass => {
                    // beirada ao norte, manchas de grama alta e flores raras
                    let patch = noise(col / 3, row / 2).is_multiple_of(5) && !n.is_multiple_of(3);
                    let variant = if level.cell(col, row - 1) == Cell::Canopy {
                        38
                    } else if patch {
                        39
                    } else if n.is_multiple_of(23) {
                        5
                    } else {
                        [0, 1, 2, 3, 4, 6][n % 6]
                    };
                    tile(&art.terrain, variant, 0.0, tint);
                }
                Cell::Dirt => {
                    let mask = edges(Cell::Dirt);
                    tile(&art.terrain, if mask == 0 { 8 + n % 8 } else { 16 + mask }, 0.0, tint);
                }
                Cell::Floor => {
                    let mask = edges(Cell::Floor);
                    tile(&art.temple, if mask == 0 { n % 8 } else { 8 + mask }, 0.0, Color::WHITE);
                }
                Cell::Stairs => {
                    let index = if col == *STAIRS.start() {
                        32
                    } else if col == *STAIRS.end() {
                        34
                    } else {
                        33
                    };
                    tile(&art.temple, index, 0.0, Color::WHITE);
                }
                Cell::Cliff => {
                    let on_slope = (LIP..=LIP + 2).contains(&row);
                    if col == 3 && !on_slope {
                        tile(&art.terrain, 36, 0.0, tint);
                    } else if col == 44 && !on_slope {
                        tile(&art.terrain, 37, 0.0, tint);
                    } else {
                        let end = |c: Cell| c != Cell::Cliff;
                        let shape = if end(left) {
                            0
                        } else if end(right) {
                            3
                        } else {
                            1 + n % 2
                        };
                        let index = if row == LIP {
                            32 + shape
                        } else if row == LIP + 2 {
                            44 + shape
                        } else {
                            40 + shape
                        };
                        tile(&art.terrain, index, 0.0, Color::WHITE);
                    }
                }
                Cell::Wall => {
                    let top = level.cell(col, row + 1) == Cell::Wall;
                    let index = if top { 24 + n % 2 } else { [29, 30, 31][n % 3] };
                    tile(&art.temple, index, 0.5, Color::WHITE);
                }
            }
        }
    }
    for p in &level.props {
        let at = world(p.x, p.y);
        let flat = p.block.is_none();
        let mut sprite = Sprite::from_image(server.load(format!("tiles/props/{}.png", p.name)));
        sprite.color = shade(p.y / TILE);
        commands.spawn((
            sprite,
            bevy::sprite::Anchor::BOTTOM_CENTER,
            Transform::from_translation(at.extend(if flat { 0.6 } else { depth(at.y) })),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: Vec2 = Vec2::new(5.0, 3.0);

    fn tile_centre(col: i32, row: i32) -> Vec2 {
        world(col as f32 * TILE + 8.0, row as f32 * TILE + 8.0)
    }

    #[test]
    fn every_walkable_tile_of_the_path_is_reachable_from_the_start() {
        // do pátio até a frente do templo, só andando por tiles livres
        let level = Level::new();
        let s = start();
        let start = ((s.x / TILE) as i32, (-s.y / TILE) as i32);
        let goal = (23, 11);
        let mut seen = std::collections::HashSet::from([start]);
        let mut queue = vec![start];
        while let Some((c, r)) = queue.pop() {
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = (c + dc, r + dr);
                if level.free(tile_centre(next.0, next.1), HALF) && seen.insert(next) {
                    queue.push(next);
                }
            }
        }
        assert!(seen.contains(&goal));
    }

    #[test]
    fn cliffs_and_sea_block_and_walls_stop_a_long_dash() {
        let level = Level::new();
        assert!(!level.free(tile_centre(10, LIP), HALF));
        assert!(!level.free(tile_centre(1, 20), HALF));
        let from = tile_centre(10, 20);
        let to = level.slide(from, Vec2::new(0.0, 200.0), HALF);
        assert!(to.y < -((LIP + 3) as f32) * TILE, "atravessou o penhasco: {to}");
    }
}
