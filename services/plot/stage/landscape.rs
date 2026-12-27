use std::f64::consts::TAU;

use crate::plot::scene3d::Scene3DVariant;
use crate::plot::statistical::_3d::zone::Extents;
use crate::plot::statistical::bar::Bar3DBlock;

const SOFTNESS: f64 = 0.0012;

const RINGS: usize = 12;

const WEDGES: usize = 36;

const LEVELS: f64 = 6.0;

const THINNEST: f64 = 0.008;

type Spot = (f64, f64, f64);

type Grow = fn(&[Spot]) -> Vec<Bar3DBlock>;

struct Terrain(Scene3DVariant, bool, Grow);

static TERRAINS: [Terrain; 4] = [
    Terrain(Scene3DVariant::Terrain, false, |spots| square(spots, 28, 0.92, |level| level)),
    Terrain(Scene3DVariant::Tower, true, |spots| square(spots, 15, 0.6, |level| level)),
    Terrain(Scene3DVariant::Podium, false, |spots| square(spots, 26, 0.94, stepped)),
    Terrain(Scene3DVariant::Radial, false, rings),
];

#[derive(Clone, Debug)]
pub struct Landscape {
    pub blocks: Vec<Bar3DBlock>,
    pub round: bool,
}

impl Landscape {
    pub fn of(scene: Scene3DVariant, blocks: &[Bar3DBlock], extents: &Extents) -> Option<Self> {
        let Terrain(_, round, grow) = TERRAINS.iter().find(|Terrain(key, _, _)| *key == scene)?;
        let spots: Vec<Spot> = blocks.iter().map(|block| seat(block, extents)).collect();

        Some(Self {
            blocks: grow(&spots),
            round: *round,
        })
    }
}

fn share(value: f64, (low, high): (f64, f64)) -> f64 {
    let reach = high - low;

    (value - low) / if reach == 0.0 { 1.0 } else { reach }
}

fn seat(block: &Bar3DBlock, extents: &Extents) -> Spot {
    (
        share(block.cx, extents.x) - 0.5,
        share(block.cy, extents.y) - 0.5,
        share(block.z1, extents.z),
    )
}

fn level(x: f64, y: f64, spots: &[Spot]) -> f64 {
    let (weights, heights) = spots.iter().fold((0.0, 0.0), |(weights, heights), spot| {
        let weight = 1.0 / ((x - spot.0).powi(2) + (y - spot.1).powi(2) + SOFTNESS);

        (weights + weight, heights + weight * spot.2)
    });

    if weights > 0.0 {
        heights / weights
    } else {
        0.0
    }
}

fn stepped(level: f64) -> f64 {
    (level * LEVELS).round() / LEVELS
}

fn pillar((x, y): (f64, f64), (half_x, half_y): (f64, f64), level: f64) -> Bar3DBlock {
    Bar3DBlock::new(x, y, -0.5, level - 0.5, half_x, half_y, 0).with_tone(level)
}

fn square(spots: &[Spot], side: usize, fill: f64, shape: fn(f64) -> f64) -> Vec<Bar3DBlock> {
    let half = 0.5 / side as f64 * fill;
    let place = |at: usize| at as f64 / (side - 1) as f64 - 0.5;

    (0..side * side)
        .map(|at| (place(at % side), place(at / side)))
        .map(|(x, y)| pillar((x, y), (half, half), shape(level(x, y, spots))))
        .collect()
}

fn rings(spots: &[Spot]) -> Vec<Bar3DBlock> {
    let gap = 0.44 / (RINGS - 1) as f64;

    (0..RINGS * WEDGES)
        .map(|at| {
            let radius = 0.05 + (at / WEDGES) as f64 * gap;
            let turn = (at % WEDGES) as f64 / WEDGES as f64 * TAU;
            let (x, y) = (turn.cos() * radius, turn.sin() * radius);
            let half = (radius * TAU / WEDGES as f64 * 0.42).max(THINNEST);

            pillar((x, y), (half, (gap * 0.46).max(THINNEST)), level(x, y, spots))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::Landscape;
    use crate::plot::scene3d::Scene3DVariant;
    use crate::plot::statistical::_3d::zone::extents;
    use crate::plot::statistical::bar::Bar3DBlock;

    #[test]
    fn every_scene_but_the_default_grows_a_landscape_inside_the_room() {
        let blocks: Vec<Bar3DBlock> = (0..9)
            .map(|at| {
                let (x, y) = ((at % 3) as f64, (at / 3) as f64);

                Bar3DBlock::new(x, y, 0.0, 1.0 + at as f64, 0.4, 0.4, at)
            })
            .collect();

        let room = extents(&blocks);

        for (key, _) in Scene3DVariant::keys_and_aliases() {
            let grown = Landscape::of(Scene3DVariant::from_str(key), &blocks, &room);

            assert_eq!(grown.is_none(), *key == "default", "{key}");

            for pillar in grown.iter().flat_map(|land| &land.blocks) {
                assert!((-0.5..=0.5).contains(&pillar.z1), "{key}");
                assert!(pillar.cx.abs() <= 0.5 && pillar.cy.abs() <= 0.5, "{key}");
            }
        }
    }
}
