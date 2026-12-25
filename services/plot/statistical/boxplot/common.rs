use crate::plot::statistical::common::{
    escape_xml, hex6, palette_color, push_b, push_f2, push_i, sort_indices, sorted, svg_axis_lines,
    svg_legend_item, svg_x_label, svg_y_label, truncate, Frame,
};

#[derive(Clone)]
pub struct BoxStats {
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    pub whisker_lo: f64,
    pub whisker_hi: f64,
    pub outliers: Vec<f64>,
    pub n: usize,
    pub mean: f64,
}

pub fn quartile(s: &[f64], q: f64) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let pos = q * (s.len().saturating_sub(1)) as f64;
    let lo = pos.floor() as usize;
    let hi = (pos.ceil() as usize).min(s.len() - 1);
    if lo == hi {
        s[lo]
    } else {
        s[lo] + (s[hi] - s[lo]) * (pos - lo as f64)
    }
}

fn by_value(a: &f64, b: &f64) -> std::cmp::Ordering {
    a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
}

fn rank_pair(s: &mut [f64], k: usize, ceiling: f64) -> (f64, f64) {
    let (_, at, above) = s.select_nth_unstable_by(k, by_value);
    let next = above.iter().copied().fold(ceiling, f64::min);

    (*at, next)
}

fn quantile_from(pair: (f64, f64), q: f64, n: usize) -> f64 {
    let pos = q * n.saturating_sub(1) as f64;
    let lo = pos.floor() as usize;
    let hi = (pos.ceil() as usize).min(n - 1);

    if lo == hi {
        pair.0
    } else {
        pair.0 + (pair.1 - pair.0) * (pos - lo as f64)
    }
}

fn quantile_rank(q: f64, n: usize) -> usize {
    (q * n.saturating_sub(1) as f64).floor() as usize
}

fn quartiles_in_place(s: &mut [f64]) -> (f64, f64, f64) {
    let n = s.len();
    let k2 = quantile_rank(0.5, n);
    let mid = rank_pair(s, k2, f64::INFINITY);
    let (lower, upper) = s.split_at_mut(k2);

    let k1 = quantile_rank(0.25, n);
    let low = if k1 == k2 {
        mid
    } else {
        rank_pair(lower, k1, mid.0)
    };

    let k3 = quantile_rank(0.75, n);
    let high = rank_pair(upper, k3 - k2, f64::INFINITY);

    (
        quantile_from(low, 0.25, n),
        quantile_from(mid, 0.5, n),
        quantile_from(high, 0.75, n),
    )
}

struct Spread {
    whisker_lo: f64,
    whisker_hi: f64,
    outliers: Vec<f64>,
    sum: f64,
}

fn spread(s: &[f64], q1: f64, q3: f64) -> Spread {
    let iqr = q3 - q1;
    let fence_lo = q1 - 1.5 * iqr;
    let fence_hi = q3 + 1.5 * iqr;

    let mut out = Spread {
        whisker_lo: q1,
        whisker_hi: q3,
        outliers: Vec::new(),
        sum: 0.0,
    };

    for &v in s {
        out.sum += v;

        if v >= fence_lo {
            out.whisker_lo = out.whisker_lo.min(v);
        }

        if v <= fence_hi {
            out.whisker_hi = out.whisker_hi.max(v);
        }

        if v < fence_lo || v > fence_hi {
            out.outliers.push(v);
        }
    }

    out.outliers.sort_unstable_by(by_value);
    out
}

pub fn compute_box(vals: &[f64]) -> BoxStats {
    let mut s: Vec<f64> = vals.iter().copied().filter(|v| v.is_finite()).collect();
    if s.is_empty() {
        return BoxStats {
            q1: 0.0,
            median: 0.0,
            q3: 0.0,
            whisker_lo: 0.0,
            whisker_hi: 0.0,
            outliers: Vec::new(),
            n: 0,
            mean: 0.0,
        };
    }

    let (q1, median, q3) = quartiles_in_place(&mut s);
    let Spread {
        whisker_lo,
        whisker_hi,
        outliers,
        sum,
    } = spread(&s, q1, q3);
    let n = s.len();

    BoxStats {
        q1,
        median,
        q3,
        whisker_lo,
        whisker_hi,
        outliers,
        n,
        mean: sum / n as f64,
    }
}

