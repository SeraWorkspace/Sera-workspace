use super::config::ScatterConfig;
use super::spots::{explain, p_text, share_out, Spot};
use crate::html::hover::HoverSlot;
use crate::ml::statistics::association::{score, Scores};
use crate::ml::statistics::genome::{peaks, Genome};
use crate::plot::statistical::sheet::{Axis, Curve, Guide, Mark, Sheet};
use std::collections::HashMap;

pub const GENOME_WIDE: f64 = 5e-8;
const SUGGESTIVE: f64 = 1e-5;
const NAMED: usize = 10;
const NEIGHBOURS: f64 = 0.01;
const TONES: [u32; 2] = [0x0072B2, 0x64748B];

pub fn chromosome<'a>(cfg: &ScatterConfig<'a>, at: usize) -> &'a str {
    cfg.categories.get(at).map_or("", String::as_str)
}

pub fn genome(cfg: &ScatterConfig) -> Genome {
    Genome::new(
        cfg.x_values
            .iter()
            .enumerate()
            .map(|(at, &position)| (chromosome(cfg, at), position)),
    )
}

pub fn place(cfg: &ScatterConfig, genome: &Genome, scores: &Scores) -> Vec<Spot> {
    cfg.x_values
        .iter()
        .zip(&scores.values)
        .enumerate()
        .filter_map(|(at, (&position, &score))| {
            let (class, x) = genome.locate(chromosome(cfg, at), position)?;

            Some(Spot {
                at,
                x,
                y: score?,
                class,
            })
        })
        .collect()
}

pub fn spots(cfg: &ScatterConfig) -> Vec<Spot> {
    place(cfg, &genome(cfg), &Scores::new(cfg.y_values))
}

pub fn names(genome: &Genome) -> Vec<(f64, String)> {
    genome
        .chromosomes
        .iter()
        .map(|chromosome| (chromosome.center(), chromosome.name.clone()))
        .collect()
}

pub fn notes(cfg: &ScatterConfig, genome: &Genome, spots: &[Spot]) -> HashMap<usize, String> {
    let cut = score(cfg.p_threshold.unwrap_or(GENOME_WIDE));
    let hits: Vec<&Spot> = spots.iter().filter(|spot| spot.y.abs() >= cut).collect();
    let places: Vec<(f64, f64)> = hits.iter().map(|hit| (hit.x, hit.y.abs())).collect();

    peaks(&places, genome.length() * NEIGHBOURS, NAMED)
        .into_iter()
        .map(|rank| (hits[rank].at, name(cfg, hits[rank].at)))
        .collect()
}

pub fn name(cfg: &ScatterConfig, at: usize) -> String {
    match (cfg.labels.get(at), chromosome(cfg, at)) {
        (Some(label), _) => label.clone(),
        (None, "") => format!("{}", cfg.x_values[at]),
        (None, chromosome) => format!("{chromosome}:{}", cfg.x_values[at]),
    }
}

pub fn slot(cfg: &ScatterConfig, p: f64, at: usize) -> HoverSlot {
    HoverSlot::new(&name(cfg, at))
        .kv("Chromosome", chromosome(cfg, at).to_string())
        .kv("Position", format!("{}", cfg.x_values[at]))
        .kv("p", p_text(p))
}

pub fn cuts(cfg: &ScatterConfig) -> [(f64, String); 2] {
    [
        cfg.p_threshold.unwrap_or(GENOME_WIDE),
        cfg.p_suggestive.unwrap_or(SUGGESTIVE),
    ]
    .map(|p| (score(p), format!("p {p:e}")))
}

#[crate::chart_demo("x=[123000000,32000000,232000000,176000000,74000000,169000000,16000000,130000000,229000000,120000000,154000000,131000000,75000000,221000000,16000000,23000000,3000000,230000000,168000000,62000000,112000000,77000000,226000000,95000000,112000000,80000000,86000000,49000000,124000000,106000000,12000000,175000000,47000000,11000000,60000000,107000000,122000000,45000000,108000000,59000000,54000000,98000000,28000000,183000000,36000000,107000000,34000000,107000000,64000000,142000000,23000000,116000000,123000000,15000000,129000000,21000000,138000000,119000000,98000000,3000000,92000000,44000000,2000000,95000000,33000000,138000000,42000000,70000000,114000000,89000000,42000000,143000000], y=[0.3,0.85,0.21,0.71,0.37,0.67,0.55,0.5,0.54,0.39,0.21,0.39,0.39,0.35,3e-12,4e-07,0.84,0.81,0.48,0.26,0.62,0.1,0.71,0.17,0.67,0.2,0.15,0.34,0.94,0.42,1.0,0.54,0.59,0.77,0.009,0.42,0.67,0.27,0.37,0.5,2e-09,0.87,0.0011,0.77,0.66,0.68,0.67,0.67,0.48,0.54,0.64,0.36,0.87,0.96,0.89,0.27,0.16,0.66,0.81,0.44,0.89,0.54,0.9,0.13,0.2,0.71,0.64,0.35,0.7,0.34,0.19,0.012], categories=[\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"1\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"2\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"3\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"4\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"5\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\",\"X\"], variant=\"manhattan\"")]
#[crate::params(paramsList[
    "title",
    "x",
    "y",
    "categories",
    "labels",
    "p_threshold",
    "p_suggestive",
    "palette",
    "point_size",
    "gridlines",
    "x_label",
    "y_label",
    "width",
    "height",
    "hover_json",
])]
pub fn render(cfg: &ScatterConfig) -> String {
    let scores = Scores::new(cfg.y_values);
    let genome = genome(cfg);
    let spots = place(cfg, &genome, &scores);

    explain("manhattan", &scores);

    if spots.is_empty() {
        return String::new();
    }

    let cuts = cuts(cfg);
    let top = scores.highest().max(cuts[0].0);
    let length = genome.length();

    let mut sheet = Sheet::new(
        Axis::names("Chromosome", length, names(&genome)),
        Axis::round("-log10(p)", 0.0, top * 1.05, 6),
    );

    sheet.guides = cuts
        .iter()
        .map(|(level, name)| Guide::new(name.clone(), [(0.0, *level), (length, *level)]))
        .collect();

    sheet.curves = (0..genome.chromosomes.len())
        .map(|class| Curve {
            color: Some(tone(cfg.palette, class)),
            ..Curve::default()
        })
        .collect();

    let hits = spots.iter().filter(|spot| spot.y >= cuts[0].0).count();

    sheet.summary = Some(format!(
        "{} points on {} chromosomes, {hits} above {}",
        spots.len(),
        genome.chromosomes.len(),
        cuts[0].1,
    ));

    let notes = notes(cfg, &genome, &spots);

    share_out(cfg, &mut sheet.curves, &spots, |spot| {
        let slot = slot(cfg, cfg.y_values[spot.at], spot.at);
        let mark = Mark::new((spot.x, spot.y), slot);

        match notes.get(&spot.at) {
            Some(note) => mark.noted(note.clone()),
            None => mark,
        }
    });

    sheet.draw(cfg)
}

fn tone(palette: &[u32], class: usize) -> u32 {
    match palette {
        [] => TONES[class % TONES.len()],
        palette => palette[class % palette.len()],
    }
}
