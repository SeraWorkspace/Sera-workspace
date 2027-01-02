use crate::plot::chart_input::{diagnostics, Class, Scores};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pub name: String,
    pub scored: Vec<(bool, f64)>,
}

impl Model {
    pub fn new(name: String, truth: &[Class], positive: &Class, scores: &[f64]) -> Self {
        let scored = truth
            .iter()
            .zip(scores)
            .filter(|(class, score)| class.is_known() && score.is_finite())
            .map(|(class, &score)| (class == positive, score))
            .collect();

        Self { name, scored }
    }

    pub fn titled(&self, measure: &str) -> String {
        match self.name.as_str() {
            "" => measure.to_string(),
            name => format!("{name} ({measure})"),
        }
    }

    pub fn label(&self) -> &str {
        match self.name.as_str() {
            "" => "Model",
            name => name,
        }
    }
}

pub fn read(
    truth: &[Class],
    positive: &Class,
    Scores(rows): Scores,
    names: &[String],
) -> Vec<Model> {
    let alone = rows.len() == 1;

    let name_of = |at: usize| match names.get(at) {
        Some(name) => name.clone(),
        None if alone => String::new(),
        None => format!("Model {}", at + 1),
    };

    for (at, row) in rows.iter().enumerate().filter(|(_, row)| row.len() != truth.len()) {
        diagnostics::note(format!(
            "roc: y_true has {} rows and y_score {} has {}, the extra rows are ignored",
            truth.len(),
            at + 1,
            row.len(),
        ));
    }

    rows.iter()
        .enumerate()
        .map(|(at, row)| Model::new(name_of(at), truth, positive, row))
        .collect()
}
