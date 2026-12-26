use crate::plot::statistical::common::{push_b, push_f2};

pub struct SankeyLayout {
    pub n_nodes:  usize,
    pub layers:   Vec<usize>,
    pub y:        Vec<f64>,
    pub h:        Vec<f64>,
    pub x:        Vec<f64>,
    pub n_layers: usize,
}

pub const SANKEY_FOCUS_JS: &str = "<script>(function(){var s=document.currentScript.previousElementSibling;if(!s||s.tagName.toLowerCase()!=='svg')return;var L=[].slice.call(s.querySelectorAll('.sp-link')),N=[].slice.call(s.querySelectorAll('.sp-node')),on=null;function walk(i,from,to,links){var nodes=new Set([i]),stack=[i];while(stack.length){var c=stack.pop();L.forEach(function(l){if(l.getAttribute(from)===c){links.add(l);var j=l.getAttribute(to);if(!nodes.has(j)){nodes.add(j);stack.push(j);}}});}return nodes;}function show(i){var links=new Set(),down=walk(i,'data-src','data-tgt',links),up=walk(i,'data-tgt','data-src',links);L.forEach(function(l){l.style.opacity=links.has(l)?'1':'0.12';});N.forEach(function(n){var k=n.getAttribute('data-idx');n.style.opacity=down.has(k)||up.has(k)?'1':'0.3';});}function clear(){L.concat(N).forEach(function(e){e.style.opacity='';});}L.concat(N).forEach(function(e){e.style.transition='opacity .2s';});N.forEach(function(n){n.style.cursor='pointer';n.addEventListener('click',function(e){e.stopPropagation();var i=n.getAttribute('data-idx');if(on===i){on=null;clear();}else{on=i;show(i);}});});s.addEventListener('click',function(){if(on!==null){on=null;clear();}});})();</script>";

const RELAX_SWEEPS: usize = 6;

struct Stack {
    pad_t: f64,
    plot_h: f64,
    node_gap: f64,
    scale: f64,
}

impl Stack {
    fn place(&self, by_layer: &[Vec<usize>], node_val: &[f64], node_y: &mut [f64], node_h: &mut [f64]) {
        for layer in by_layer {
            let total_h: f64 = layer.iter().map(|&i| node_val[i] * self.scale).sum();
            let slack = (self.plot_h - total_h).max(0.0);
            let gap = if layer.len() > 1 { slack / (layer.len() as f64 - 1.0) } else { slack / 2.0 };
            let mut cur_y = if layer.len() == 1 { self.pad_t + slack / 2.0 } else { self.pad_t };
            for &i in layer {
                node_h[i] = (node_val[i] * self.scale).max(4.0);
                node_y[i] = cur_y;
                cur_y += node_h[i] + gap.max(self.node_gap);
            }
        }
    }
}

fn center(i: usize, node_y: &[f64], node_h: &[f64]) -> f64 {
    node_y[i] + node_h[i] / 2.0
}

fn reorder(layer: &mut [usize], links: &[Vec<(usize, f64)>], node_y: &[f64], node_h: &[f64]) {
    let key = |i: usize| -> f64 {
        let w: f64 = links[i].iter().map(|&(_, w)| w).sum();
        if w > 0.0 {
            links[i].iter().map(|&(j, w)| center(j, node_y, node_h) * w).sum::<f64>() / w
        } else {
            center(i, node_y, node_h)
        }
    };
    let mut keyed: Vec<(f64, usize)> = layer.iter().map(|&i| (key(i), i)).collect();
    keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    for (slot, (_, i)) in layer.iter_mut().zip(keyed) {
        *slot = i;
    }
}

pub struct Pins<'a> {
    pub node_x: &'a [f64],
    pub node_y: &'a [f64],
    pub pad_l: f64,
    pub pad_t: f64,
    pub plot_w: f64,
    pub plot_h: f64,
    pub node_width: f64,
}

impl SankeyLayout {
    pub fn pin(&mut self, p: &Pins<'_>) {
        for i in 0..self.n_nodes {
            if let Some(&fx) = p.node_x.get(i).filter(|v| v.is_finite()) {
                self.x[i] = p.pad_l + fx.clamp(0.0, 1.0) * (p.plot_w - p.node_width);
            }
            if let Some(&fy) = p.node_y.get(i).filter(|v| v.is_finite()) {
                let c = p.pad_t + fy.clamp(0.0, 1.0) * p.plot_h;
                self.y[i] = (c - self.h[i] / 2.0).max(p.pad_t).min((p.pad_t + p.plot_h - self.h[i]).max(p.pad_t));
            }
        }
    }
}

pub struct LinkSlot {
    pub y0: f64,
    pub y1: f64,
    pub h0: f64,
    pub h1: f64,
}

