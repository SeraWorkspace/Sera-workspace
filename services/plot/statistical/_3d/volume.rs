use crate::plot::statistical::_3d::isosurface::isosurface_mesh;
use crate::plot::statistical::_3d::mesh3d::{render_painted_mesh3d_html, MeshPaint};
use crate::plot::{apply_bg3d, parse_all};

const CELL_CAP: usize = 40 * 40 * 40;
const DEFAULT_SURFACES: usize = 4;
const DEFAULT_OPACITY: f64 = 0.28;
const SLICE_OPACITY: f64 = 1.0;

type P3 = (f64, f64, f64);

pub struct Grid {
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
    pub zs: Vec<f64>,
    pub field: Vec<f64>,
}

#[derive(Default)]
pub struct Mesh {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub tri: Vec<i64>,
    pub values: Vec<f64>,
}

impl Mesh {
    fn vertex(&mut self, p: P3, value: f64) -> i64 {
        self.x.push(p.0);
        self.y.push(p.1);
        self.z.push(p.2);
        self.values.push(value);
        self.x.len() as i64 - 1
    }

    fn fan(&mut self, poly: &[(P3, f64)]) {
        if poly.len() < 3 {
            return;
        }
        let base: Vec<i64> = poly.iter().map(|&(p, v)| self.vertex(p, v)).collect();
        for k in 1..base.len() - 1 {
            self.tri.extend_from_slice(&[base[0], base[k], base[k + 1]]);
        }
    }

    fn absorb(&mut self, (x, y, z, tri): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<i64>), value: f64) {
        let offset = self.x.len() as i64;
        self.values.extend(std::iter::repeat_n(value, x.len()));
        self.x.extend(x);
        self.y.extend(y);
        self.z.extend(z);
        self.tri.extend(tri.into_iter().map(|t| t + offset));
    }
}

impl Grid {
    fn dims(&self) -> (usize, usize, usize) {
        (self.xs.len(), self.ys.len(), self.zs.len())
    }

    fn valid(&self) -> bool {
        let (nx, ny, nz) = self.dims();
        nx >= 2 && ny >= 2 && nz >= 2 && self.field.len() >= nx * ny * nz
    }

    fn at(&self, ix: usize, iy: usize, iz: usize) -> f64 {
        let (nx, ny, _) = self.dims();
        self.field[iz * ny * nx + iy * nx + ix]
    }

    fn point(&self, ix: usize, iy: usize, iz: usize) -> P3 {
        (self.xs[ix], self.ys[iy], self.zs[iz])
    }

    pub fn thinned(self, cap: usize) -> Grid {
        let (nx, ny, nz) = self.dims();
        let cells = nx * ny * nz;
        if !self.valid() || cells <= cap {
            return self;
        }
        let stride = ((cells as f64 / cap as f64).cbrt().ceil() as usize).max(2);
        let keep = |n: usize| -> Vec<usize> {
            let mut idx: Vec<usize> = (0..n).step_by(stride).collect();
            if idx.last() != Some(&(n - 1)) {
                idx.push(n - 1);
            }
            idx
        };
        let (kx, ky, kz) = (keep(nx), keep(ny), keep(nz));
        let mut field = Vec::with_capacity(kx.len() * ky.len() * kz.len());
        for &iz in &kz {
            for &iy in &ky {
                field.extend(kx.iter().map(|&ix| self.at(ix, iy, iz)));
            }
        }
        Grid { xs: kx.iter().map(|&i| self.xs[i]).collect(), ys: ky.iter().map(|&i| self.ys[i]).collect(), zs: kz.iter().map(|&i| self.zs[i]).collect(), field }
    }

