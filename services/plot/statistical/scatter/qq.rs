use super::config::ScatterConfig;
use super::spots::{share_out, Spot};
use crate::html::hover::HoverSlot;
use crate::ml::statistics::quantiles::{against_normal, against_sample, Comparison};
use crate::plot::statistical::sheet::{Axis, Curve, Guide, Mark, Sheet};

struct Sample<'a> {
    name: &'a str,
    found: Comparison,
}

fn groups<'a>(cfg: &ScatterConfig<'a>) -> Vec<(&'a str, Vec<f64>)> {
    let mut groups: Vec<(&str, Vec<f64>)> = Vec::new();

    for (at, &value) in cfg.y_values.iter().enumerate() {
        let name = cfg.categories.get(at).map_or("", String::as_str);

        match groups.iter_mut().find(|(known, _)| *known == name) {
            Some((_, values)) => values.push(value),
            None => groups.push((name, vec![value])),
        }
    }

    groups
}

fn samples<'a>(cfg: &ScatterConfig<'a>) -> Vec<Sample<'a>> {
    let compare = |values: &[f64]| match cfg.x_values {
        [] => against_normal(values),
        reference => against_sample(reference, values),
    };

    groups(cfg)
        .into_iter()
        .map(|(name, values)| Sample {
            name,
            found: compare(&values),
        })
        .filter(|sample| !sample.found.pairs.is_empty())
        .collect()
}

fn place(samples: &[Sample]) -> Vec<Spot> {
    samples
        .iter()
        .enumerate()
        .flat_map(|(class, sample)| {
            sample.found.pairs.iter().enumerate().map(move |(at, pair)| Spot {
                at,
                x: pair.at,
                y: pair.value,
                class,
            })
        })
        .collect()
}

pub fn spots(cfg: &ScatterConfig) -> Vec<Spot> {
    place(&samples(cfg))
}

#[crate::chart_demo("values=[45.7,56.0,51.3,55.0,40.6,64.1,49.0,50.3,42.5,44.2,54.5,57.9,56.0,59.7,55.7,50.2,56.7,54.7,49.2,55.8,60.3,51.9,47.2,55.7,65.2,48.3,49.3,48.9,59.8,35.3,52.9,59.5,43.5,61.9,54.3,45.6,51.6,37.7,45.5,64.6], variant=\"qq\"")]
#[crate::params(paramsList[
    "title",
    "values",
    "x",
    "y",
    "categories",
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
    let samples = samples(cfg);
    let spots = place(&samples);

    if spots.is_empty() {
        return String::new();
    }

    let normal = cfg.x_values.is_empty();
    let pairs = || samples.iter().flat_map(|sample| &sample.found.pairs);

    let (across, up) = match normal {
        true => ("Normal quantiles", "Sample quantiles"),
        false => ("Reference quantiles", "Sample quantiles"),
    };

    let mut sheet = Sheet::new(
        Axis::around(across, pairs().map(|pair| pair.at), 8),
        Axis::around(
            up,
            pairs().flat_map(|pair| [pair.value, pair.low, pair.high]),
            6,
        ),
    );

    sheet.guides = match normal {
        true => samples.iter().map(line).collect(),
        false => vec![Guide::new("Same distribution", span(&samples[0]))],
    };

    sheet.curves = samples
        .iter()
        .map(|sample| Curve {
            name: title(sample, normal),
            band: band(sample, normal),
            ..Curve::default()
        })
        .collect();

    share_out(cfg, &mut sheet.curves, &spots, |spot| {
        Mark::new(
            (spot.x, spot.y),
            HoverSlot::new(samples[spot.class].name)
                .kv(across, format!("{:.3}", spot.x))
                .kv(up, format!("{:.3}", spot.y)),
        )
    });

    sheet.draw(cfg)
}

fn title(sample: &Sample, normal: bool) -> String {
    let correlation = format!("r {:.3}", sample.found.fit.correlation);

    match (normal, sample.name) {
        (true, "") => format!("Sample ({correlation})"),
        (true, name) => format!("{name} ({correlation})"),
        (false, name) => name.to_string(),
    }
}

fn band(sample: &Sample, normal: bool) -> Vec<(f64, f64, f64)> {
    match normal {
        true => sample
            .found
            .pairs
            .iter()
            .map(|pair| (pair.at, pair.low, pair.high))
            .collect(),
        false => Vec::new(),
    }
}

fn span(sample: &Sample) -> [(f64, f64); 2] {
    let pairs = &sample.found.pairs;
    let ends = [pairs[0].at, pairs[pairs.len() - 1].at];

    ends.map(|at| (at, sample.found.fit.at(at)))
}

fn line(sample: &Sample) -> Guide {
    Guide::new("", span(sample))
}