pub fn link_slots(layout: &SankeyLayout, sources: &[i32], targets: &[i32], weights: &[f64]) -> Vec<Option<LinkSlot>> {
    let n = layout.n_nodes;
    let e = sources.len().min(targets.len()).min(weights.len());
    let ends = |k: usize| -> Option<(usize, usize)> {
        let (s, t) = (sources[k] as usize, targets[k] as usize);
        (s < n && t < n).then_some((s, t))
    };
    let mut inflow = vec![0.0f64; n];
    let mut outflow = vec![0.0f64; n];
    for k in 0..e {
        if let Some((s, t)) = ends(k) {
            outflow[s] += weights[k];
            inflow[t] += weights[k];
        }
    }
    let through: Vec<f64> = (0..n).map(|i| inflow[i].max(outflow[i]).max(1e-12)).collect();
    let mid = |i: usize| center(i, &layout.y, &layout.h);
    let mut by_src: Vec<usize> = (0..e).filter(|&k| ends(k).is_some()).collect();
    let mut by_tgt = by_src.clone();
    by_src.sort_by(|&a, &b| mid(targets[a] as usize).partial_cmp(&mid(targets[b] as usize)).unwrap_or(std::cmp::Ordering::Equal));
    by_tgt.sort_by(|&a, &b| mid(sources[a] as usize).partial_cmp(&mid(sources[b] as usize)).unwrap_or(std::cmp::Ordering::Equal));
    let mut slots: Vec<Option<LinkSlot>> = (0..e).map(|_| None).collect();
    let mut off = vec![0.0f64; n];
    for &k in &by_src {
        let s = sources[k] as usize;
        let h0 = layout.h[s] * weights[k] / through[s];
        slots[k] = Some(LinkSlot { y0: layout.y[s] + off[s], y1: 0.0, h0, h1: 0.0 });
        off[s] += h0;
    }
    off.iter_mut().for_each(|v| *v = 0.0);
    for &k in &by_tgt {
        let t = targets[k] as usize;
        let h1 = layout.h[t] * weights[k] / through[t];
        if let Some(slot) = slots[k].as_mut() {
            slot.y1 = layout.y[t] + off[t];
            slot.h1 = h1;
        }
        off[t] += h1;
    }
    slots
}

pub fn compute_layout(
    n: usize,
    sources: &[i32],
    targets: &[i32],
    weights: &[f64],
    pad_l: i32,
    pad_t: i32,
    plot_w: i32,
    plot_h: i32,
    node_width: i32,
    node_gap: i32,
) -> SankeyLayout {
    compute_layout_impl(
        n, sources, targets, weights, pad_l, pad_t, plot_w, plot_h, node_width, node_gap, false,
    )
}

pub fn compute_layout_sorted(
    n: usize,
    sources: &[i32],
    targets: &[i32],
    weights: &[f64],
    pad_l: i32,
    pad_t: i32,
    plot_w: i32,
    plot_h: i32,
    node_width: i32,
    node_gap: i32,
) -> SankeyLayout {
    compute_layout_impl(
        n, sources, targets, weights, pad_l, pad_t, plot_w, plot_h, node_width, node_gap, true,
    )
}

fn out_edges(n: usize, sources: &[i32], targets: &[i32]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = vec![Vec::new(); n];

    for (&s, &t) in sources.iter().zip(targets) {
        let (s, t) = (s as usize, t as usize);

        if s < n && t < n && s != t {
            out[s].push(t);
        }
    }

    out
}

fn forward_in_edges(n: usize, sources: &[i32], targets: &[i32]) -> Vec<Vec<usize>> {
    const NEW: u8 = 0;
    const OPEN: u8 = 1;
    const DONE: u8 = 2;

    let out = out_edges(n, sources, targets);

    let mut has_input = vec![false; n];
    for &t in out.iter().flatten() {
        has_input[t] = true;
    }

    let roots = (0..n).filter(|&i| !has_input[i]).chain(0..n);

    let mut state = vec![NEW; n];
    let mut in_edges: Vec<Vec<usize>> = vec![Vec::new(); n];

    for root in roots {
        if state[root] != NEW {
            continue;
        }

        state[root] = OPEN;
        let mut stack = vec![(root, 0usize)];

        while let Some(top) = stack.last_mut() {
            let node = top.0;

            let Some(&child) = out[node].get(top.1) else {
                state[node] = DONE;
                stack.pop();
                continue;
            };

            top.1 += 1;

            if state[child] == OPEN {
                continue;
            }

            in_edges[child].push(node);

            if state[child] == NEW {
                state[child] = OPEN;
                stack.push((child, 0));
            }
        }
    }

    in_edges
}