    pub fn range(&self) -> (f64, f64) {
        self.field.iter().filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v)))
    }

    fn plane(&self, axis: usize, at: usize) -> Vec<[(usize, usize, usize); 4]> {
        let (nx, ny, nz) = self.dims();
        let (na, nb) = match axis {
            0 => (ny, nz),
            1 => (nx, nz),
            _ => (nx, ny),
        };
        let place = move |a: usize, b: usize| match axis {
            0 => (at, a, b),
            1 => (a, at, b),
            _ => (a, b, at),
        };
        (0..na - 1).flat_map(|a| (0..nb - 1).map(move |b| [place(a, b), place(a + 1, b), place(a + 1, b + 1), place(a, b + 1)])).collect()
    }

    fn extent(&self, axis: usize) -> usize {
        [self.xs.len(), self.ys.len(), self.zs.len()][axis]
    }

    fn faces(&self) -> Vec<[(usize, usize, usize); 4]> {
        (0..3).flat_map(|axis| [0, self.extent(axis) - 1].map(|at| self.plane(axis, at))).flatten().collect()
    }

    fn slice(&self, axis: usize) -> Vec<[(usize, usize, usize); 4]> {
        self.plane(axis, self.extent(axis) / 2)
    }

    fn corners(&self, quad: &[(usize, usize, usize); 4]) -> [(P3, f64); 4] {
        quad.map(|(ix, iy, iz)| (self.point(ix, iy, iz), self.at(ix, iy, iz)))
    }
}

fn clip(poly: &[(P3, f64)], level: f64) -> Vec<(P3, f64)> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    for (k, &(p, vp)) in poly.iter().enumerate() {
        let (q, vq) = poly[(k + 1) % poly.len()];
        if vp >= level {
            out.push((p, vp));
        }
        if (vp >= level) != (vq >= level) {
            let s = (level - vp) / (vq - vp);
            out.push(((p.0 + s * (q.0 - p.0), p.1 + s * (q.1 - p.1), p.2 + s * (q.2 - p.2)), level));
        }
    }
    out
}

pub fn levels(lo: f64, hi: f64, count: usize) -> Vec<f64> {
    match count {
        0 => Vec::new(),
        1 => vec![(lo + hi) / 2.0],
        n => (0..n).map(|k| lo + (hi - lo) * k as f64 / (n - 1) as f64).collect(),
    }
}

pub fn axis_of(key: &str) -> Option<usize> {
    match key.trim().to_ascii_lowercase().as_str() {
        "x" => Some(0),
        "y" => Some(1),
        "z" => Some(2),
        _ => None,
    }
}

pub struct VolumeSpec {
    pub isomin: f64,
    pub isomax: f64,
    pub surfaces: usize,
    pub caps: bool,
    pub slices: Vec<usize>,
}

pub fn volume_mesh(grid: &Grid, spec: &VolumeSpec) -> (Mesh, Mesh) {
    let mut shells = Mesh::default();
    if !grid.valid() {
        return (shells, Mesh::default());
    }
    for level in levels(spec.isomin, spec.isomax, spec.surfaces) {
        shells.absorb(isosurface_mesh(&grid.xs, &grid.ys, &grid.zs, &grid.field, level), level);
        if spec.caps {
            for quad in grid.faces() {
                let c = grid.corners(&quad);
                shells.fan(&clip(&[c[0], c[1], c[2]], level));
                shells.fan(&clip(&[c[0], c[2], c[3]], level));
            }
        }
    }
    let mut planes = Mesh::default();
    for &axis in &spec.slices {
        for quad in grid.slice(axis) {
            let c = grid.corners(&quad);
            planes.fan(&c);
        }
    }
    (shells, planes)
}

fn merged(mut a: Mesh, b: Mesh) -> Mesh {
    let offset = a.x.len() as i64;
    a.x.extend(b.x);
    a.y.extend(b.y);
    a.z.extend(b.z);
    a.values.extend(b.values);
    a.tri.extend(b.tri.into_iter().map(|t| t + offset));
    a
}

