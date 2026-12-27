use crate::plot::push_registry::PointMeta;

pub(super) fn invert_scalar(pixel: i16, min_val: f64, range_val: f64, axis_px: i32) -> f64 {
    min_val + (pixel as f64 / axis_px.max(1) as f64) * range_val
}

pub(super) fn invert_point(px: i16, py: i16, meta: &PointMeta) -> (f64, f64) {
    let x = meta.min_x + (px as f64 / meta.plot_w.max(1) as f64) * meta.range_x;
    let y = meta.min_y + ((meta.plot_h as f64 - py as f64) / meta.plot_h.max(1) as f64) * meta.range_y;
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invert_scalar_round_trips_the_forward_pixel_formula() {
        let min_val = 10.0;
        let range_val = 90.0;
        let axis_px = 300;
        let value = 55.0;
        let px = ((value - min_val) / range_val * axis_px as f64) as i16;
        let back = invert_scalar(px, min_val, range_val, axis_px);
        assert!((back - value).abs() < 1.0, "expected ~{value}, got {back}");
    }

    #[test]
    fn invert_point_round_trips_the_forward_pixel_formulas() {
        let meta = PointMeta { min_x: 0.0, range_x: 100.0, min_y: 0.0, range_y: 100.0, plot_w: 400, plot_h: 300 };
        let x = 42.0;
        let y = 71.0;
        let px = ((x - meta.min_x) / meta.range_x * meta.plot_w as f64) as i16;
        let py = (meta.plot_h as f64 - (y - meta.min_y) / meta.range_y * meta.plot_h as f64) as i16;
        let (back_x, back_y) = invert_point(px, py, &meta);
        assert!((back_x - x).abs() < 1.0, "expected x~{x}, got {back_x}");
        assert!((back_y - y).abs() < 1.0, "expected y~{y}, got {back_y}");
    }

    #[test]
    fn invert_point_extrapolates_a_y_value_pushed_beyond_the_originally_established_range() {
        let meta = PointMeta { min_x: 0.0, range_x: 100.0, min_y: 0.0, range_y: 65.0, plot_w: 400, plot_h: 300 };
        let y = 96.5;
        let py = (meta.plot_h as f64 - (y - meta.min_y) / meta.range_y * meta.plot_h as f64) as i16;
        assert!(py < 0, "a y value beyond the established range must encode to a negative pixel, got {py}");
        let (_, back_y) = invert_point(0, py, &meta);
        assert!(
            (back_y - y).abs() < 1.0,
            "a point pushed beyond the chart's originally established y-range must extrapolate correctly to ~{y}, not clamp to the old max ({}), got {back_y}",
            meta.min_y + meta.range_y
        );
    }

    #[test]
    fn invert_point_extrapolates_an_x_value_pushed_below_the_originally_established_range() {
        let meta = PointMeta { min_x: 10.0, range_x: 100.0, min_y: 0.0, range_y: 100.0, plot_w: 400, plot_h: 300 };
        let x = -5.0;
        let px = ((x - meta.min_x) / meta.range_x * meta.plot_w as f64) as i16;
        assert!(px < 0, "an x value below the established range must encode to a negative pixel, got {px}");
        let (back_x, _) = invert_point(px, 0, &meta);
        assert!(
            (back_x - x).abs() < 1.0,
            "a point pushed below the chart's originally established x-range must extrapolate correctly to ~{x}, not clamp to min_x ({}), got {back_x}",
            meta.min_x
        );
    }

    #[test]
    fn invert_scalar_extrapolates_a_value_pushed_below_the_originally_established_range() {
        let min_val = 10.0;
        let range_val = 90.0;
        let axis_px = 300;
        let value = -20.0;
        let px = ((value - min_val) / range_val * axis_px as f64) as i16;
        assert!(px < 0, "a value below min_val must encode to a negative pixel, got {px}");
        let back = invert_scalar(px, min_val, range_val, axis_px);
        assert!((back - value).abs() < 1.0, "a value pushed below the originally established range must extrapolate to ~{value}, not clamp to min_val, got {back}");
    }
}
