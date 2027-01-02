use super::config::RocConfig;
use super::sheet::{Column, Curve, Guide, Mark, Point, Sheet};
use crate::html::hover::{slots_to_json, HoverSlot};
use crate::plot::statistical::common::{
    escape_xml, hex6, palette_color, push, push_b, push_f2, push_i, svg_legend_item, Frame,
    PALETTE_ACCESSIBLE,
};
use crate::plot::statistical::seats::{Bounds, Seats};
use crate::plot::statistical::trace::{push_points, visible};

const LEFT: i32 = 62;
const TOP: i32 = 46;
const BOTTOM: i32 = 48;
const STRIP: i32 = 64;
const TICKS: i32 = 5;
const LEGEND_TEXT: usize = 34;
const LEGEND_ROW: i32 = 22;
const GUIDE_LETTER: f64 = 5.4;
const NOTE_LETTER: f64 = 6.2;

pub struct Board<'a> {
    cfg: &'a RocConfig<'a>,
    frame: Frame,
    palette: &'a [u32],
    slots: Vec<HoverSlot>,
    seats: Seats,
    notes: Vec<Note>,
}

struct Note {
    series: usize,
    text: String,
    at: Point,
}

impl<'a> Board<'a> {
    pub fn new(cfg: &'a RocConfig<'a>, sheet: &Sheet) -> Self {
        let palette = match cfg.palette {
            [] => PALETTE_ACCESSIBLE,
            given => given,
        };

        let strip = match sheet.columns.is_empty() {
            true => 0,
            false => STRIP,
        };

        let frame = Frame::new_html(
            cfg.title,
            cfg.width,
            cfg.height,
            LEFT,
            TOP,
            BOTTOM + strip,
            legend_width(cfg, sheet),
            24_000,
        );

        let seats = Seats::new(Bounds {
            left: f64::from(frame.pl),
            top: f64::from(frame.pt - 18),
            right: f64::from(frame.pl + frame.pw + 2),
            bottom: f64::from(frame.pt + frame.ph),
        });

        Self {
            cfg,
            frame,
            palette,
            slots: Vec::new(),
            seats,
            notes: Vec::new(),
        }
    }

    pub fn draw(mut self, sheet: &Sheet) -> String {
        self.frame.open(self.cfg.title, true);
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

        let hover = match self.cfg.hover {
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
            sheet.y.label_or(self.cfg.y_label),
            sheet.x.label_or(self.cfg.x_label),
            names.join(". "),
        );

        push_b(&mut self.frame.buf, b"<desc>");
        escape_xml(&mut self.frame.buf, &text);
        push_b(&mut self.frame.buf, b"</desc>");
    }

    fn axes(&mut self, sheet: &Sheet) {
        let grid = self.cfg.gridlines;
        let (x, y) = (&sheet.x, &sheet.y);

        self.frame.y_grid(TICKS, y.low, y.high, grid);
        self.frame.x_grid(TICKS, x.low, x.high, grid);
        self.frame.axes(x.label_or(self.cfg.x_label), y.label_or(self.cfg.y_label));
    }

    fn place(&self, sheet: &Sheet, (x, y): Point) -> Point {
        let frame = &self.frame;

        (
            f64::from(frame.pl) + sheet.x.at(x) * f64::from(frame.pw),
            f64::from(frame.pt) + (1.0 - sheet.y.at(y)) * f64::from(frame.ph),
        )
    }

    fn color(&self, series: usize) -> [u8; 6] {
        hex6(palette_color(self.palette, series))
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
        let color = self.color(column.series);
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
        let color = self.color(series);
        let path = visible(curve.points.iter().map(|&point| self.place(sheet, point)));

        push_b(&mut self.frame.buf, b"<g data-series=\"");
        push_i(&mut self.frame.buf, series as i32);
        push_b(&mut self.frame.buf, b"\" data-lbl=\"");
        escape_xml(&mut self.frame.buf, &curve.name);
        push_b(&mut self.frame.buf, b"\">");

        if curve.filled {
            self.area(&path, color);
        }

        self.whiskers(sheet, curve, color);

        self.line(&path, color);
        self.seats.cross(&path);

        for mark in &curve.marks {
            self.mark(sheet, series, mark, color);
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

    fn area(&mut self, path: &[Point], color: [u8; 6]) {
        let [(first, _), .., (last, _)] = path[..] else {
            return;
        };

        let floor = f64::from(self.frame.pt + self.frame.ph);
        let opacity = self.cfg.fill_opacity;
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

    fn mark(&mut self, sheet: &Sheet, series: usize, mark: &Mark, color: [u8; 6]) {
        if !self.cfg.show_points && mark.note.is_none() {
            return;
        }

        let (x, y) = self.place(sheet, mark.at);
        let radius = if mark.note.is_some() { 6.0 } else { 3.0 };
        let buf = &mut self.frame.buf;

        push_b(buf, b"<circle data-idx=\"");
        push_i(buf, self.slots.len() as i32);
        push_b(buf, b"\" data-lbl=\"");
        escape_xml(buf, &spoken(&mark.slot));
        push_b(buf, b"\" cx=\"");
        push_f2(buf, x);
        push_b(buf, b"\" cy=\"");
        push_f2(buf, y);
        push_b(buf, b"\" r=\"");
        push_f2(buf, radius);
        push_b(buf, b"\" fill=\"#");
        buf.extend_from_slice(&color);
        push_b(buf, b"\" stroke=\"#ffffff\" stroke-width=\"1.4\"/>");

        if let Some(note) = &mark.note {
            self.notes.push(Note {
                series,
                text: note.clone(),
                at: (x, y),
            });
        }

        self.slots.push(mark.slot.clone());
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
        if self.cfg.legend_position == "none" {
            return;
        }

        let x = self.frame.pl + self.frame.pw + 16;

        for (series, curve) in sheet.curves.iter().enumerate() {
            svg_legend_item(
                &mut self.frame.buf,
                series as i32,
                &curve.name,
                palette_color(self.palette, series),
                x,
                self.frame.pt + series as i32 * LEGEND_ROW,
                LEGEND_TEXT,
            );
        }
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

fn legend_width(cfg: &RocConfig, sheet: &Sheet) -> i32 {
    if cfg.legend_position == "none" {
        return 0;
    }

    let longest = sheet
        .curves
        .iter()
        .map(|curve| curve.name.chars().count().min(LEGEND_TEXT))
        .max()
        .unwrap_or(0);

    44 + longest as i32 * 6
}
