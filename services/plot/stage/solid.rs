use super::landscape::Landscape;
use super::part::{Layer, Part};
use super::{Field, Mark};
use crate::plot::interaction::Asset;
use crate::plot::statistical::bar::Bar3DBlock;

const DRAWN_ONE_BY_ONE: usize = 500;

const RISING_TIP: f64 = 0.75;

pub struct Solids<'a> {
    blocks: &'a [Bar3DBlock],
    names: Vec<String>,
    tips: usize,
    opacity: Option<f64>,
}

impl<'a> Solids<'a> {
    pub fn new(blocks: &'a [Bar3DBlock]) -> Self {
        Self {
            blocks,
            names: Vec::new(),
            tips: 0,
            opacity: None,
        }
    }

    pub fn with_names(mut self, names: &[String]) -> Self {
        self.names = names.to_vec();
        self
    }

    pub fn with_tips(mut self, tips: usize) -> Self {
        self.tips = tips;
        self
    }

    pub fn with_opacity(mut self, opacity: Option<f64>) -> Self {
        self.opacity = opacity;
        self
    }

    fn taper(&self, at: usize) -> f64 {
        let first = self.blocks.len().saturating_sub(self.tips);

        match self.blocks[at].tone {
            _ if at < first => 0.0,
            Some(tone) if tone >= RISING_TIP => 1.0,
            _ => -1.0,
        }
    }
}

type Pick = fn(&Bar3DBlock) -> f64;

static SEATS: [(&str, Pick); 7] = [
    ("x", |b| b.cx),
    ("y", |b| b.cy),
    ("low", |b| b.z0),
    ("high", |b| b.z1),
    ("halfX", |b| b.hw),
    ("halfY", |b| b.hd),
    ("series", |b| b.ci as f64),
];

static ENDS: [(&str, Pick); 2] = [
    ("endLow", |b| b.end.map_or(b.z0, |end| end.0)),
    ("endHigh", |b| b.end.map_or(b.z1, |end| end.1)),
];

static TONE: [(&str, Pick); 1] = [("tone", |b| b.tone.unwrap_or(-1.0))];

fn columns(blocks: &[Bar3DBlock], picks: &'static [(&'static str, Pick)]) -> Vec<Field> {
    picks
        .iter()
        .map(|(name, pick)| Field::numbers(*name, blocks.iter().map(*pick)))
        .collect()
}

fn seats(blocks: &[Bar3DBlock]) -> Vec<Field> {
    let sloped = blocks.iter().any(|b| b.end.is_some());
    let toned = blocks.iter().any(|b| b.tone.is_some());

    let mut fields = columns(blocks, &SEATS);

    if sloped {
        fields.extend(columns(blocks, &ENDS));
    }

    if toned {
        fields.extend(columns(blocks, &TONE));
    }

    fields
}

fn solid_needs(count: usize) -> Vec<&'static str> {
    match count {
        0..=DRAWN_ONE_BY_ONE => vec!["solid"],
        _ => vec!["solid", "solid_gpu"],
    }
}

impl Mark for Solids<'_> {
    fn kind(&self) -> &'static str {
        "solid"
    }

    fn count(&self) -> usize {
        self.blocks.len()
    }

    fn needs(&self) -> Vec<&'static str> {
        solid_needs(self.count())
    }

    fn fields(&self) -> Vec<Field> {
        let mut fields = seats(self.blocks);

        if self.tips > 0 {
            let taper = (0..self.blocks.len()).map(|at| self.taper(at));

            fields.push(Field::numbers("taper", taper));
        }

        if !self.names.is_empty() {
            fields.push(Field::Words("names", self.names.clone()));
        }

        fields.extend(self.opacity.map(|opacity| Field::Amount("opacity", opacity)));

        fields
    }
}

pub struct Towers(pub Landscape);

impl Mark for Towers {
    fn kind(&self) -> &'static str {
        match self.0.round {
            true => "tower",
            false => "solid",
        }
    }

    fn count(&self) -> usize {
        self.0.blocks.len()
    }

    fn needs(&self) -> Vec<&'static str> {
        match self.0.round {
            true => vec!["solid", "tower"],
            false => solid_needs(self.count()),
        }
    }

    fn fields(&self) -> Vec<Field> {
        let mut fields = seats(&self.0.blocks);

        fields.push(Field::Amount("steps", 1e4));
        fields.push(Field::Flag("silent"));

        fields
    }
}

inventory::submit! { Part(Layer::Shape, &["solid"], Asset::js(include_str!("assets/solid.js"))) }
inventory::submit! { Part(Layer::Painter, &["tower"], Asset::js(include_str!("assets/tower.js"))) }
inventory::submit! { Part(Layer::Device, &["solid_gpu"], Asset::js(include_str!("assets/gpu.js"))) }
inventory::submit! {
    Part(
        Layer::Painter,
        &["solid_gpu"],
        Asset::js(include_str!("assets/solid_gpu.js")),
    )
}

#[cfg(test)]
mod tests {
    use super::{Mark, Solids};
    use crate::plot::statistical::bar::Bar3DBlock;

    fn row(count: usize) -> Vec<Bar3DBlock> {
        (0..count)
            .map(|at| Bar3DBlock::new(at as f64, 0.0, 0.0, 1.0 + at as f64, 0.4, 0.4, at))
            .collect()
    }

    #[test]
    fn plain_blocks_leave_out_the_columns_they_do_not_use() {
        let js = Solids::new(&row(3)).to_js();

        assert_eq!(
            js,
            "{kind:'solid',count:3,x:[0,1,2],y:0,low:0,high:[1,2,3],\
             halfX:0.4,halfY:0.4,series:[0,1,2]}"
        );
    }

    #[test]
    fn the_last_blocks_point_up_or_down_with_their_tone() {
        let mut blocks = row(3);

        blocks[1] = blocks[1].with_tone(1.0);
        blocks[2] = blocks[2].with_tone(0.0);

        assert!(Solids::new(&blocks).with_tips(2).to_js().contains("taper:[0,1,-1]"));
    }

    #[test]
    fn only_crowded_scenes_ask_for_the_graphics_card() {
        assert_eq!(Solids::new(&row(500)).needs(), ["solid"]);
        assert_eq!(Solids::new(&row(501)).needs(), ["solid", "solid_gpu"]);
    }
}
