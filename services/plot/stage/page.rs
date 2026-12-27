use super::mark::{list, quoted};
use super::{part, Mark};
use crate::html::js_3d::next_id;
use crate::plot::interaction::emphasis::EMPHASIS_JS;
use crate::plot::scene3d::{Orientation3D, Scene3DVariant};
use crate::plot::statistical::_3d::zone::Zone;
use crate::plot::statistical::common::{escape_xml_s, PALETTE};

pub trait Staged {
    fn stage(&self) -> Stage<'_>;

    fn page(&self) -> String {
        self.stage().page()
    }
}

pub struct Stage<'a> {
    title: &'a str,
    axes: (&'a str, &'a str, &'a str),
    series: &'a [String],
    size: (i32, i32),
    frame: &'a str,
    scene: Scene3DVariant,
    ramp: &'a str,
    zone: Option<Zone>,
    marks: Vec<Box<dyn Mark + 'a>>,
}

impl<'a> Stage<'a> {
    pub fn new(title: &'a str, axes: (&'a str, &'a str, &'a str), size: (i32, i32)) -> Self {
        Self {
            title,
            axes,
            series: &[],
            size,
            frame: "transparent",
            scene: Scene3DVariant::Default,
            ramp: "jet",
            zone: None,
            marks: Vec::new(),
        }
    }

    pub fn with_series(mut self, series: &'a [String]) -> Self {
        self.series = series;
        self
    }

    pub fn with_frame(mut self, frame: Option<&'a str>) -> Self {
        self.frame = frame
            .filter(|colour| !matches!(*colour, "" | "none"))
            .unwrap_or("transparent");
        self
    }

    pub fn with_scene(mut self, scene: Scene3DVariant) -> Self {
        self.scene = scene;
        self
    }

    pub fn with_ramp(mut self, ramp: &'a str) -> Self {
        if !ramp.is_empty() {
            self.ramp = ramp;
        }

        self
    }

    pub fn with_zone(mut self, zone: Option<Zone>) -> Self {
        self.zone = zone;
        self
    }

    pub fn with_mark(mut self, mark: impl Mark + 'a) -> Self {
        self.marks.push(Box::new(mark));
        self
    }

    pub fn page(&self) -> String {
        let id = format!("c3d{}", next_id());

        [
            "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>",
            part::style(),
            &format!(".c3w{{background:{}}}", self.frame),
            "</style></head><body>",
            &self.markup(&id),
            &EMPHASIS_JS.script(),
            "<script>(function(){",
            &self.script(&id),
            "})();</script></body></html>",
        ]
        .concat()
    }

    fn markup(&self, id: &str) -> String {
        let (width, height) = self.size;
        let size = format!("width:{width}px;max-width:100%;aspect-ratio:{width}/{height}");

        let name = match self.title {
            "" => "3D chart".to_string(),
            title => escape_xml_s(title),
        };

        [
            format!("<div id=\"{id}\" class=\"c3w\" style=\"{size}\">"),
            format!("<canvas id=\"{id}c\" role=\"img\" aria-label=\"{name}\"></canvas>"),
            format!("<div id=\"{id}t\" class=\"c3t\"></div>"),
            format!("<button id=\"{id}x\" class=\"c3x\" title=\"Export PNG\">\u{2913}</button>"),
            "</div>".to_string(),
        ]
        .concat()
    }

    fn script(&self, id: &str) -> String {
        let (yaw, pitch) = Orientation3D::Iso.angles();
        let palette: Vec<String> = PALETTE.iter().map(|ink| format!("#{ink:06x}")).collect();
        let needs: Vec<&'static str> = self.marks.iter().flat_map(|mark| mark.needs()).collect();

        [
            format!("var yaw={yaw},pitch={pitch},zoom=1;"),
            format!("var PAL={};", list(&palette)),
            format!("var CL={};\n", list(self.series)),
            part::script(&needs),
            format!("new Stage({});", self.spec(id)),
        ]
        .concat()
    }

    fn spec(&self, id: &str) -> String {
        let (width, height) = self.size;
        let (x, y, z) = self.axes;
        let marks: Vec<String> = self.marks.iter().map(|mark| mark.to_js()).collect();
        let fit = self.zone.as_ref().map_or("null".to_string(), Zone::to_spec);

        [
            format!("{{id:'{id}',width:{width},height:{height},view:[yaw,pitch]"),
            format!("frame:{},title:{}", quoted(self.frame), quoted(self.title)),
            format!("axes:{},series:CL,palette:PAL", list(&[x, y, z])),
            format!("scene:'{}',ramp:'{}',fit:{fit}", self.scene.name(), self.ramp),
            format!("marks:[{}]}}", marks.join(",")),
        ]
        .join(",")
    }
}