pub fn group_values(cats: &[String], vals: &[f64]) -> (Vec<String>, Vec<Vec<f64>>) {
    let n = cats.len().min(vals.len());
    let mut keys: Vec<String> = Vec::new();
    let mut groups: Vec<Vec<f64>> = Vec::new();
    let mut index: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut run: Option<(&str, usize)> = None;

    for i in 0..n {
        let cat = cats[i].as_str();
        let slot = match run {
            Some((prev, slot)) if prev == cat => slot,
            _ => *index.entry(cat).or_insert_with(|| {
                keys.push(cats[i].clone());
                groups.push(Vec::new());
                keys.len() - 1
            }),
        };

        groups[slot].push(vals[i]);
        run = Some((cat, slot));
    }

    (keys, groups)
}

pub struct GlobalRange {
    pub y_min: f64,
    pub y_max: f64,
    pub range_y: f64,
}

pub fn global_range(stats: &[BoxStats]) -> GlobalRange {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for s in stats {
        lo = lo.min(s.whisker_lo);
        hi = hi.max(s.whisker_hi);
        for &o in &s.outliers {
            lo = lo.min(o);
            hi = hi.max(o);
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        lo = 0.0;
        hi = 1.0;
    }
    let pad = (hi - lo).abs().max(1.0) * 0.06;
    let y_min = lo - pad;
    let y_max = hi + pad;
    GlobalRange {
        y_min,
        y_max,
        range_y: (y_max - y_min).max(1.0),
    }
}

pub fn sorted_groups(
    cats: Vec<String>,
    groups: Vec<Vec<f64>>,
    stats: Vec<BoxStats>,
    sort_order: &str,
) -> (Vec<String>, Vec<Vec<f64>>, Vec<BoxStats>) {
    let medians: Vec<f64> = stats.iter().map(|s| s.median).collect();
    let idx = sort_indices(cats.len(), &medians, &cats, sort_order);
    let cats = sorted(&idx, &cats);
    let groups = sorted(&idx, &groups);
    let stats = sorted(&idx, &stats);
    (cats, groups, stats)
}

pub fn make_frame(cfg: &super::config::BoxplotConfig, n_cats: usize, legend_w: i32) -> Frame {
    Frame::new_html(
        cfg.title,
        cfg.width,
        cfg.height,
        62,
        44,
        54,
        legend_w,
        n_cats * 600 + 4096,
    )
}

pub fn beeswarm_offsets(py: &[i32], r: f64, max_offset: f64) -> Vec<f64> {
    let n = py.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| py[i]);
    let mut placed: Vec<(f64, f64)> = Vec::with_capacity(n);
    let mut offsets = vec![0.0f64; n];
    let step = (r * 1.05).max(1.0);
    let min_dist = 2.0 * r;
    for &i in &order {
        let y = py[i] as f64;
        let start = placed.partition_point(|&(py2, _)| y - py2 >= min_dist);
        let window = &placed[start..];
        let dx;
        let mut k = 0i32;
        loop {
            let candidate = if k == 0 {
                0.0
            } else if k % 2 == 1 {
                ((k + 1) / 2) as f64 * step
            } else {
                -(k / 2) as f64 * step
            };
            let collides = window.iter().any(|&(py2, pdx)| {
                let dyv = y - py2;
                let dxv = candidate - pdx;
                (dxv * dxv + dyv * dyv).sqrt() < min_dist
            });
            if !collides || candidate.abs() >= max_offset {
                dx = candidate.clamp(-max_offset, max_offset);
                break;
            }
            k += 1;
        }
        offsets[i] = dx;
        placed.push((y, dx));
    }
    offsets
}

