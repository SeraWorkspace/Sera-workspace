use std::io::Write;

use super::Asset;

static LENS_JS: Asset = Asset::js(include_str!("assets/lens.js"));

const FINEST: i32 = 32;
const FRAME: &str = "[pL,pT,pW,pH],";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lens(i32);

impl Lens {
    pub fn over(width: i32, height: i32) -> Self {
        let largest = width.max(height).max(1);
        let unit = (i32::from(i16::MAX) / largest).clamp(1, FINEST);

        Self(unit)
    }

    pub fn declared(script: &str) -> Self {
        let unit = script.split_once(FRAME).and_then(|(_, rest)| {
            let end = rest.find(|letter: char| !letter.is_ascii_digit())?;

            rest[..end].parse().ok()
        });

        Self(unit.unwrap_or(1))
    }

    pub fn unpack(self, value: i32) -> i32 {
        value.div_euclid(self.unit())
    }

    pub fn pack(self, pixel: f64) -> i16 {
        (pixel * f64::from(self.unit())) as i16
    }

    pub fn declare(self, buf: &mut Vec<u8>, stale: &str) {
        let _ = write!(
            buf,
            concat!(
                "{script}\n",
                "var view=lens(GDD,hidden,{frame}{unit},cv,[minX,rX,minY,rY],",
                "function(){{{stale}off();draw();}});",
            ),
            script = LENS_JS.text(),
            frame = FRAME,
            unit = self.unit(),
            stale = stale,
        );
    }

    pub fn point(self, index: &str) -> String {
        Self::at(&format!("a[{index}]"), &format!("a[{index}+1]"))
    }

    pub fn pixel(self, x: i32, y: i32) -> String {
        let unit = self.unit();

        Self::at(&(x * unit).to_string(), &(y * unit).to_string())
    }

    pub fn across(self, part: &str) -> String {
        format!("view.across({part})")
    }

    pub fn up(self, part: &str) -> String {
        format!("view.up({part})")
    }

    pub fn unit(self) -> i32 {
        self.0
    }

    fn at(x: &str, y: &str) -> String {
        format!("view.x({x}),view.y({y})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chart_without_groups_has_the_same_view() {
        let points: Vec<f64> = (0..4000).map(|i| f64::from(i % 97)).collect();
        let payload = serde_json::json!({ "title": "t", "x": points, "y": points });
        let entry = crate::bindings::fn_registry::find("build_scatter_chart")
            .expect("build_scatter_chart is registered");
        let html = crate::bindings::fn_registry::invoke(entry, &payload.to_string());

        assert!(html.contains("var view=lens(GDD,"));
        assert!(html.contains("view.points(ctx,GC);"));
    }

    #[test]
    fn points_are_finer_than_a_pixel_and_always_fit() {
        for (width, height) in [(300, 200), (1000, 580), (9000, 400), (40_000, 400)] {
            let lens = Lens::over(width, height);
            let unit = lens.unit();
            let last = f64::from((width - 1).min(i32::from(i16::MAX)));

            assert_eq!(i32::from(lens.pack(last)), last as i32 * unit);
            assert_eq!(i32::from(lens.pack(12.4)) / unit, 12);
        }
    }

    #[test]
    fn the_unit_of_a_page_is_read_back() {
        let lens = Lens::over(1000, 580);
        let mut buf = Vec::new();
        lens.declare(&mut buf, "");
        let script = String::from_utf8(buf).expect("the view is text");

        assert_eq!(Lens::declared(&script), lens);
        assert_eq!(Lens::declared("var GN=[];"), Lens(1));
        assert_eq!(lens.unpack(i32::from(lens.pack(41.7))), 41);
        assert_eq!(Lens(1).unpack(41), 41);
    }

    #[test]
    fn every_canvas_legend_fits_the_scale_to_what_is_visible() {
        let points: Vec<f64> = (0..4000).map(|i| f64::from(i % 97)).collect();
        let groups: Vec<String> = (0..4000).map(|i| format!("g{}", i % 3)).collect();
        let payload = serde_json::json!({
            "title": "t",
            "x": points,
            "y": points,
            "categories": groups,
            "k": 3,
        })
        .to_string();

        for builder in [
            "build_scatter_chart",
            "build_kmeans_chart",
            "build_dbscan_chart",
        ] {
            let entry = crate::bindings::fn_registry::find(builder).expect(builder);
            let html = crate::bindings::fn_registry::invoke(entry, &payload);

            assert!(html.contains("var view=lens(GDD,"), "{builder}");
            assert!(html.contains("view.fit();"), "{builder}");
        }
    }
}
