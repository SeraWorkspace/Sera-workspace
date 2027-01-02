use std::collections::HashSet;

use super::axis::{Axis, Ticks};
use super::margins::{Margins, STRIP, X_LABEL};
use super::{Column, Curve, Guide, Look, Mark, Point, Shape, Sheet};
use crate::html::hover::{slots_to_json, HoverSlot};
use crate::plot::statistical::common::{
    escape_xml, hex6, palette_color, push, push_b, push_f2, push_i, svg_axis_lines, svg_hgrid_vis,
    svg_legend_item, svg_vgrid_vis, svg_x_label, svg_y_label, Frame, PALETTE_ACCESSIBLE,
};
use crate::plot::statistical::seats::{Bounds, Seats};
use crate::plot::statistical::trace::{push_points, visible};

const DUST_GRID: f64 = 2.0;
const CROWD: usize = 120;
const EDGE: f64 = 1.4;
const THIN_EDGE: f64 = 0.3;
const LEGEND_TEXT: usize = 34;
const LEGEND_ROW: i32 = 22;
const GUIDE_LETTER: f64 = 5.4;
const NOTE_LETTER: f64 = 6.2;
const TICK_LETTER: f64 = 5.2;
const TICK_REACH: f64 = 5.0;
const DIAMOND_REACH: f64 = 6.5;
const LEAST_DIAMOND: f64 = 3.0;
const TICK_GAP: f64 = 2.0;

pub struct Board<'a> {
    pub(super) look: Look<'a>,
    pub(super) frame: Frame,
    palette: &'a [u32],
    edge: f64,
    slots: Vec<HoverSlot>,
    seats: Seats,
    notes: Vec<Note>,
}

struct Ink {
    series: usize,
    color: [u8; 6],
    edge: f64,
}

struct Outline {
    tag: &'static str,
    place: String,
    edge: String,
}

struct Note {
    series: usize,
    text: String,
    at: Point,
}

impl<'a> Board<'a> {
    pub fn new(look: Look<'a>, sheet: &Sheet) -> Self {
        let palette = match look.palette {
            [] => PALETTE_ACCESSIBLE,
            given => given,
        };

        let frame = Margins::new(&look, sheet).frame(&look);

        let seats = Seats::new(Bounds {
            left: f64::from(frame.pl),
            top: f64::from(frame.pt - 18),
            right: f64::from(frame.pl + frame.pw + 2),
            bottom: f64::from(frame.pt + frame.ph),
        });

        Self {
            look,
            frame,
            palette,
            edge: edge(sheet),
            slots: Vec::new(),
            seats,
            notes: Vec::new(),
        }
    }

    pub fn draw(mut self, sheet: &Sheet) -> String {
        self.frame.open(self.look.title, true);
        self.describe(sheet);
        self.axes(sheet);

        for guide in &sheet.guides {
            self.guide(sheet, guide);
        }

        if !sheet.columns.is_empty() {
            self.strip_title();
        }

        for column in &sheet.columns {
            self.column(sheet, column);
        }

        for (series, curve) in sheet.curves.iter().enumerate() {
            self.curve(sheet, series, curve);
        }

        for note in std::mem::take(&mut self.notes) {
            self.note(&note);
        }

        for guide in &sheet.guides {
            let path: Vec<Point> = guide.points.iter().map(|&at| self.place(sheet, at)).collect();

            self.seats.cross(&path);
        }

        for guide in &sheet.guides {
            self.guide_label(sheet, guide);
        }

        self.legend(sheet);
        self.furnish(sheet);

        let hover = match self.look.hover {
            [] => &self.slots,
            given => given,
        };

        self.frame.html(&slots_to_json(hover).replace('<', "\\u003c"))
    }