pub fn rng_next(state: &mut u64) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    ((*state >> 11) & ((1u64 << 53) - 1)) as f64 / ((1u64 << 53) as f64)
}

pub fn draw_box_vertical(
    f: &mut Frame,
    cx: i32,
    box_hw: i32,
    st: &BoxStats,
    color: u32,
    fill_opacity: f64,
    stroke_width: f64,
    notch: bool,
    cat: &str,
    series_idx: i32,
    y_min: f64,
    range_y: f64,
) {
    let pt = f.pt;
    let ph = f.ph;
    let hx = hex6(color);
    let yv = |v: f64| pt + ph - ((v - y_min) / range_y * ph as f64) as i32;
    let y_q1 = yv(st.q1);
    let y_med = yv(st.median);
    let y_q3 = yv(st.q3);
    let y_wlo = yv(st.whisker_lo);
    let y_whi = yv(st.whisker_hi);
    let box_top = y_q3.min(y_q1);
    let box_bot = y_q3.max(y_q1);
    let box_h = (box_bot - box_top).max(2);

    push_b(&mut f.buf, b"<line x1=\"");
    push_i(&mut f.buf, cx);
    push_b(&mut f.buf, b"\" y1=\"");
    push_i(&mut f.buf, y_whi);
    push_b(&mut f.buf, b"\" x2=\"");
    push_i(&mut f.buf, cx);
    push_b(&mut f.buf, b"\" y2=\"");
    push_i(&mut f.buf, box_top);
    push_b(&mut f.buf, b"\" stroke=\"#6b7280\" stroke-width=\"1.4\"/>");

    push_b(&mut f.buf, b"<line x1=\"");
    push_i(&mut f.buf, cx);
    push_b(&mut f.buf, b"\" y1=\"");
    push_i(&mut f.buf, box_bot);
    push_b(&mut f.buf, b"\" x2=\"");
    push_i(&mut f.buf, cx);
    push_b(&mut f.buf, b"\" y2=\"");
    push_i(&mut f.buf, y_wlo);
    push_b(&mut f.buf, b"\" stroke=\"#6b7280\" stroke-width=\"1.4\"/>");

    push_b(&mut f.buf, b"<line x1=\"");
    push_i(&mut f.buf, cx - box_hw / 2);
    push_b(&mut f.buf, b"\" y1=\"");
    push_i(&mut f.buf, y_whi);
    push_b(&mut f.buf, b"\" x2=\"");
    push_i(&mut f.buf, cx + box_hw / 2);
    push_b(&mut f.buf, b"\" y2=\"");
    push_i(&mut f.buf, y_whi);
    push_b(&mut f.buf, b"\" stroke=\"#6b7280\" stroke-width=\"1.4\"/>");

    push_b(&mut f.buf, b"<line x1=\"");
    push_i(&mut f.buf, cx - box_hw / 2);
    push_b(&mut f.buf, b"\" y1=\"");
    push_i(&mut f.buf, y_wlo);
    push_b(&mut f.buf, b"\" x2=\"");
    push_i(&mut f.buf, cx + box_hw / 2);
    push_b(&mut f.buf, b"\" y2=\"");
    push_i(&mut f.buf, y_wlo);
    push_b(&mut f.buf, b"\" stroke=\"#6b7280\" stroke-width=\"1.4\"/>");

    if notch && st.n > 1 {
        let ci = 1.57 * (st.q3 - st.q1) / (st.n as f64).sqrt();
        let yn_lo = yv(st.median - ci);
        let yn_hi = yv(st.median + ci);
        let nw = (box_hw as f64 * 0.55).max(2.0) as i32;
        push_b(&mut f.buf, b"<polygon data-idx=\"");
        push_i(&mut f.buf, series_idx);
        push_b(&mut f.buf, b"\" data-lbl=\"");
        escape_xml(&mut f.buf, cat);
        push_b(&mut f.buf, b"\" data-kv-Median=\"");
        push_f2(&mut f.buf, st.median);
        push_b(&mut f.buf, b"\" data-kv-Q1=\"");
        push_f2(&mut f.buf, st.q1);
        push_b(&mut f.buf, b"\" data-kv-Q3=\"");
        push_f2(&mut f.buf, st.q3);
        push_b(&mut f.buf, b"\" data-kv-N=\"");
        push_i(&mut f.buf, st.n as i32);
        push_b(&mut f.buf, b"\" points=\"");
        let pts = [
            (cx - box_hw, box_top),
            (cx + box_hw, box_top),
            (cx + box_hw, yn_hi),
            (cx + nw, y_med),
            (cx + box_hw, yn_lo),
            (cx + box_hw, box_bot),
            (cx - box_hw, box_bot),
            (cx - box_hw, yn_lo),
            (cx - nw, y_med),
            (cx - box_hw, yn_hi),
        ];
        for (i, (x, y)) in pts.iter().enumerate() {
            if i > 0 {
                push_b(&mut f.buf, b" ");
            }
            push_i(&mut f.buf, *x);
            push_b(&mut f.buf, b",");
            push_i(&mut f.buf, *y);
        }
        push_b(&mut f.buf, b"\" fill=\"#");
        f.buf.extend_from_slice(&hx);
        push_b(&mut f.buf, b"\" fill-opacity=\"");
        push_f2(&mut f.buf, fill_opacity);
        push_b(&mut f.buf, b"\" stroke=\"#");
        f.buf.extend_from_slice(&hx);
        push_b(&mut f.buf, b"\" stroke-width=\"");
        push_f2(&mut f.buf, stroke_width);
        push_b(&mut f.buf, b"\"/>");
    } else {
        push_b(&mut f.buf, b"<rect data-idx=\"");
        push_i(&mut f.buf, series_idx);
        push_b(&mut f.buf, b"\" data-lbl=\"");
        escape_xml(&mut f.buf, cat);
        push_b(&mut f.buf, b"\" data-kv-Median=\"");
        push_f2(&mut f.buf, st.median);
        push_b(&mut f.buf, b"\" data-kv-Q1=\"");
        push_f2(&mut f.buf, st.q1);
        push_b(&mut f.buf, b"\" data-kv-Q3=\"");
        push_f2(&mut f.buf, st.q3);
        push_b(&mut f.buf, b"\" data-kv-Min=\"");
        push_f2(&mut f.buf, st.whisker_lo);
        push_b(&mut f.buf, b"\" data-kv-Max=\"");
        push_f2(&mut f.buf, st.whisker_hi);
        push_b(&mut f.buf, b"\" data-kv-Mean=\"");
        push_f2(&mut f.buf, st.mean);
        push_b(&mut f.buf, b"\" data-kv-N=\"");
        push_i(&mut f.buf, st.n as i32);
        push_b(&mut f.buf, b"\" data-kv-Outliers=\"");
        push_i(&mut f.buf, st.outliers.len() as i32);
        push_b(&mut f.buf, b"\" x=\"");
        push_i(&mut f.buf, cx - box_hw);
        push_b(&mut f.buf, b"\" y=\"");
        push_i(&mut f.buf, box_top);
        push_b(&mut f.buf, b"\" width=\"");
        push_i(&mut f.buf, box_hw * 2);
        push_b(&mut f.buf, b"\" height=\"");
        push_i(&mut f.buf, box_h);
        push_b(&mut f.buf, b"\" fill=\"#");
        f.buf.extend_from_slice(&hx);
        push_b(&mut f.buf, b"\" fill-opacity=\"");
        push_f2(&mut f.buf, fill_opacity);
        push_b(&mut f.buf, b"\" rx=\"3\" stroke=\"#");
        f.buf.extend_from_slice(&hx);
        push_b(&mut f.buf, b"\" stroke-width=\"");
        push_f2(&mut f.buf, stroke_width);
        push_b(&mut f.buf, b"\"/>");
    }

    push_b(&mut f.buf, b"<line x1=\"");
    push_i(&mut f.buf, cx - box_hw);
    push_b(&mut f.buf, b"\" y1=\"");
    push_i(&mut f.buf, y_med);
    push_b(&mut f.buf, b"\" x2=\"");
    push_i(&mut f.buf, cx + box_hw);
    push_b(&mut f.buf, b"\" y2=\"");
    push_i(&mut f.buf, y_med);
    push_b(&mut f.buf, b"\" stroke=\"#");
    f.buf.extend_from_slice(&hx);
    push_b(&mut f.buf, b"\" stroke-width=\"2.4\"/>");
}