#[crate::chart_demo("x=[-2,-1,0,1,2], y=[-2,-1,0,1,2], z=[-2,-1,0,1,2], field=[12,9,8,9,12,9,6,5,6,9,8,5,4,5,8,9,6,5,6,9,12,9,8,9,12,9,6,5,6,9,6,3,2,3,6,5,2,1,2,5,6,3,2,3,6,9,6,5,6,9,8,5,4,5,8,5,2,1,2,5,4,1,0,1,4,5,2,1,2,5,8,5,4,5,8,9,6,5,6,9,6,3,2,3,6,5,2,1,2,5,6,3,2,3,6,9,6,5,6,9,12,9,8,9,12,9,6,5,6,9,8,5,4,5,8,9,6,5,6,9,12,9,8,9,12], isomin=1.5, isomax=7.5, surface_count=4")]
#[crate::params(paramsList["title", "x", "y", "z", "field", "isomin", "isomax", "surface_count", "opacity", "caps", "slices", "colorscale", "x_label", "y_label", "z_label", "bg_color", "scene", "width", "height"])]
#[crate::sera_alias("volume", "volume3d", "volume_chart", "volumetric")]
#[crate::sera_builder]
pub fn build_volume_chart(input: &str) -> String {
    let (title_s, a, o) = parse_all(input);
    let grid = Grid { xs: a.x.clone().unwrap_or_default(), ys: a.y.clone().unwrap_or_default(), zs: a.z.clone().unwrap_or_default(), field: a.field.clone().unwrap_or_default() }.thinned(CELL_CAP);
    if !grid.valid() {
        return String::new();
    }
    let (lo, hi) = grid.range();
    let span = hi - lo;
    let spec = VolumeSpec {
        isomin: o.isomin.unwrap_or(lo + span * 0.1),
        isomax: o.isomax.unwrap_or(hi - span * 0.1),
        surfaces: o.surface_count.unwrap_or(DEFAULT_SURFACES).clamp(1, 24),
        caps: o.caps.unwrap_or(false),
        slices: o.slices.iter().flatten().filter_map(|s| axis_of(s)).collect(),
    };
    let (shells, planes) = volume_mesh(&grid, &spec);
    let opacity = o.opacity.unwrap_or(DEFAULT_OPACITY);
    let alphas: Vec<f64> = std::iter::repeat_n(opacity, shells.x.len()).chain(std::iter::repeat_n(SLICE_OPACITY, planes.x.len())).collect();
    let mesh = merged(shells, planes);
    if mesh.tri.is_empty() {
        return String::new();
    }
    let colorscale = o.colorscale.clone().unwrap_or_default();
    let bg_str = o.bg_str();
    apply_bg3d(
        render_painted_mesh3d_html(
            title_s.as_str(),
            &mesh.x,
            &mesh.y,
            &mesh.z,
            &mesh.tri,
            &MeshPaint { values: &mesh.values, alphas: &alphas, opacity, colorscale: &colorscale },
            (&o.xl(), &o.yl(), &o.zl()),
            o.w(900),
            o.h(560),
            bg_str.as_deref(),
            &o.scene3d(),
        ),
        &o,
    )
}