    fn describe(&mut self, sheet: &Sheet) {
        let names: Vec<&str> = sheet
            .curves
            .iter()
            .map(|curve| curve.name.as_str())
            .collect();

        let text = format!(
            "{} against {}. {}.",
            sheet.y.label_or(self.look.y_label),
            sheet.x.label_or(self.look.x_label),
            sheet.summary.clone().unwrap_or_else(|| names.join(". ")),
        );

        push_b(&mut self.frame.buf, b"<desc>");
        escape_xml(&mut self.frame.buf, &text);
        push_b(&mut self.frame.buf, b"</desc>");
    }

    fn axes(&mut self, sheet: &Sheet) {
        let (x, y) = (&sheet.x, &sheet.y);

        self.levels(y);
        self.steps(x);

        let Frame { pl, pt, pw, ph, h, .. } = self.frame;
        let (across, up) = (x.label_or(self.look.x_label), y.label_or(self.look.y_label));

        let baseline = match sheet.columns.is_empty() {
            true => pt + ph + X_LABEL,
            false => h - 4,
        };

        svg_axis_lines(&mut self.frame.buf, pl, pt, pw, ph);
        svg_x_label(&mut self.frame.buf, across, pl + pw / 2, baseline);

        match &y.ticks {
            Ticks::Rows(_) => self.rows_title(up),
            _ => svg_y_label(&mut self.frame.buf, up, 14, pt, ph),
        }
    }

    fn levels(&mut self, axis: &Axis) {
        if let Ticks::Rows(rows) = &axis.ticks {
            return self.rows(axis, rows);
        }

        let grid = self.look.gridlines;
        let frame = &mut self.frame;

        let (ticks, lined) = match &axis.ticks {
            Ticks::Even(count) => return frame.y_grid(*count, axis.low, axis.high, grid),
            Ticks::At(ticks) => (ticks, true),
            Ticks::Names(names) => (names, false),
            Ticks::Rows(_) => return,
        };

        for (value, text) in ticks {
            let y = frame.pt + ((1.0 - axis.at(*value)) * f64::from(frame.ph)).round() as i32;

            if lined {
                svg_hgrid_vis(&mut frame.buf, frame.pl, frame.pl + frame.pw, y, grid);
            }

            tick(&mut frame.buf, (frame.pl - 4, y + 4), text, ("end", "sp-yt"));
        }
    }

    fn steps(&mut self, axis: &Axis) {
        let grid = self.look.gridlines;
        let frame = &mut self.frame;

        let (ticks, lined) = match &axis.ticks {
            Ticks::Even(count) => return frame.x_grid(*count, axis.low, axis.high, grid),
            Ticks::At(ticks) => (ticks, true),
            Ticks::Names(names) => (names, false),
            Ticks::Rows(_) => return,
        };

        let bottom = frame.pt + frame.ph;
        let mut free = f64::NEG_INFINITY;

        for (value, text) in ticks {
            let x = frame.pl + (axis.at(*value) * f64::from(frame.pw)).round() as i32;
            let reach = text.chars().count() as f64 * TICK_LETTER / 2.0;

            if lined {
                svg_vgrid_vis(&mut frame.buf, x, frame.pt, bottom, grid);
            }

            if f64::from(x) - reach < free {
                continue;
            }

            free = f64::from(x) + reach + TICK_GAP;
            tick(&mut frame.buf, (x, bottom + 14), text, ("middle", "sp-xt"));
        }
    }

    pub(super) fn place(&self, sheet: &Sheet, (x, y): Point) -> Point {
        let frame = &self.frame;

        (
            f64::from(frame.pl) + sheet.x.at(x) * f64::from(frame.pw),
            f64::from(frame.pt) + (1.0 - sheet.y.at(y)) * f64::from(frame.ph),
        )
    }

    pub(super) fn tint(&self, sheet: &Sheet, series: usize) -> u32 {
        sheet
            .curves
            .get(series)
            .and_then(|curve| curve.color)
            .unwrap_or_else(|| palette_color(self.palette, series))
    }

    fn color(&self, sheet: &Sheet, series: usize) -> [u8; 6] {
        hex6(self.tint(sheet, series))
    }