pub fn draw_outliers_vertical(
    f: &mut Frame,
    cx: i32,
    st: &BoxStats,
    color: u32,
    radius: f64,
    y_min: f64,
    range_y: f64,
) {
    let hx = hex6(color);
    for &ov in &st.outliers {
        let oy = f.pt + f.ph - ((ov - y_min) / range_y * f.ph as f64) as i32;
        push_b(&mut f.buf, b"<circle cx=\"");
        push_i(&mut f.buf, cx);
        push_b(&mut f.buf, b"\" cy=\"");
        push_i(&mut f.buf, oy);
        push_b(&mut f.buf, b"\" r=\"");
        push_f2(&mut f.buf, radius);
        push_b(&mut f.buf, b"\" fill=\"#");
        f.buf.extend_from_slice(&hx);
        push_b(
            &mut f.buf,
            b"\" fill-opacity=\"0.75\" stroke=\"#fff\" stroke-width=\"0.8\"/>",
        );
    }
}

pub fn draw_cat_label(f: &mut Frame, cx: i32, cat: &str) {
    push_b(&mut f.buf, b"<text x=\"");
    push_i(&mut f.buf, cx);
    push_b(&mut f.buf, b"\" y=\"");
    push_i(&mut f.buf, f.pt + f.ph + 16);
    push_b(&mut f.buf, b"\" text-anchor=\"middle\" font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#6b7280\" class=\"sp-xt\">");
    escape_xml(&mut f.buf, truncate(cat, 22));
    push_b(&mut f.buf, b"</text>");
}

