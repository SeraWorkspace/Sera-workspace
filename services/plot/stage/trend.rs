use super::part::{Layer, Part};
use super::{Field, Mark};
use crate::plot::interaction::Asset;
use crate::plot::statistical::bar::Bar3DBlock;

pub struct Trend<'a>(pub &'a [Bar3DBlock], pub &'a [f64]);

impl Mark for Trend<'_> {
    fn kind(&self) -> &'static str {
        "trend"
    }

    fn count(&self) -> usize {
        self.0.len().min(self.1.len())
    }

    fn fields(&self) -> Vec<Field> {
        let Self(blocks, levels) = self;
        let count = self.count();

        vec![
            Field::numbers("x", blocks.iter().take(count).map(|b| b.cx)),
            Field::numbers("y", blocks.iter().take(count).map(|b| b.cy)),
            Field::numbers("z", levels.iter().take(count).copied()),
        ]
    }
}

inventory::submit! { Part(Layer::Shape, &["trend"], Asset::js(include_str!("assets/trend.js"))) }
