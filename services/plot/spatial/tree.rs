const LEAF: usize = 12;

#[derive(Clone, Copy)]
struct Site {
    at: [f64; 2],
    index: u32,
}

pub struct PointTree {
    sites: Vec<Site>,
    strays: Vec<u32>,
}

impl PointTree {
    pub fn new(points: &[(f64, f64)]) -> Self {
        Self::with_offset(points, 0)
    }

    pub fn with_offset(points: &[(f64, f64)], offset: usize) -> Self {
        let mut sites = Vec::with_capacity(points.len());
        let mut strays = Vec::new();

        for (i, &(x, y)) in points.iter().enumerate() {
            let index = (offset + i) as u32;

            if x.is_finite() && y.is_finite() {
                sites.push(Site { at: [x, y], index });
            } else {
                strays.push(index);
            }
        }

        arrange(&mut sites, 0);

        PointTree { sites, strays }
    }

    pub fn within(&self, center: (f64, f64), reach: f64, found: &mut Vec<u32>) {
        found.clear();
        found.extend_from_slice(&self.strays);

        let center = [center.0, center.1];
        let bounded = center.iter().all(|c| c.is_finite()) && reach.is_finite();

        if bounded {
            collect(&self.sites, 0, center, reach, found);
        } else {
            found.extend(self.sites.iter().map(|s| s.index));
        }

        found.sort_unstable();
    }

    pub fn nearest_distance2(&self, center: (f64, f64), skip: usize) -> Option<f64> {
        let mut best = f64::MAX;

        nearest(&self.sites, 0, [center.0, center.1], skip as u32, &mut best);

        (best < f64::MAX).then_some(best)
    }
}

fn arrange(sites: &mut [Site], axis: usize) {
    if sites.len() <= LEAF {
        return;
    }

    let mid = sites.len() / 2;

    sites.select_nth_unstable_by(mid, |a, b| a.at[axis].total_cmp(&b.at[axis]));

    let (low, high) = sites.split_at_mut(mid);

    arrange(low, 1 - axis);
    arrange(&mut high[1..], 1 - axis);
}

fn distance2(site: &Site, center: [f64; 2]) -> f64 {
    let dx = center[0] - site.at[0];
    let dy = center[1] - site.at[1];

    dx * dx + dy * dy
}

fn collect(sites: &[Site], axis: usize, center: [f64; 2], reach: f64, found: &mut Vec<u32>) {
    let near = |site: &&Site| distance2(site, center) <= reach * reach;

    if sites.len() <= LEAF {
        found.extend(sites.iter().filter(near).map(|s| s.index));
        return;
    }

    let mid = sites.len() / 2;
    let split = sites[mid].at[axis];

    if center[axis] - reach <= split {
        collect(&sites[..mid], 1 - axis, center, reach, found);
    }

    found.extend(sites[mid..=mid].iter().filter(near).map(|s| s.index));

    if center[axis] + reach >= split {
        collect(&sites[mid + 1..], 1 - axis, center, reach, found);
    }
}

fn nearest(sites: &[Site], axis: usize, center: [f64; 2], skip: u32, best: &mut f64) {
    let mut visit = |site: &Site| {
        let d2 = distance2(site, center);

        if site.index != skip && d2 < *best {
            *best = d2;
        }
    };

    if sites.len() <= LEAF {
        sites.iter().for_each(visit);
        return;
    }

    let mid = sites.len() / 2;
    let gap = center[axis] - sites[mid].at[axis];

    visit(&sites[mid]);

    let (first, second) = if gap < 0.0 {
        (&sites[..mid], &sites[mid + 1..])
    } else {
        (&sites[mid + 1..], &sites[..mid])
    };

    nearest(first, 1 - axis, center, skip, best);

    if gap * gap < *best {
        nearest(second, 1 - axis, center, skip, best);
    }
}

#[cfg(test)]
mod tests {
    use super::super::samples::Lcg;
    use super::*;

    #[test]
    fn within_returns_every_neighbour_in_index_order() {
        let points = Lcg(3).points(900, 100.0, 60.0);
        let tree = PointTree::new(&points);
        let mut found = Vec::new();

        for (i, &center) in points.iter().enumerate() {
            let reach = 1.0 + (i % 40) as f64;

            tree.within(center, reach, &mut found);

            let expected: Vec<u32> = points
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    let (dx, dy) = (center.0 - p.0, center.1 - p.1);

                    dx * dx + dy * dy <= reach * reach
                })
                .map(|(j, _)| j as u32)
                .collect();

            assert_eq!(found, expected);
        }
    }

    #[test]
    fn nearest_distance_equals_the_full_scan() {
        let points = Lcg(5).points(700, 10.0, 10.0);
        let tree = PointTree::new(&points);

        for (i, a) in points.iter().enumerate() {
            let expected = points
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, b)| {
                    let (dx, dy) = (a.0 - b.0, a.1 - b.1);

                    dx * dx + dy * dy
                })
                .fold(f64::MAX, f64::min);

            assert_eq!(tree.nearest_distance2(*a, i), Some(expected));
        }
    }

    #[test]
    fn points_without_a_position_are_always_reported() {
        let tree = PointTree::new(&[(0.0, 0.0), (f64::NAN, 1.0), (50.0, 50.0)]);
        let mut found = Vec::new();

        tree.within((0.0, 0.0), 1.0, &mut found);

        assert_eq!(found, [0, 1]);
    }
}
