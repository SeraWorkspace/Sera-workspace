use std::io::Write;

use super::Asset;

static LENS_JS: Asset = Asset::js(include_str!("assets/lens.js"));

const FINEST: i32 = 32;
const FRAME: &str = "[pL,pT,pW,pH],";

const CELLS: &str = concat!(
    "for(var gi=0,at=0;gi<GD.length;gi++){var a=GDD[gi];",
    "XY.set(a,2*at);KG.fill(gi,at,at+a.length/2);at+=a.length/2;}",
);

const SEEN_CELLS: &str = concat!(
    "for(var gi=0,at=0;gi<GD.length;gi++){var a=GDD[gi];KG.fill(gi,at,at+a.length/2);",
    "for(var i=0;i<a.length;i+=2,at++){",
    "XY[2*at]=view.x(a[i])-pL;XY[2*at+1]=view.y(a[i+1])-pT;}}",
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lens(Option<i32>);

impl Lens {
    pub fn over(width: i32, height: i32) -> Self {
        let largest = width.max(height).max(1);
        let unit = (i32::from(i16::MAX) / largest).clamp(1, FINEST);

        Self(Some(unit))
    }

    pub fn grouped(groups: bool, width: i32, height: i32) -> Self {
        match groups {
            true => Self::over(width, height),
            false => Self(None),
        }
    }

    pub fn declared(script: &str) -> Self {
        let unit = script.split_once(FRAME).and_then(|(_, rest)| {
            let end = rest.find(|letter: char| !letter.is_ascii_digit())?;

            rest[..end].parse().ok()
        });

        Self(unit)
    }

    pub fn unpack(self, value: i32) -> i32 {
        value.div_euclid(self.unit())
    }

    pub fn pack(self, pixel: f64) -> i16 {
        (pixel * f64::from(self.unit())) as i16
    }

    pub fn declare(self, buf: &mut Vec<u8>) {
        let Self(Some(unit)) = self else {
            return;
        };

        let _ = write!(
            buf,
            "{script}\nvar view=lens(GDD,hidden,{FRAME}{unit});",
            script = LENS_JS.text(),
        );
    }

    pub fn point(self, index: &str) -> String {
        self.at(&format!("a[{index}]"), &format!("a[{index}+1]"))
    }

    pub fn cells(self) -> &'static str {
        match self.0 {
            Some(_) => SEEN_CELLS,
            None => CELLS,
        }
    }

    pub fn pixel(self, x: i32, y: i32) -> String {
        let unit = self.unit();

        self.at(&(x * unit).to_string(), &(y * unit).to_string())
    }

    pub fn across(self, part: &str) -> String {
        self.seen("across", part)
    }

    pub fn up(self, part: &str) -> String {
        self.seen("up", part)
    }

    fn unit(self) -> i32 {
        self.0.unwrap_or(1)
    }

    fn at(self, x: &str, y: &str) -> String {
        match self.0 {
            Some(_) => format!("view.x({x}),view.y({y})"),
            None => format!("pL+{x},pT+{y}"),
        }
    }

    fn seen(self, method: &str, part: &str) -> String {
        match self.0 {
            Some(_) => format!("view.{method}({part})"),
            None => part.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chart_without_groups_keeps_its_plain_pixels() {
        let lens = Lens::grouped(false, 800, 400);
        let mut buf = Vec::new();
        lens.declare(&mut buf);

        assert!(buf.is_empty());
        assert_eq!(lens.point("i"), "pL+a[i],pT+a[i+1]");
        assert_eq!(lens.across("f"), "f");
        assert_eq!(lens.pack(12.9), 12);
    }

    #[test]
    fn grouped_points_are_finer_than_a_pixel_and_always_fit() {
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
        lens.declare(&mut buf);
        let script = String::from_utf8(buf).expect("the view is text");

        assert_eq!(Lens::declared(&script), lens);
        assert_eq!(Lens::declared("var GN=[];"), Lens(None));
        assert_eq!(lens.unpack(i32::from(lens.pack(41.7))), 41);
        assert_eq!(Lens(None).unpack(41), 41);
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

        for builder in ["build_scatter_chart", "build_kmeans_chart", "build_dbscan_chart"] {
            let entry = crate::bindings::fn_registry::find(builder).expect(builder);
            let html = crate::bindings::fn_registry::invoke(entry, &payload);

            assert!(html.contains("var view=lens(GDD,"), "{builder}");
            assert!(html.contains("view.fit();"), "{builder}");
        }
    }
}