inventory::submit! {
    crate::plot::controller::plot_3d_controller::Plot3DTypeEntry {
        group: "statistical",
        id: 125,
        name: "volume",
        renderer: crate::plot::controller::plot_3d_controller::noop_3d_renderer,
        positioner: crate::plot::controller::plot_3d_controller::noop_3d_positioner,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sphere(n: usize) -> Grid {
        let axis: Vec<f64> = (0..n).map(|i| -2.0 + 4.0 * i as f64 / (n - 1) as f64).collect();
        let mut field = Vec::with_capacity(n * n * n);
        for &z in &axis {
            for &y in &axis {
                field.extend(axis.iter().map(|&x| x * x + y * y + z * z));
            }
        }
        Grid { xs: axis.clone(), ys: axis.clone(), zs: axis, field }
    }

    fn spec(surfaces: usize) -> VolumeSpec {
        VolumeSpec { isomin: 1.0, isomax: 3.0, surfaces, caps: false, slices: Vec::new() }
    }

    #[test]
    fn levels_span_isomin_to_isomax_inclusive() {
        assert_eq!(levels(1.0, 3.0, 3), vec![1.0, 2.0, 3.0]);
        assert_eq!(levels(1.0, 3.0, 1), vec![2.0]);
    }

    #[test]
    fn each_surface_carries_its_own_level_as_vertex_value() {
        let (shells, _) = volume_mesh(&sphere(9), &spec(3));
        let mut seen: Vec<f64> = shells.values.clone();
        seen.sort_by(f64::total_cmp);
        seen.dedup();
        assert_eq!(seen, vec![1.0, 2.0, 3.0]);
        assert_eq!(shells.values.len(), shells.x.len());
    }

    #[test]
    fn more_surfaces_mean_more_triangles() {
        let one = volume_mesh(&sphere(9), &spec(1)).0.tri.len();
        let four = volume_mesh(&sphere(9), &spec(4)).0.tri.len();
        assert!(four > one * 2);
    }

    #[test]
    fn caps_close_the_shell_on_the_boundary() {
        let open = volume_mesh(&sphere(9), &VolumeSpec { isomin: 5.0, isomax: 5.0, surfaces: 1, caps: false, slices: Vec::new() }).0.tri.len();
        let capped = volume_mesh(&sphere(9), &VolumeSpec { isomin: 5.0, isomax: 5.0, surfaces: 1, caps: true, slices: Vec::new() }).0.tri.len();
        assert!(capped > open);
    }

    #[test]
    fn a_slice_is_one_full_plane_coloured_by_the_field() {
        let g = sphere(5);
        let (_, planes) = volume_mesh(&g, &VolumeSpec { slices: vec![2], ..spec(1) });
        assert_eq!(planes.tri.len(), 4 * 4 * 2 * 3);
        assert!(planes.z.iter().all(|z| z.abs() < 1e-9));
    }

    #[test]
    fn thinning_keeps_both_ends_of_every_axis() {
        let g = sphere(50).thinned(1000);
        assert!(g.xs.len() < 50 && g.valid());
        assert_eq!((g.xs[0], *g.xs.last().unwrap()), (-2.0, 2.0));
        assert_eq!(g.field.len(), g.xs.len() * g.ys.len() * g.zs.len());
    }

    fn dense_json(n: usize, extra: &str) -> String {
        let g = sphere(n);
        let list = |v: &[f64]| v.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>().join(",");
        format!(r#"{{"title":"Volume","x":[{}],"y":[{}],"z":[{}],"field":[{}]{extra}}}"#, list(&g.xs), list(&g.ys), list(&g.zs), list(&g.field))
    }

    #[test]
    fn a_dense_grid_crosses_the_webgl_triangle_threshold() {
        let html = build_volume_chart(&dense_json(24, r#","surface_count":3"#));
        let ti = &html[html.find("var TI=[").unwrap() + 8..];
        assert!(ti[..ti.find(']').unwrap()].split(',').count() / 3 > 4000);
        assert!(html.contains("rMeshGL"));
    }

    #[test]
    #[ignore]
    fn write_preview_assets() {
        for entry in crate::plot::chart_demo_registry::iter_entries() {
            if entry.file.replace('\\', "/").ends_with("_3d/volume.rs") {
                std::fs::write("docs/previews/volume.html", crate::plot::chart_demo_registry::render_demo_html(entry).expect("demo html")).unwrap();
            }
        }
        std::fs::write("docs/previews/volume-dense.html", build_volume_chart(&dense_json(24, r#","surface_count":3,"caps":true"#))).unwrap();
        std::fs::write("docs/previews/volume-slices.html", build_volume_chart(&dense_json(16, r#","surface_count":2,"slices":["z","x"]"#))).unwrap();
    }

    #[test]
    fn the_builder_paints_vertices_and_turns_translucent() {
        let html = build_volume_chart(r#"{"title":"v","x":[-2,-1,0,1,2],"y":[-2,-1,0,1,2],"z":[-2,-1,0,1,2],"field":[12,9,8,9,12,9,6,5,6,9,8,5,4,5,8,9,6,5,6,9,12,9,8,9,12,9,6,5,6,9,6,3,2,3,6,5,2,1,2,5,6,3,2,3,6,9,6,5,6,9,8,5,4,5,8,5,2,1,2,5,4,1,0,1,4,5,2,1,2,5,8,5,4,5,8,9,6,5,6,9,6,3,2,3,6,5,2,1,2,5,6,3,2,3,6,9,6,5,6,9,12,9,8,9,12,9,6,5,6,9,8,5,4,5,8,9,6,5,6,9,12,9,8,9,12],"surface_count":3,"slices":["z"]}"#);
        assert!(html.contains("var MV=[") && html.contains("var MOP=") && html.contains("var MCS=["));
    }
}
