use super::common::{axis_labels, finalize, gridlines, open_svg, prepare, triangle_outline, Layout, Prepared};
use super::config::ScatterTernaryConfig;
use crate::plot::statistical::common::{colorscale_color, hex6, lerp_rgb, push_b, push_f2, push_i};

const RESOLUTION: usize = 36;
const H: f64 = 0.866_025_403_784_438_6;

#[crate::chart_demo(
    "x=[0.7,0.66,0.72,0.62,0.68,0.2,0.24,0.18,0.26,0.22,0.3,0.34,0.28,0.4,0.36,0.15,0.12,0.1,0.18,0.14], y=[0.2,0.22,0.16,0.24,0.18,0.6,0.56,0.64,0.58,0.62,0.2,0.18,0.24,0.22,0.26,0.1,0.14,0.12,0.08,0.16], z=[0.1,0.12,0.12,0.14,0.14,0.2,0.2,0.18,0.16,0.16,0.5,0.48,0.48,0.38,0.38,0.75,0.74,0.78,0.74,0.7], bins=6"
)]

pub fn render(cfg: &ScatterTernaryConfig) -> String {
    let Some(Prepared { n, layout }) = prepare(cfg) else {
        return String::new();
    };
    let field = Field::estimate(cfg, &layout, n);
    let mut b = Vec::<u8>::with_capacity(RESOLUTION * RESOLUTION * 160 + n * 90 + 4096);
    open_svg(&mut b, cfg);
    field.bands(&mut b, &layout, cfg);
    gridlines(&mut b, &layout);
    field.isolines(&mut b, &layout, cfg.levels.max(2));
    triangle_outline(&mut b, &layout);
    for i in (0..n).filter(|&i| layout.inside(cfg.a_values[i], cfg.b_values[i], cfg.c_values[i])) {
        let [fa, fb, _] = layout.fractions(cfg.a_values[i], cfg.b_values[i], cfg.c_values[i]);
        let (x, y) = layout.display(fa, fb);
        push_b(&mut b, b"<circle data-idx=\"");
        push_i(&mut b, i as i32);
        push_b(&mut b, b"\" cx=\"");
        push_f2(&mut b, x);
        push_b(&mut b, b"\" cy=\"");
        push_f2(&mut b, y);
        push_b(&mut b, b"\" r=\"2.2\" fill=\"#0f172a\" fill-opacity=\"0.7\"/>");
    }
    axis_labels(&mut b, &layout, cfg);
    finalize(b, cfg)
}

type Corner = ((f64, f64), f64);

fn clip(poly: &[Corner], level: f64, sign: f64) -> Vec<Corner> {
    let keep = |v: f64| sign * (v - level) >= 0.0;
    let mut out = Vec::with_capacity(poly.len() + 2);
    for (k, &(p, vp)) in poly.iter().enumerate() {
        let (q, vq) = poly[(k + 1) % poly.len()];
        if keep(vp) {
            out.push((p, vp));
        }
        if keep(vp) != keep(vq) {
            let s = (level - vp) / (vq - vp);
            out.push(((p.0 + s * (q.0 - p.0), p.1 + s * (q.1 - p.1)), level));
        }
    }
    out
}

struct Field {
    density: Vec<f64>,
    peak: f64,
}

fn node(i: usize, j: usize) -> usize {
    i * (RESOLUTION + 1) - i * i.saturating_sub(1) / 2 + j
}

fn unit(fa: f64, fb: f64) -> (f64, f64) {
    (0.5 * fa + fb, fa * H)
}

fn cells() -> impl Iterator<Item = [(usize, usize); 3]> {
    (0..RESOLUTION).flat_map(|i| {
        (0..RESOLUTION - i).flat_map(move |j| {
            let up = [(i, j), (i + 1, j), (i, j + 1)];
            let down = (i + j + 2 <= RESOLUTION).then_some([(i + 1, j), (i + 1, j + 1), (i, j + 1)]);
            std::iter::once(up).chain(down)
        })
    })
}

impl Field {
    fn estimate(cfg: &ScatterTernaryConfig, layout: &Layout, n: usize) -> Self {
        let points: Vec<(f64, f64)> = (0..n)
            .map(|i| layout.fractions(cfg.a_values[i], cfg.b_values[i], cfg.c_values[i]))
            .filter(|f| f.iter().all(|v| v.is_finite()))
            .map(|[fa, fb, _]| unit(fa, fb))
            .collect();
        let h2 = 2.0 * cfg.bandwidth.max(1e-3).powi(2);
        let mut density = vec![0.0; node(RESOLUTION, 0) + 1];
        for i in 0..=RESOLUTION {
            for j in 0..=RESOLUTION - i {
                let (x, y) = unit(i as f64 / RESOLUTION as f64, j as f64 / RESOLUTION as f64);
                density[node(i, j)] = points.iter().map(|(px, py)| (-((x - px).powi(2) + (y - py).powi(2)) / h2).exp()).sum();
            }
        }
        let peak = density.iter().cloned().fold(0.0, f64::max).max(1e-12);
        Field { density, peak }
    }

