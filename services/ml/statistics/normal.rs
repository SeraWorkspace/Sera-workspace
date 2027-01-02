use std::f64::consts::TAU;

const TAIL: f64 = 0.02425;

const CENTER_TOP: [f64; 6] = [
    -3.969683028665376e+01,
    2.209460984245205e+02,
    -2.759285104469687e+02,
    1.383577518672690e+02,
    -3.066479806614716e+01,
    2.506628277459239e+00,
];

const CENTER_BOTTOM: [f64; 6] = [
    -5.447609879822406e+01,
    1.615858368580409e+02,
    -1.556989798598866e+02,
    6.680131188771972e+01,
    -1.328068155288572e+01,
    1.0,
];

const TAIL_TOP: [f64; 6] = [
    -7.784894002430293e-03,
    -3.223964580411365e-01,
    -2.400758277161838e+00,
    -2.549732539343734e+00,
    4.374664141464968e+00,
    2.938163982698783e+00,
];

const TAIL_BOTTOM: [f64; 5] = [
    7.784695709041462e-03,
    3.224671290700398e-01,
    2.445134137142996e+00,
    3.754408661907416e+00,
    1.0,
];

fn polynomial(factors: &[f64], at: f64) -> f64 {
    factors.iter().fold(0.0, |sum, factor| sum * at + factor)
}

pub fn density(z: f64) -> f64 {
    (-0.5 * z * z).exp() / TAU.sqrt()
}

pub fn quantile(share: f64) -> f64 {
    if share > 1.0 - TAIL {
        return -quantile(1.0 - share);
    }

    if share < TAIL {
        let far = (-2.0 * share.ln()).sqrt();

        return polynomial(&TAIL_TOP, far) / polynomial(&TAIL_BOTTOM, far);
    }

    let offset = share - 0.5;
    let square = offset * offset;

    polynomial(&CENTER_TOP, square) * offset / polynomial(&CENTER_BOTTOM, square)
}
