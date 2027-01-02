use std::io::Write;

use super::runtime::{Note, DRAWN};
use crate::plot::statistical::common::Frame;

#[derive(Clone, Copy)]
pub enum Scale {
    Across,
    Up,
    Both,
}

impl Scale {
    fn name(self) -> &'static str {
        match self {
            Scale::Across => "x",
            Scale::Up => "y",
            Scale::Both => "xy",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Slots {
    Across,
    Down,
    Around,
}

impl Slots {
    fn name(self) -> &'static str {
        match self {
            Slots::Across => "x",
            Slots::Down => "y",
            Slots::Around => "turn",
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Drawn {
    scale: Option<Scale>,
    slots: Option<Slots>,
    frame: Option<[i32; 4]>,
    hub: Option<(f64, f64)>,
    base: Option<f64>,
    pile: Option<Scale>,
    rigid: bool,
    full: bool,
    waiting: bool,
}

impl Drawn {
    pub fn scaled(scale: Scale) -> Self {
        Self { scale: Some(scale), ..Self::default() }
    }

    pub fn stacked(along: Scale) -> Self {
        Self { pile: Some(along), ..Self::default() }
    }

    pub fn slotted(slots: Slots) -> Self {
        Self { slots: Some(slots), ..Self::default() }
    }

    pub fn spread(x: f64, y: f64) -> Self {
        Self { hub: Some((x, y)), ..Self::default() }
    }

    pub fn slots(self, slots: Slots) -> Self {
        Self { slots: Some(slots), ..self }
    }

    pub fn framed(self, frame: [i32; 4]) -> Self {
        Self { frame: Some(frame), ..self }
    }

    pub fn within(self, frame: &Frame) -> Self {
        self.framed([frame.pl, frame.pt, frame.pw, frame.ph])
    }

    pub fn live(self, live: bool) -> Self {
        Self { waiting: !live, ..self }
    }

    pub fn rigid(self) -> Self {
        Self { rigid: true, ..self }
    }

    pub fn based(self, pixel: impl Into<f64>) -> Self {
        Self { base: Some(pixel.into()), ..self }
    }

    pub fn piled(self, along: Scale) -> Self {
        Self { pile: Some(along), ..self }
    }

    pub fn full(self) -> Self {
        Self { full: true, ..self }
    }

    pub fn declare(&self, buf: &mut Vec<u8>) {
        let mut note = Note::open(buf, DRAWN, !self.waiting);

        if let Some(scale) = self.scale {
            note.set("scale", scale.name());
        }

        if let Some(slots) = self.slots {
            note.set("slots", slots.name());
        }

        if let Some([left, top, width, height]) = self.frame {
            note.set("frame", format_args!("{left},{top},{width},{height}"));
        }

        if let Some((x, y)) = self.hub {
            note.set("hub", format_args!("{x},{y}"));
        }

        if self.rigid {
            note.set("rigid", 1);
        }

        if let Some(base) = self.base {
            note.set("base", base);
        }

        if let Some(along) = self.pile {
            note.set("pile", along.name());
        }

        if self.full {
            note.set("full", 1);
        }
    }
}

#[derive(Clone, Copy)]
pub struct Slot(pub usize, pub f64, pub f64);

impl Slot {
    pub fn nth(index: usize, start: i32, size: f64) -> Self {
        Self(0, start as f64 + index as f64 * size, size)
    }

    pub fn tag(self, buf: &mut Vec<u8>) {
        let Self(region, from, size) = self;
        let _ = write!(buf, " data-slot=\"{region} {from:.6} {size:.6}\"");
    }

    pub fn open(self, buf: &mut Vec<u8>, series: usize) {
        let _ = write!(buf, "<g data-series=\"{series}\"");
        self.tag(buf);
        buf.push(b'>');
    }
}

#[derive(Clone, Copy)]
pub struct Wedge {
    pub x: f64,
    pub y: f64,
    pub pull: f64,
    pub inner: f64,
    pub outer: f64,
}

impl Wedge {
    pub fn tag(self, buf: &mut Vec<u8>) {
        let Self { x, y, pull, inner, outer } = self;
        let _ = write!(buf, " data-wedge=\"{x:.3} {y:.3} {pull:.3} {inner:.3} {outer:.3}\"");
    }
}

pub fn item(buf: &mut Vec<u8>, name: impl std::fmt::Display) {
    let _ = write!(buf, " data-item=\"{name}\"");
}

pub fn shared(buf: &mut Vec<u8>, count: usize) {
    let names: Vec<String> = (0..count).map(|index| index.to_string()).collect();

    item(buf, names.join("|"));
}

pub fn still(buf: &mut Vec<u8>) {
    buf.extend_from_slice(b" data-still=\"1\"");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(write: impl Fn(&mut Vec<u8>)) -> String {
        let mut buf = Vec::new();
        write(&mut buf);

        String::from_utf8(buf).expect("markup is text")
    }

    #[test]
    fn a_note_lists_only_what_was_asked() {
        let note = written(|buf| Drawn::slotted(Slots::Down).declare(buf));

        assert_eq!(
            note,
            "<metadata data-live=\"1\" data-flow=\"drawn\" data-slots=\"y\"/>"
        );
    }

    #[test]
    fn a_slot_opens_the_group_of_its_series() {
        let group = written(|buf| Slot::nth(2, 10, 50.0).open(buf, 2));

        assert_eq!(
            group,
            "<g data-series=\"2\" data-slot=\"0 110.000000 50.000000\">"
        );
    }
}
