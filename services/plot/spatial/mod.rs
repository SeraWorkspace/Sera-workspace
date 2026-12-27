pub mod packing;
pub mod relax;
pub mod tree;
pub mod voronoi;

use rayon::prelude::*;

const PARALLEL_FROM: usize = 2_048;

pub(crate) fn map_indices<T, F>(n: usize, f: F) -> Vec<T>
where
    T: Send,
    F: Fn(usize) -> T + Sync + Send,
{
    if n < PARALLEL_FROM {
        return (0..n).map(f).collect();
    }

    (0..n).into_par_iter().map(f).collect()
}

#[cfg(test)]
pub(crate) mod samples {
    pub(crate) struct Lcg(pub u64);

    impl Lcg {
        pub(crate) fn unit(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);

            (self.0 >> 33) as f64 / (1u64 << 31) as f64
        }

        pub(crate) fn points(&mut self, n: usize, w: f64, h: f64) -> Vec<(f64, f64)> {
            (0..n).map(|_| (self.unit() * w, self.unit() * h)).collect()
        }
    }

    pub(crate) fn bits(points: &[(f64, f64)]) -> Vec<(u64, u64)> {
        points.iter().map(|p| (p.0.to_bits(), p.1.to_bits())).collect()
    }
}
