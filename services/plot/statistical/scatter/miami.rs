use super::config::ScatterConfig;
use super::manhattan::{cuts, genome, names, notes, place, slot};
use super::spots::{explain, share_out, Spot};
use crate::ml::statistics::association::Scores;
use crate::ml::statistics::genome::Genome;
use crate::plot::statistical::sheet::{Axis, Curve, Guide, Mark, Sheet};

const STUDIES: [(f64, u32); 2] = [(1.0, 0x0072B2), (-1.0, 0xD55E00)];
const PAUSE: u32 = 0x64748B;

fn studies<'a>(cfg: &ScatterConfig<'a>) -> Vec<(&'a str, &'a [f64])> {
    match cfg.series {
        [] => vec![("", cfg.y_values)],
        series => series
            .iter()
            .take(STUDIES.len())
            .map(|(name, values)| (name.as_str(), values.as_slice()))
            .collect(),
    }
}

fn mirrored(cfg: &ScatterConfig, genome: &Genome, study: usize, scores: &Scores) -> Vec<Spot> {
    let (side, _) = STUDIES[study];

    place(cfg, genome, scores)
        .into_iter()
        .map(|spot| Spot {
            y: spot.y * side,
            class: spot.class + study * genome.chromosomes.len(),
            ..spot
        })
        .collect()
}

pub fn spots(cfg: &ScatterConfig) -> Vec<Spot> {
    let genome = genome(cfg);

    studies(cfg)
        .iter()
        .enumerate()
        .flat_map(|(study, (_, p_values))| {
            mirrored(cfg, &genome, study, &Scores::new(p_values))
        })
        .collect()
}

#[crate::chart_demo("x=[123000000,32000000,232000000,176000000,74000000,169000000,16000000,130000000,229000000,120000000,154000000,131000000,75000000,221000000,16000000,23000000,3000000,230000000,168000000,62000000,112000000,77000000,226000000,95000000,112000000,80000000,86000000,49000000,124000000,106000000,12000000,175000000,47000000,11000000,60000000,107000000,122000000,45000000,108000000,59000000,54000000,98000000,28000000,183000000,36000000,107000000,34000000,107000000,64000000,142000000,23000000,116000000,123000000,15000000,129000000,21000000,138000000,119000000,98000000,3000000,92000000,44000000,2000000,95000000,33000000,138000000,42000000,70000000,114000000,89000000,42000000,143000000], series=[[0.3,0.85,0.21,0.71,0.37,0.67,0.55,0.5,0.54,0.39,0.21,0.39,0.39,0.35,3e-12,4e-07,0.84,0.81,0.48,0.26,0.62,0.1,0.71,0.17,0.67,0.2,0.15,0.34,0.94,0.42,1.0,0.54,0.59,0.77,0.009,0.42,0.67,0.27,0.37,0.5,2e-09,0.87,0.0011,0.77,0.66,0.68,0.67,0.67,0.48,0.54,0.64,0.36,0.87,0.96,0.89,0.27,0.16,0.66,0.81,0.44,0.89,0.54,0.9,0.13,0.2,0.71,0.64,0.35,0.7,0.34,0.19,0.012],[0.49,0.97,0.54,0.052,0.59,0.67,0.2,0.13,0.77,0.02,0.74,0.38,0.35,0.48,6e-10,0.74,0.74,0.82,0.34,0.57,0.58,0.44,0.088,0.51,0.33,0.93,0.28,0.23,0.13,0.67,5e-06,0.88,0.17,0.94,0.064,0.85,0.41,0.7,0.77,0.78,0.44,0.56,0.34,0.69,0.88,0.55,0.32,0.62,0.027,0.86,0.39,0.72,0.88,0.14,0.4,0.38,0.49,0.72,0.43,0.56,0.21,0.17,8e-09,0.62,0.41,0.74,0.67,0.65,0.51,0.43,0.15,0.85]], series_names=[\"Discovery\",\"Replication\"], categories=[\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\"], variant=\"miami\"")]
#[crate::params(paramsList[
    "title",
    "x",
    "series",
    "series_names",
    "categories",
    "labels",
    "p_threshold",
    "p_suggestive",
    "palette",
    "point_size",
    "gridlines",
    "legend_position",
    "x_label",
    "y_label",
    "width",
    "height",
    "hover_json",
])]
pub fn render(cfg: &ScatterConfig) -> String {
    let genome = genome(cfg);
    let studies = studies(cfg);
    let scores: Vec<Scores> = studies.iter().map(|(_, p)| Scores::new(p)).collect();

    let sides: Vec<Vec<Spot>> = scores
        .iter()
        .enumerate()
        .map(|(study, scores)| mirrored(cfg, &genome, study, scores))
        .collect();

    scores.iter().for_each(|scores| explain("miami", scores));

    if sides.iter().all(Vec::is_empty) {
        return String::new();
    }

    let cuts = cuts(cfg);
    let top = scores.iter().map(Scores::highest).fold(cuts[0].0, f64::max) * 1.05;
    let length = genome.length();

    let mut sheet = Sheet::new(
        Axis::names("Chromosome", length, names(&genome)),
        Axis::round("-log10(p)", -top, top, 8).unsigned(),
    );

    sheet.guides = STUDIES
        .iter()
        .flat_map(|(side, _)| cuts.iter().map(move |(level, name)| (side * level, name)))
        .map(|(level, name)| Guide::new(name.clone(), [(0.0, level), (length, level)]))
        .chain([Guide::new("", [(0.0, 0.0), (length, 0.0)])])
        .collect();

    sheet.curves = studies
        .iter()
        .enumerate()
        .flat_map(|(study, (name, _))| {
            (0..genome.chromosomes.len()).map(move |class| curve(cfg, name, study, class))
        })
        .collect();

    sheet.summary = Some(format!(
        "{} studies face to face on {} chromosomes",
        studies.len(),
        genome.chromosomes.len(),
    ));

    for (side, (_, p_values)) in sides.iter().zip(&studies) {
        let notes = notes(cfg, &genome, side);

        share_out(cfg, &mut sheet.curves, side, |spot| {
            let slot = slot(cfg, p_values[spot.at], spot.at);
            let mark = Mark::new((spot.x, spot.y), slot);

            match notes.get(&spot.at) {
                Some(note) => mark.noted(note.clone()),
                None => mark,
            }
        });
    }

    sheet.draw(cfg)
}

fn curve(cfg: &ScatterConfig, name: &str, study: usize, class: usize) -> Curve {
    let own = cfg.palette.get(study).copied().unwrap_or(STUDIES[study].1);

    Curve {
        name: match class {
            0 => name.to_string(),
            _ => String::new(),
        },
        color: Some(if class % 2 == 0 { own } else { PAUSE }),
        ..Curve::default()
    }
}