pub fn finish_frame(
    f: &mut Frame,
    cats: &[String],
    palette: &[u32],
    x_label: &str,
    y_label: &str,
    legend_w: i32,
) {
    if cats.len() > 1 && legend_w > 30 {
        let lx = f.w - legend_w + 12;
        for (ci, cat) in cats.iter().enumerate() {
            svg_legend_item(
                &mut f.buf,
                ci as i32,
                cat,
                palette_color(palette, ci),
                lx,
                f.pt + ci as i32 * 22,
                14,
            );
        }
    }
    svg_x_label(&mut f.buf, x_label, f.pl + f.pw / 2, f.h - 4);
    svg_y_label(&mut f.buf, y_label, 14, f.pt, f.ph);
}

pub fn open_axes(f: &mut Frame, title: &str, gridlines: bool, y_min: f64, y_max: f64) {
    f.open(title, false);
    f.y_grid(5, y_min, y_max, gridlines);
    svg_axis_lines(&mut f.buf, f.pl, f.pt, f.pw, f.ph);
}

pub fn open_axes_horizontal(f: &mut Frame, title: &str, gridlines: bool, x_min: f64, x_max: f64) {
    f.open(title, false);
    f.x_grid(5, x_min, x_max, gridlines);
    svg_axis_lines(&mut f.buf, f.pl, f.pt, f.pw, f.ph);
}

#[cfg(test)]
mod selection_tests {
    use super::{compute_box, group_values, quartile, BoxStats};