    fn at(&self, (i, j): (usize, usize)) -> f64 {
        self.density[node(i, j)] / self.peak
    }

    fn xy(layout: &Layout, (i, j): (usize, usize)) -> (f64, f64) {
        layout.display(i as f64 / RESOLUTION as f64, j as f64 / RESOLUTION as f64)
    }

    fn bands(&self, b: &mut Vec<u8>, layout: &Layout, cfg: &ScatterTernaryConfig) {
        let levels = cfg.levels.max(2);
        let scale = if cfg.colorscale.is_empty() { "viridis" } else { cfg.colorscale };
        push_b(b, b"<g class=\"sp-density\">");
        for band in 1..levels {
            let (lo, hi) = (band as f64 / levels as f64, (band + 1) as f64 / levels as f64);
            let mut d = Vec::<u8>::new();
            for tri in cells() {
                let corners: Vec<Corner> = tri.iter().map(|&v| (Self::xy(layout, v), self.at(v))).collect();
                let clipped = clip(&clip(&corners, lo, 1.0), hi, -1.0);
                for (k, ((x, y), _)) in clipped.iter().enumerate() {
                    push_b(&mut d, if k == 0 { b"M" } else { b"L" });
                    push_f2(&mut d, *x);
                    push_b(&mut d, b",");
                    push_f2(&mut d, *y);
                }
                if clipped.len() >= 3 {
                    push_b(&mut d, b"Z");
                }
            }
            if d.is_empty() {
                continue;
            }
            let t = band as f64 / (levels - 1).max(1) as f64;
            let col = hex6(lerp_rgb(0xffffff, colorscale_color(scale, t), 0.35 + 0.65 * t));
            push_b(b, b"<path d=\"");
            b.extend_from_slice(&d);
            push_b(b, b"\" fill=\"#");
            b.extend_from_slice(&col);
            push_b(b, b"\" stroke=\"#");
            b.extend_from_slice(&col);
            push_b(b, b"\" stroke-width=\"0.5\" stroke-linejoin=\"round\"/>");
        }
        push_b(b, b"</g>");
    }

    fn isolines(&self, b: &mut Vec<u8>, layout: &Layout, levels: usize) {
        for level in 1..levels {
            let t = level as f64 / levels as f64;
            let mut d = Vec::<u8>::new();
            for tri in cells() {
                let crossings: Vec<(f64, f64)> = [(0, 1), (1, 2), (2, 0)]
                    .iter()
                    .filter_map(|&(p, q)| {
                        let (vp, vq) = (self.at(tri[p]), self.at(tri[q]));
                        ((vp - t) * (vq - t) < 0.0).then(|| {
                            let s = (t - vp) / (vq - vp);
                            let ((x1, y1), (x2, y2)) = (Self::xy(layout, tri[p]), Self::xy(layout, tri[q]));
                            (x1 + s * (x2 - x1), y1 + s * (y2 - y1))
                        })
                    })
                    .collect();
                if let [(x1, y1), (x2, y2)] = crossings[..] {
                    push_b(&mut d, b"M");
                    push_f2(&mut d, x1);
                    push_b(&mut d, b",");
                    push_f2(&mut d, y1);
                    push_b(&mut d, b"L");
                    push_f2(&mut d, x2);
                    push_b(&mut d, b",");
                    push_f2(&mut d, y2);
                }
            }
            if d.is_empty() {
                continue;
            }
            push_b(b, b"<path class=\"sp-contour\" d=\"");
            b.extend_from_slice(&d);
            push_b(b, b"\" fill=\"none\" stroke=\"#0f172a\" stroke-opacity=\"0.45\" stroke-width=\"0.9\"/>");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_indices_cover_the_triangular_lattice_without_gaps() {
        let mut seen = Vec::new();
        for i in 0..=RESOLUTION {
            for j in 0..=RESOLUTION - i {
                seen.push(node(i, j));
            }
        }
        let expected: Vec<usize> = (0..seen.len()).collect();
        assert_eq!(seen, expected);
    }

    #[test]
    fn clipping_a_linear_triangle_keeps_only_the_band_side() {
        let tri: Vec<Corner> = vec![((0.0, 0.0), 0.0), ((1.0, 0.0), 1.0), ((0.0, 1.0), 0.0)];
        let above = clip(&tri, 0.5, 1.0);
        assert_eq!(above.len(), 3);
        assert!(above.iter().all(|(_, v)| *v >= 0.5));
        let below = clip(&tri, 0.5, -1.0);
        assert_eq!(below.len(), 4);
        assert!(clip(&tri, 2.0, 1.0).is_empty());
    }

    #[test]
    fn the_lattice_splits_into_resolution_squared_cells() {
        assert_eq!(cells().count(), RESOLUTION * RESOLUTION);
    }
}