fn compute_layout_impl(
    n: usize,
    sources: &[i32],
    targets: &[i32],
    weights: &[f64],
    pad_l: i32,
    pad_t: i32,
    plot_w: i32,
    plot_h: i32,
    node_width: i32,
    node_gap: i32,
    sort_by_value: bool,
) -> SankeyLayout {
    let e = sources.len().min(targets.len()).min(weights.len());

    let mut depth = vec![0usize; n];
    let in_edges = forward_in_edges(n, &sources[..e], &targets[..e]);
    let max_depth = n.saturating_sub(1);
    let mut changed = true;
    let mut passes = 0;
    while changed && passes < n {
        changed = false;
        passes += 1;
        for t in 0..n {
            for &s in &in_edges[t] {
                let d = (depth[s] + 1).min(max_depth);
                if d > depth[t] {
                    depth[t] = d;
                    changed = true;
                }
            }
        }
    }
    let n_layers = depth.iter().copied().max().unwrap_or(0) + 1;

    let mut by_layer: Vec<Vec<usize>> = vec![Vec::new(); n_layers];
    for i in 0..n {
        by_layer[depth[i]].push(i);
    }

    let layer_w = if n_layers > 1 {
        (plot_w - node_width) / (n_layers as i32 - 1).max(1)
    } else {
        plot_w / 2
    };

    let mut node_x = vec![0.0f64; n];
    for l in 0..n_layers {
        let x = pad_l as f64 + l as f64 * layer_w as f64;
        for &i in &by_layer[l] {
            node_x[i] = x;
        }
    }

    let mut inflow = vec![0.0f64; n];
    let mut outflow = vec![0.0f64; n];
    for k in 0..e {
        let s = sources[k] as usize;
        let t = targets[k] as usize;
        if s < n && t < n {
            outflow[s] += weights[k];
            inflow[t] += weights[k];
        }
    }
    let node_val: Vec<f64> = inflow
        .iter()
        .zip(&outflow)
        .map(|(&i, &o)| if i.max(o) == 0.0 { 1.0 } else { i.max(o) })
        .collect();
    if sort_by_value {
        for layer in by_layer.iter_mut() {
            layer.sort_by(|&a, &b| node_val[b].partial_cmp(&node_val[a]).unwrap_or(std::cmp::Ordering::Equal));
        }
    }
    let total: f64 = by_layer.iter().map(|layer| {
        layer.iter().map(|&i| node_val[i]).sum::<f64>()
    }).fold(0.0f64, f64::max);

    let scale = (plot_h as f64 - node_gap as f64 * n as f64) / total.max(1.0);
    let stack = Stack { pad_t: pad_t as f64, plot_h: plot_h as f64, node_gap: node_gap as f64, scale };

    let mut node_h = vec![0.0f64; n];
    let mut node_y = vec![0.0f64; n];
    stack.place(&by_layer, &node_val, &mut node_y, &mut node_h);
    if !sort_by_value {
        let mut ins: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
        let mut outs: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
        for k in 0..e {
            let (s, t) = (sources[k] as usize, targets[k] as usize);
            if s < n && t < n && s != t {
                ins[t].push((s, weights[k]));
                outs[s].push((t, weights[k]));
            }
        }
        for _ in 0..RELAX_SWEEPS {
            for l in 1..n_layers {
                reorder(&mut by_layer[l], &ins, &node_y, &node_h);
            }
            stack.place(&by_layer, &node_val, &mut node_y, &mut node_h);
            for l in (0..n_layers.saturating_sub(1)).rev() {
                reorder(&mut by_layer[l], &outs, &node_y, &node_h);
            }
            stack.place(&by_layer, &node_val, &mut node_y, &mut node_h);
        }
    }

    SankeyLayout {
        n_nodes:  n,
        layers:   depth,
        y:        node_y,
        h:        node_h,
        x:        node_x,
        n_layers,
    }
}