    fn sorted_reference(vals: &[f64]) -> BoxStats {
        let mut s: Vec<f64> = vals.iter().copied().filter(|v| v.is_finite()).collect();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let q1 = quartile(&s, 0.25);
        let median = quartile(&s, 0.5);
        let q3 = quartile(&s, 0.75);
        let iqr = q3 - q1;
        let fence_lo = q1 - 1.5 * iqr;
        let fence_hi = q3 + 1.5 * iqr;

        BoxStats {
            q1,
            median,
            q3,
            whisker_lo: s
                .iter()
                .copied()
                .filter(|&v| v >= fence_lo)
                .fold(q1, f64::min),
            whisker_hi: s
                .iter()
                .copied()
                .filter(|&v| v <= fence_hi)
                .fold(q3, f64::max),
            outliers: s
                .iter()
                .copied()
                .filter(|&v| v < fence_lo || v > fence_hi)
                .collect(),
            n: s.len(),
            mean: s.iter().sum::<f64>() / s.len().max(1) as f64,
        }
    }

    fn noise(n: usize, seed: u64) -> Vec<f64> {
        let mut state = seed | 1;

        (0..n)
            .map(|i| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let u = (state >> 11) as f64 / (1u64 << 53) as f64;
                let tail = if i % 97 == 0 { 40.0 } else { 1.0 };
                ((u - 0.5) * 20.0 * tail * 4.0).round() / 4.0
            })
            .collect()
    }

    fn assert_same(got: &BoxStats, want: &BoxStats, n: usize) {
        assert_eq!(got.q1.to_bits(), want.q1.to_bits(), "q1 at n={n}");
        assert_eq!(
            got.median.to_bits(),
            want.median.to_bits(),
            "median at n={n}"
        );
        assert_eq!(got.q3.to_bits(), want.q3.to_bits(), "q3 at n={n}");
        assert_eq!(got.whisker_lo, want.whisker_lo, "whisker_lo at n={n}");
        assert_eq!(got.whisker_hi, want.whisker_hi, "whisker_hi at n={n}");
        assert_eq!(got.outliers, want.outliers, "outliers at n={n}");
        assert_eq!(got.n, want.n, "count at n={n}");
        assert!(
            (got.mean - want.mean).abs() <= 1e-9 * want.mean.abs().max(1.0),
            "mean at n={n}"
        );
    }

    #[test]
    fn selection_quartiles_match_the_sorted_reference_for_every_small_size() {
        for n in 1..64 {
            let vals = noise(n, n as u64 * 7919);
            assert_same(&compute_box(&vals), &sorted_reference(&vals), n);
        }
    }

    #[test]
    fn selection_quartiles_match_the_sorted_reference_on_large_tailed_samples() {
        for (n, seed) in [(1_000, 3), (25_001, 11), (250_000, 29)] {
            let vals = noise(n, seed);
            assert_same(&compute_box(&vals), &sorted_reference(&vals), n);
        }
    }

    #[test]
    fn non_finite_values_are_ignored_like_before() {
        let vals = [
            3.0,
            f64::NAN,
            1.0,
            f64::INFINITY,
            2.0,
            f64::NEG_INFINITY,
            9.0,
        ];
        assert_same(&compute_box(&vals), &sorted_reference(&vals), vals.len());
    }

    #[test]
    fn heavy_ties_keep_the_same_quartiles_and_outliers() {
        let vals: Vec<f64> = (0..10_000)
            .map(|i| (i % 3) as f64 + if i % 1000 == 0 { 50.0 } else { 0.0 })
            .collect();
        assert_same(&compute_box(&vals), &sorted_reference(&vals), vals.len());
    }

    #[test]
    fn grouping_keeps_first_seen_order_with_runs_and_interleaving() {
        let cats: Vec<String> = ["b", "b", "a", "b", "c", "c", "a"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let vals = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let (keys, groups) = group_values(&cats, &vals);
        assert_eq!(keys, vec!["b", "a", "c"]);
        assert_eq!(
            groups,
            vec![vec![1.0, 2.0, 4.0], vec![3.0, 7.0], vec![5.0, 6.0]]
        );
    }
}
