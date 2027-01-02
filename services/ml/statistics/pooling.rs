use super::chi_square::{self, Test};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    pub value: f64,
    pub error: f64,
}

impl Effect {
    pub fn new(value: f64, error: f64) -> Option<Self> {
        let weight = error.powi(-2);
        let usable = value.is_finite() && error > 0.0 && weight > 0.0 && weight.is_finite();

        usable.then_some(Self { value, error })
    }

    pub fn interval(&self, spread: f64) -> (f64, f64) {
        let reach = spread * self.error;

        (self.value - reach, self.value + reach)
    }

    pub fn p_value(&self) -> f64 {
        chi_square::survival((self.value / self.error).powi(2), 1)
    }

    fn weight(&self, between: f64) -> f64 {
        1.0 / (self.error.powi(2) + between)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Synthesis {
    pub studies: usize,
    pub fixed: Effect,
    pub random: Effect,
    pub heterogeneity: Option<Test>,
    pub i_squared: f64,
    pub tau_squared: f64,
}

impl Synthesis {
    pub fn new(effects: &[Effect]) -> Option<Self> {
        let fixed = mean(effects, 0.0)?;
        let freedom = effects.len() - 1;

        let statistic: f64 = effects
            .iter()
            .map(|effect| effect.weight(0.0) * (effect.value - fixed.value).powi(2))
            .sum();

        let weights = || effects.iter().map(|effect| effect.weight(0.0));
        let total: f64 = weights().sum();
        let scale = total - weights().map(|weight| weight * weight).sum::<f64>() / total;
        let excess = statistic - freedom as f64;

        let (tau_squared, i_squared) = match excess > 0.0 && freedom > 0 {
            true => (excess / scale, excess / statistic),
            false => (0.0, 0.0),
        };

        Some(Self {
            studies: effects.len(),
            fixed,
            random: mean(effects, tau_squared)?,
            heterogeneity: Test::new(statistic, freedom),
            i_squared,
            tau_squared,
        })
    }
}

fn mean(effects: &[Effect], between: f64) -> Option<Effect> {
    let total: f64 = effects.iter().map(|effect| effect.weight(between)).sum();

    let sum: f64 = effects
        .iter()
        .map(|effect| effect.weight(between) * effect.value)
        .sum();

    Effect::new(sum / total, total.powf(-0.5))
}

pub fn shares(effects: &[Effect], between: f64) -> Vec<f64> {
    let weights: Vec<f64> = effects.iter().map(|effect| effect.weight(between)).collect();
    let total: f64 = weights.iter().sum();

    weights.into_iter().map(|weight| weight / total).collect()
}

pub fn between(groups: &[Effect]) -> Option<Test> {
    Synthesis::new(groups)?.heterogeneity
}