pub fn sankey_link_path(
    buf: &mut Vec<u8>,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    h0: f64,
    h1: f64,
    node_width: i32,
) {
    let sx = x0 + node_width as f64;
    let ex = x1;
    let cx = (sx + ex) / 2.0;
    push_b(buf, b"M");
    push_f2(buf, sx);
    push_b(buf, b",");
    push_f2(buf, y0);
    push_b(buf, b"C");
    push_f2(buf, cx);
    push_b(buf, b",");
    push_f2(buf, y0);
    push_b(buf, b" ");
    push_f2(buf, cx);
    push_b(buf, b",");
    push_f2(buf, y1);
    push_b(buf, b" ");
    push_f2(buf, ex);
    push_b(buf, b",");
    push_f2(buf, y1);
    push_b(buf, b"L");
    push_f2(buf, ex);
    push_b(buf, b",");
    push_f2(buf, y1 + h1);
    push_b(buf, b"C");
    push_f2(buf, cx);
    push_b(buf, b",");
    push_f2(buf, y1 + h1);
    push_b(buf, b" ");
    push_f2(buf, cx);
    push_b(buf, b",");
    push_f2(buf, y0 + h0);
    push_b(buf, b" ");
    push_f2(buf, sx);
    push_b(buf, b",");
    push_f2(buf, y0 + h0);
    push_b(buf, b"Z");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_self_loop_edge_does_not_deadlock_depth_propagation() {
        let sources = vec![0, 0];
        let targets = vec![0, 1];
        let weights = vec![2.0, 3.0];
        let layout = compute_layout(2, &sources, &targets, &weights, 0, 0, 600, 600, 18, 10);
        assert_eq!(layout.layers, vec![0, 1]);
    }

    #[test]
    fn a_two_node_cycle_terminates_with_bounded_layers() {
        let sources = vec![0, 1, 1];
        let targets = vec![1, 0, 2];
        let weights = vec![4.0, 2.0, 3.0];
        let layout = compute_layout(3, &sources, &targets, &weights, 0, 0, 600, 600, 18, 10);
        assert_eq!(layout.layers.len(), 3);
        assert!(layout.layers.iter().all(|&d| d < 3));
    }

    #[test]
    fn a_cycle_keeps_its_order_and_spreads_over_every_column() {
        let sources = vec![0, 1, 2];
        let targets = vec![1, 2, 0];
        let weights = vec![5.0, 3.0, 2.0];

        let layout = compute_layout(3, &sources, &targets, &weights, 0, 0, 600, 600, 18, 10);

        assert_eq!(layout.layers, vec![0, 1, 2]);
    }

    #[test]
    fn a_cycle_behind_a_source_starts_from_that_source() {
        let sources = vec![0, 1, 2, 3];
        let targets = vec![1, 2, 3, 1];
        let weights = vec![6.0, 5.0, 4.0, 2.0];

        let layout = compute_layout(4, &sources, &targets, &weights, 0, 0, 600, 600, 18, 10);

        assert_eq!(layout.layers, vec![0, 1, 2, 3]);
    }

    #[test]
    fn a_pass_through_node_is_as_tall_as_its_flow_not_twice_as_tall() {
        let sources = vec![0, 1];
        let targets = vec![1, 2];
        let weights = vec![5.0, 5.0];
        let layout = compute_layout(3, &sources, &targets, &weights, 0, 0, 600, 600, 18, 10);
        assert!((layout.h[1] - layout.h[0]).abs() < 1e-6);
        assert!((layout.h[1] - layout.h[2]).abs() < 1e-6);
    }
    fn crossings(layout: &SankeyLayout, src: &[i32], tgt: &[i32]) -> usize {
        let mid = |i: usize| layout.y[i] + layout.h[i] / 2.0;
        let mut c = 0;
        for a in 0..src.len() {
            for b in a + 1..src.len() {
                let (sa, ta, sb, tb) = (src[a] as usize, tgt[a] as usize, src[b] as usize, tgt[b] as usize);
                if layout.layers[sa] == layout.layers[sb] && layout.layers[ta] == layout.layers[tb] && (mid(sa) - mid(sb)) * (mid(ta) - mid(tb)) < 0.0 {
                    c += 1;
                }
            }
        }
        c
    }

    #[test]
    fn relaxation_untangles_a_twisted_two_layer_flow() {
        let src = [0, 1, 2];
        let tgt = [5, 4, 3];
        let w = [5.0, 5.0, 5.0];
        let layout = compute_layout(6, &src, &tgt, &w, 0, 0, 600, 400, 18, 10);
        assert_eq!(crossings(&layout, &src, &tgt), 0);
    }

    #[test]
    fn links_leave_and_enter_each_node_in_the_order_of_their_far_end() {
        let src = [0, 0];
        let tgt = [2, 1];
        let w = [5.0, 5.0];
        let layout = compute_layout(3, &src, &tgt, &w, 0, 0, 600, 400, 18, 10);
        let slots = link_slots(&layout, &src, &tgt, &w);
        let upper = if layout.y[1] < layout.y[2] { 1 } else { 0 };
        let lower = 1 - upper;
        assert!(slots[upper].as_ref().unwrap().y0 < slots[lower].as_ref().unwrap().y0);
    }

    #[test]
    fn pinned_nodes_land_where_asked_inside_the_plot() {
        let mut layout = compute_layout(2, &[0], &[1], &[4.0], 10, 20, 500, 300, 18, 10);
        layout.pin(&Pins { node_x: &[0.5], node_y: &[f64::NAN, 0.0], pad_l: 10.0, pad_t: 20.0, plot_w: 500.0, plot_h: 300.0, node_width: 18.0 });
        assert!((layout.x[0] - (10.0 + 0.5 * 482.0)).abs() < 1e-9);
        assert!((layout.y[1] - 20.0).abs() < 1e-9);
    }
}
