#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub threshold: f64,
    pub hits: f64,
    pub alarms: f64,
}

impl Cut {
    pub fn selected(&self) -> f64 {
        self.hits + self.alarms
    }

    pub fn precision(&self) -> f64 {
        self.hits / self.selected()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ranking {
    pub cuts: Vec<Cut>,
    pub positives: f64,
    pub negatives: f64,
}

impl Ranking {
    pub fn new(scored: impl IntoIterator<Item = (bool, f64)>) -> Self {
        let mut scored: Vec<(bool, f64)> = scored
            .into_iter()
            .filter(|(_, score)| score.is_finite())
            .collect();

        scored.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));

        let mut ranking = Self::default();

        for (positive, score) in scored {
            ranking.count(positive);
            ranking.close_at(score);
        }

        ranking
    }

    pub fn from_labels(y_true: &[i32], y_score: &[f64], pos_label: i32) -> Self {
        let scored = y_true
            .iter()
            .zip(y_score)
            .map(|(&label, &score)| (label == pos_label, score));

        Self::new(scored)
    }

    fn count(&mut self, positive: bool) {
        match positive {
            true => self.positives += 1.0,
            false => self.negatives += 1.0,
        }
    }

    fn close_at(&mut self, threshold: f64) {
        let cut = Cut {
            threshold,
            hits: self.positives,
            alarms: self.negatives,
        };

        match self.cuts.last_mut() {
            Some(last) if last.threshold == threshold => *last = cut,
            _ => self.cuts.push(cut),
        }
    }

    pub fn total(&self) -> f64 {
        self.positives + self.negatives
    }

    pub fn is_empty(&self) -> bool {
        self.cuts.is_empty()
    }

    pub fn has_both_classes(&self) -> bool {
        self.positives > 0.0 && self.negatives > 0.0
    }

    pub fn prevalence(&self) -> f64 {
        self.positives / self.total()
    }

    pub fn recall(&self, cut: &Cut) -> f64 {
        cut.hits / self.positives
    }

    pub fn false_positive_rate(&self, cut: &Cut) -> f64 {
        cut.alarms / self.negatives
    }

    pub fn f1(&self, cut: &Cut) -> f64 {
        2.0 * cut.hits / (cut.selected() + self.positives)
    }

    pub fn youden(&self, cut: &Cut) -> f64 {
        self.recall(cut) - self.false_positive_rate(cut)
    }

    pub fn best_by(&self, measure: impl Fn(&Self, &Cut) -> f64) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;

        for (at, cut) in self.cuts.iter().enumerate() {
            let value = measure(self, cut);

            if best.is_none_or(|(_, top)| value > top) {
                best = Some((at, value));
            }
        }

        best.map(|(at, _)| at)
    }

    pub fn roc(&self) -> Vec<(f64, f64)> {
        let reached = self
            .cuts
            .iter()
            .map(|cut| (self.false_positive_rate(cut), self.recall(cut)));

        std::iter::once((0.0, 0.0)).chain(reached).collect()
    }

    pub fn roc_auc(&self) -> Option<f64> {
        self.has_both_classes().then(|| trapezoid(&self.roc()))
    }

    pub fn average_precision(&self) -> Option<f64> {
        if self.positives == 0.0 {
            return None;
        }

        let mut reached = 0.0;
        let mut total = 0.0;

        for cut in &self.cuts {
            let recall = self.recall(cut);

            total += (recall - reached) * cut.precision();
            reached = recall;
        }

        Some(total)
    }

    pub fn gain(&self) -> Vec<(f64, f64)> {
        let reached = self
            .cuts
            .iter()
            .map(|cut| (cut.selected() / self.total(), self.recall(cut)));

        std::iter::once((0.0, 0.0)).chain(reached).collect()
    }
}

pub fn trapezoid(points: &[(f64, f64)]) -> f64 {
    points
        .windows(2)
        .map(|pair| (pair[1].0 - pair[0].0) * (pair[1].1 + pair[0].1) * 0.5)
        .sum()
}