    fn guide(&mut self, sheet: &Sheet, guide: &Guide) {
        let path = visible(guide.points.iter().map(|&point| self.place(sheet, point)));
        let buf = &mut self.frame.buf;

        push_b(buf, b"<path d=\"");
        push_points(buf, &path);
        push_b(buf, b"\" fill=\"none\" stroke=\"#94a3b8\" stroke-width=\"1\" ");
        push_b(buf, b"stroke-dasharray=\"5,4\" pointer-events=\"none\"/>");
    }

    fn guide_label(&mut self, sheet: &Sheet, guide: &Guide) {
        let width = guide.label.chars().count() as f64 * GUIDE_LETTER;

        if guide.label.is_empty() {
            return;
        }

        let wanted = guide
            .walk()
            .map(|point| self.place(sheet, point))
            .flat_map(|(x, y)| [(x - 6.0 - width, y - 6.0), (x - 6.0 - width, y + 14.0)])
            .collect::<Vec<Point>>();

        let Some((x, y)) = self.seats.claim(width, wanted) else {
            return;
        };

        self.caption(&guide.label, x, y, "start");
    }

    fn strip_title(&mut self) {
        let x = f64::from(self.frame.pl - 6);
        let y = f64::from(self.frame.pt + self.frame.ph + STRIP);

        self.caption("Cases", x, y, "end");
    }

    fn caption(&mut self, text: &str, x: f64, y: f64, anchor: &str) {
        let buf = &mut self.frame.buf;

        push_b(buf, b"<text x=\"");
        push_f2(buf, x);
        push_b(buf, b"\" y=\"");
        push_f2(buf, y);
        push(buf, &format!("\" text-anchor=\"{anchor}\" font-family=\"Arial,sans-serif\" "));
        push_b(buf, b"font-size=\"10\" fill=\"#64748b\" data-ink=\"2\" pointer-events=\"none\">");
        escape_xml(buf, text);
        push_b(buf, b"</text>");
    }

    fn column(&mut self, sheet: &Sheet, column: &Column) {
        let color = self.color(sheet, column.series);
        let count = sheet.curves.len().max(1) as f64;
        let (left, _) = self.place(sheet, (column.low, 0.0));
        let (right, _) = self.place(sheet, (column.high, 0.0));
        let width = (right - left - 2.0).max(1.0) / count;
        let height = column.share * f64::from(STRIP - 22);
        let floor = f64::from(self.frame.pt + self.frame.ph + STRIP + 18);
        let buf = &mut self.frame.buf;

        push_b(buf, b"<rect data-series=\"");
        push_i(buf, column.series as i32);
        push_b(buf, b"\" x=\"");
        push_f2(buf, left + 1.0 + width * column.series as f64);
        push_b(buf, b"\" y=\"");
        push_f2(buf, floor - height);
        push_b(buf, b"\" width=\"");
        push_f2(buf, width);
        push_b(buf, b"\" height=\"");
        push_f2(buf, height);
        push_b(buf, b"\" fill=\"#");
        buf.extend_from_slice(&color);
        push_b(buf, b"\" fill-opacity=\"0.45\"/>");
    }

    fn curve(&mut self, sheet: &Sheet, series: usize, curve: &Curve) {
        let color = self.color(sheet, series);
        let path = visible(curve.points.iter().map(|&point| self.place(sheet, point)));

        push_b(&mut self.frame.buf, b"<g data-series=\"");
        push_i(&mut self.frame.buf, series as i32);
        push_b(&mut self.frame.buf, b"\" data-lbl=\"");
        escape_xml(&mut self.frame.buf, &curve.name);
        push_b(&mut self.frame.buf, b"\">");

        if curve.filled {
            self.area(&path, color);
        }

        self.band(sheet, curve, color);
        self.dust(sheet, curve, color);

        self.whiskers(sheet, curve, color);
        self.spans(sheet, curve, color);
        self.ticks(sheet, curve, color);

        self.line(&path, color);
        self.seats.cross(&path);

        for mark in &curve.marks {
            let ink = Ink {
                series,
                color,
                edge: self.edge,
            };

            self.mark(sheet, mark, ink);
        }

        push_b(&mut self.frame.buf, b"</g>");
    }

