use super::config::ScatterConfig;
use super::variant::ScatterVariant;
use super::{manhattan, miami, qq, volcano};
use crate::ml::statistics::association::Scores;
use crate::plot::chart_input::diagnostics;
use crate::plot::statistical::sheet::{Curve, Mark};

const LIVE: usize = 1_500;
const DOT_SHARE: f64 = 0.6;

#[derive(Clone)]
pub struct Spot {
    pub at: usize,
    pub x: f64,
    pub y: f64,
    pub class: usize,
}

pub fn derived(cfg: &ScatterConfig) -> Option<Vec<Spot>> {
    match cfg.variant {
        ScatterVariant::Volcano => Some(volcano::spots(cfg)),
        ScatterVariant::Manhattan => Some(manhattan::spots(cfg)),
        ScatterVariant::Miami => Some(miami::spots(cfg)),
        ScatterVariant::Qq => Some(qq::spots(cfg)),
        _ => None,
    }
}

pub fn strongest(spots: &[Spot], most: usize) -> Vec<bool> {
    let mut order: Vec<usize> = (0..spots.len()).collect();

    if order.len() > most {
        order.select_nth_unstable_by(most, |&a, &b| {
            spots[b].y.abs().total_cmp(&spots[a].y.abs())
        });

        order.truncate(most);
    }

    let mut chosen = vec![false; spots.len()];

    for at in order {
        chosen[at] = true;
    }

    chosen
}

pub fn share_out(
    cfg: &ScatterConfig,
    curves: &mut [Curve],
    spots: &[Spot],
    mark: impl Fn(&Spot) -> Mark,
) {
    let live = strongest(spots, LIVE);

    for (spot, live) in spots.iter().zip(live) {
        let mark = mark(spot);
        let curve = &mut curves[spot.class];

        match live || mark.note.is_some() {
            true => curve.marks.push(mark.sized(cfg.point_size * DOT_SHARE)),
            false => curve.dust.push((spot.x, spot.y)),
        }
    }
}

pub fn explain(variant: &str, scores: &Scores) {
    if scores.rejected > 0 {
        diagnostics::note(format!(
            "scatter {variant}: {} p-values outside 0 to 1 are left out, give raw p-values",
            scores.rejected,
        ));
    }

    if scores.zeros > 0 {
        diagnostics::note(format!(
            "scatter {variant}: {} p-values equal to 0 are drawn just above the strongest one",
            scores.zeros,
        ));
    }
}

pub fn p_text(p: f64) -> String {
    match p {
        0.0 => "0".to_string(),
        p if p < 0.001 => format!("{p:.2e}"),
        p => format!("{p:.4}"),
    }
}