    fn line(&mut self, path: &[Point], color: [u8; 6]) {
        if path.is_empty() {
            return;
        }

        let buf = &mut self.frame.buf;

        push_b(buf, b"<path d=\"");
        push_points(buf, path);
        push_b(buf, b"\" fill=\"none\" stroke=\"#");
        buf.extend_from_slice(&color);
        push_b(buf, b"\" stroke-width=\"2.2\" stroke-linejoin=\"round\"/>");
    }

    fn band(&mut self, sheet: &Sheet, curve: &Curve, color: [u8; 6]) {
        if curve.band.len() < 2 {
            return;
        }

        let upper = visible(curve.band.iter().map(|&(x, _, high)| self.place(sheet, (x, high))));
        let lower = visible(curve.band.iter().map(|&(x, low, _)| self.place(sheet, (x, low))));
        let buf = &mut self.frame.buf;

        push_b(buf, b"<path d=\"");

        for (at, (x, y)) in upper.into_iter().chain(lower.into_iter().rev()).enumerate() {
            push_b(buf, if at == 0 { b"M" } else { b"L" });
            push_f2(buf, x);
            push_b(buf, b",");
            push_f2(buf, y);
        }

        push_b(buf, b"Z\" fill=\"#");
        buf.extend_from_slice(&color);
        push_b(buf, b"\" fill-opacity=\"0.15\" pointer-events=\"none\"/>");
    }

    fn dust(&mut self, sheet: &Sheet, curve: &Curve, color: [u8; 6]) {
        if curve.dust.is_empty() {
            return;
        }

        let mut seen = HashSet::new();

        let grains: Vec<Point> = curve
            .dust
            .iter()
            .map(|&point| self.place(sheet, point))
            .filter(|(x, y)| seen.insert(((x / DUST_GRID) as i32, (y / DUST_GRID) as i32)))
            .collect();

        self.seats.occupy(&grains);

        let buf = &mut self.frame.buf;

        push_b(buf, b"<path d=\"");

        for (x, y) in grains {
            push_b(buf, b"M");
            push_f2(buf, x);
            push_b(buf, b",");
            push_f2(buf, y);
            push_b(buf, b"h0");
        }

        push_b(buf, b"\" fill=\"none\" stroke=\"#");
        buf.extend_from_slice(&color);
        push_b(buf, b"\" stroke-width=\"5\" stroke-linecap=\"round\" ");
        push_b(buf, b"stroke-opacity=\"0.7\" pointer-events=\"none\"/>");
    }

    fn area(&mut self, path: &[Point], color: [u8; 6]) {
        let [(first, _), .., (last, _)] = path[..] else {
            return;
        };

        let floor = f64::from(self.frame.pt + self.frame.ph);
        let opacity = self.look.fill_opacity;
        let buf = &mut self.frame.buf;

        push_b(buf, b"<path d=\"");
        push_points(buf, path);
        push(buf, &format!("L{last:.2},{floor:.2}L{first:.2},{floor:.2}Z\" fill=\"#"));
        buf.extend_from_slice(&color);
        push(buf, &format!("\" fill-opacity=\"{opacity:.2}\" pointer-events=\"none\"/>"));
    }

    fn whiskers(&mut self, sheet: &Sheet, curve: &Curve, color: [u8; 6]) {
        for &(x, low, high) in &curve.whiskers {
            let (x, bottom) = self.place(sheet, (x, low));
            let (_, top) = self.place(sheet, (0.0, high));
            let (left, right) = (x - 4.0, x + 4.0);
            let buf = &mut self.frame.buf;

            push_b(buf, b"<path d=\"");
            push_points(buf, &[(left, top), (right, top)]);
            push_points(buf, &[(x, top), (x, bottom)]);
            push_points(buf, &[(left, bottom), (right, bottom)]);
            push_b(buf, b"\" fill=\"none\" stroke=\"#");
            buf.extend_from_slice(&color);
            push_b(buf, b"\" stroke-width=\"1.2\" stroke-opacity=\"0.55\"/>");
        }
    }

    fn spans(&mut self, sheet: &Sheet, curve: &Curve, color: [u8; 6]) {
        for &(y, low, high) in &curve.spans {
            let (left, y) = self.place(sheet, (low, y));
            let (right, _) = self.place(sheet, (high, 0.0));
            let buf = &mut self.frame.buf;

            push_b(buf, b"<path d=\"");
            push_points(buf, &[(left, y), (right, y)]);
            push_b(buf, b"\" fill=\"none\" stroke=\"#");
            buf.extend_from_slice(&color);
            push_b(buf, b"\" stroke-width=\"1.6\" pointer-events=\"none\"/>");
        }
    }

    fn ticks(&mut self, sheet: &Sheet, curve: &Curve, color: [u8; 6]) {
        if curve.ticks.is_empty() {
            return;
        }

        let mut seen = HashSet::new();

        let places: Vec<Point> = curve
            .ticks
            .iter()
            .map(|&point| self.place(sheet, point))
            .filter(|(x, y)| seen.insert((*x as i32, *y as i32)))
            .collect();

        let buf = &mut self.frame.buf;

        push_b(buf, b"<path d=\"");

        for (x, y) in places {
            push_points(buf, &[(x, y - TICK_REACH), (x, y + TICK_REACH)]);
        }

        push_b(buf, b"\" fill=\"none\" stroke=\"#");
        buf.extend_from_slice(&color);
        push_b(buf, b"\" stroke-width=\"1.2\" pointer-events=\"none\"/>");
    }

    fn mark(&mut self, sheet: &Sheet, mark: &Mark, ink: Ink) {
        if !self.look.show_points && mark.note.is_none() {
            return;
        }

        let (x, y) = self.place(sheet, mark.at);

        self.seats.occupy(&[(x, y)]);

        let outline = self.outline(sheet, mark, ink.edge);
        let buf = &mut self.frame.buf;

        push(buf, &format!("<{} data-idx=\"", outline.tag));
        push_i(buf, self.slots.len() as i32);
        push_b(buf, b"\" data-lbl=\"");
        escape_xml(buf, &spoken(&mark.slot));
        push(buf, &format!("\" {} fill=\"#", outline.place));
        buf.extend_from_slice(&ink.color);
        push(buf, &format!("\" {}/>", outline.edge));

        if let Some(note) = &mark.note {
            self.notes.push(Note {
                series: ink.series,
                text: note.clone(),
                at: (x, y),
            });
        }

        self.slots.push(mark.slot.clone());
    }

    fn outline(&self, sheet: &Sheet, mark: &Mark, edge: f64) -> Outline {
        let (x, y) = self.place(sheet, mark.at);
        let size = mark.size;

        let (tag, place) = match mark.shape {
            Shape::Dot => (
                "circle",
                format!("cx=\"{}\" cy=\"{}\" r=\"{}\"", hundredth(x), hundredth(y), hundredth(size)),
            ),
            Shape::Square => ("rect", boxed((x, y), (size, size))),
            Shape::Tick => ("rect", boxed((x, y), (1.0, TICK_REACH))),
            Shape::Diamond { low, high } => {
                let left = self.place(sheet, (low, 0.0)).0.min(x - LEAST_DIAMOND);
                let right = self.place(sheet, (high, 0.0)).0.max(x + LEAST_DIAMOND);
                let (top, bottom) = (y - DIAMOND_REACH, y + DIAMOND_REACH);

                let path = format!(
                    "d=\"M{left:.2},{y:.2}L{x:.2},{top:.2}L{right:.2},{y:.2}L{x:.2},{bottom:.2}Z\"",
                );

                ("path", path)
            }
        };

        let edge = match mark.shape {
            Shape::Tick => "stroke=\"#ffffff\" stroke-opacity=\"0\" stroke-width=\"8\"".to_string(),
            _ => format!("stroke=\"#ffffff\" stroke-width=\"{edge}\""),
        };

        Outline { tag, place, edge }
    }

    fn note(&mut self, note: &Note) {
        let (x, y) = note.at;
        let width = note.text.chars().count() as f64 * NOTE_LETTER;
        let (right, left) = (x + 11.0, x - 11.0 - width);

        let wanted = [
            (right, y + 16.0),
            (left, y + 16.0),
            (right, y - 10.0),
            (left, y - 10.0),
            (right, y + 32.0),
            (left, y + 32.0),
            (right, y - 26.0),
            (left, y - 26.0),
            (right, y + 4.0),
            (left, y + 4.0),
        ];

        let Some((x, y)) = self.seats.claim(width, wanted) else {
            return;
        };

        let buf = &mut self.frame.buf;

        push_b(buf, b"<g data-series=\"");
        push_i(buf, note.series as i32);
        push_b(buf, b"\"><text x=\"");
        push_f2(buf, x);
        push_b(buf, b"\" y=\"");
        push_f2(buf, y);
        push_b(buf, b"\" font-family=\"Arial,sans-serif\" font-size=\"11\" ");
        push_b(buf, b"font-weight=\"600\" fill=\"#374151\" data-ink=\"2\" ");
        push_b(buf, b"pointer-events=\"none\">");
        escape_xml(buf, &note.text);
        push_b(buf, b"</text></g>");
    }

    fn legend(&mut self, sheet: &Sheet) {
        if self.look.legend_position == "none" {
            return;
        }

        let x = self.frame.pl + self.frame.pw + 16 + self.sides_width(sheet);

        let named = sheet
            .curves
            .iter()
            .enumerate()
            .filter(|(_, curve)| !curve.name.is_empty());

        for (row, (series, curve)) in named.enumerate() {
            let tint = self.tint(sheet, series);

            svg_legend_item(
                &mut self.frame.buf,
                series as i32,
                &curve.name,
                tint,
                x,
                self.frame.pt + row as i32 * LEGEND_ROW,
                LEGEND_TEXT,
            );
        }
    }
}

fn tick(buf: &mut Vec<u8>, (x, y): (i32, i32), text: &str, (anchor, class): (&str, &str)) {
    push_b(buf, b"<text x=\"");
    push_i(buf, x);
    push_b(buf, b"\" y=\"");
    push_i(buf, y);
    push(buf, &format!("\" text-anchor=\"{anchor}\" font-family=\"Arial,sans-serif\" "));
    push(buf, &format!("font-size=\"9\" fill=\"#6b7280\" class=\"{class}\">"));
    escape_xml(buf, text);
    push_b(buf, b"</text>");
}

fn hundredth(value: f64) -> String {
    let mut text = Vec::new();

    push_f2(&mut text, value);
    String::from_utf8_lossy(&text).into_owned()
}

fn boxed((x, y): Point, (across, up): Point) -> String {
    format!(
        "x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\"",
        x - across,
        y - up,
        across * 2.0,
        up * 2.0,
    )
}

fn edge(sheet: &Sheet) -> f64 {
    let marks: usize = sheet.curves.iter().map(|curve| curve.marks.len()).sum();

    match marks > CROWD {
        true => THIN_EDGE,
        false => EDGE,
    }
}

fn spoken(slot: &HoverSlot) -> String {
    let facts: Vec<String> = slot
        .kv
        .iter()
        .map(|(key, value)| format!("{key} {value}"))
        .collect();

    format!("{}: {}", slot.title, facts.join(", "))
}
