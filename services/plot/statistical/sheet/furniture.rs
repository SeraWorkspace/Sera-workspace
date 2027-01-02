use super::axis::{Axis, Row};
use super::board::Board;
use super::margins::{
    row_name, side_width, table_name, FOOTNOTE, ROW_INDENT, ROW_LEFT, TABLE_ROW, TABLE_TOP, X_LABEL,
};
use super::{Directions, Sheet, Side, Table, Ticks};
use crate::plot::statistical::common::{escape_xml, push, push_b, push_i};

const TITLE_LIFT: i32 = 12;
const DIRECTION_TOP: i32 = 28;
const DIRECTION_GAP: f64 = 8.0;

struct Words<'a> {
    text: &'a str,
    x: f64,
    y: f64,
    anchor: &'static str,
    class: &'static str,
    size: i32,
    strong: bool,
}

impl<'a> Words<'a> {
    fn new(text: &'a str, x: f64, y: f64) -> Self {
        Self {
            text,
            x,
            y,
            anchor: "start",
            class: "sp-note",
            size: 10,
            strong: false,
        }
    }

    fn anchored(mut self, anchor: &'static str) -> Self {
        self.anchor = anchor;
        self
    }

    fn classed(mut self, class: &'static str) -> Self {
        self.class = class;
        self
    }

    fn sized(mut self, size: i32) -> Self {
        self.size = size;
        self
    }

    fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    fn write(&self, buf: &mut Vec<u8>) {
        let weight = if self.strong { 700 } else { 400 };

        push(buf, &format!("<text x=\"{:.2}\" y=\"{:.2}\" ", self.x, self.y));
        push(buf, &format!("text-anchor=\"{}\" ", self.anchor));
        push(buf, &format!("font-family=\"Arial,sans-serif\" font-size=\"{}\" ", self.size));
        push(buf, &format!("font-weight=\"{weight}\" fill=\"#374151\" data-ink=\"2\" "));
        push(buf, &format!("pointer-events=\"none\" class=\"{}\">", self.class));
        escape_xml(buf, self.text);
        push_b(buf, b"</text>");
    }
}

impl Board<'_> {
    pub(super) fn furnish(&mut self, sheet: &Sheet) {
        let bottom = self.frame.pt + self.frame.ph;
        let mut below = bottom + X_LABEL;

        if let Some(directions) = &sheet.directions {
            self.directions(sheet, directions, bottom + DIRECTION_TOP);
        }

        if let Some(table) = &sheet.table {
            self.table(sheet, table, below);
            below += table.height();
        }

        self.sides(sheet);
        self.footnotes(sheet, below + 6);
    }

    pub(super) fn rows_title(&mut self, title: &str) {
        Words::new(title, f64::from(ROW_LEFT), f64::from(self.frame.pt - TITLE_LIFT))
            .classed("sp-yl")
            .strong(true)
            .write(&mut self.frame.buf);
    }

    pub(super) fn rows(&mut self, axis: &Axis, rows: &[Row]) {
        for row in rows {
            let y = self.level(axis, row.at);
            let x = f64::from(ROW_LEFT + row.indent as i32 * ROW_INDENT);

            Words::new(&row_name(row, self.frame.pl), x, y)
                .classed("sp-yt")
                .sized(11)
                .strong(row.strong)
                .write(&mut self.frame.buf);
        }
    }

    pub(super) fn sides_width(&self, sheet: &Sheet) -> i32 {
        sheet.sides.iter().map(side_width).sum()
    }

    fn level(&self, axis: &Axis, at: f64) -> f64 {
        f64::from(self.frame.pt) + (1.0 - axis.at(at)) * f64::from(self.frame.ph) + 4.0
    }

    fn sides(&mut self, sheet: &Sheet) {
        let mut right = self.frame.pl + self.frame.pw;

        for side in &sheet.sides {
            right += side_width(side);
            self.side(sheet, side, f64::from(right));
        }
    }

    fn side(&mut self, sheet: &Sheet, side: &Side, right: f64) {
        Words::new(&side.title, right, f64::from(self.frame.pt - TITLE_LIFT))
            .anchored("end")
            .strong(true)
            .write(&mut self.frame.buf);

        for cell in &side.cells {
            let y = self.level(&sheet.y, cell.at);

            Words::new(&cell.text, right, y)
                .anchored("end")
                .strong(cell.strong)
                .write(&mut self.frame.buf);
        }
    }

    fn table(&mut self, sheet: &Sheet, table: &Table, top: i32) {
        let left = self.frame.pl;

        Words::new(table.title, f64::from(left), f64::from(top + TABLE_TOP - 2))
            .strong(true)
            .write(&mut self.frame.buf);

        for (at, row) in table.rows.iter().enumerate() {
            let y = top + TABLE_TOP + TABLE_ROW * (at as i32 + 1) - 2;
            let tint = self.tint(sheet, row.series);

            push_b(&mut self.frame.buf, b"<g data-series=\"");
            push_i(&mut self.frame.buf, row.series as i32);
            push(
                &mut self.frame.buf,
                &format!(
                    "\"><rect x=\"{}\" y=\"{}\" width=\"8\" height=\"8\" rx=\"2\" fill=\"#{tint:06x}\"/>",
                    left - 24,
                    y - 8,
                ),
            );

            Words::new(&table_name(&row.name), f64::from(left - 29), f64::from(y))
                .anchored("end")
                .write(&mut self.frame.buf);

            for (&column, cell) in table.columns.iter().zip(&row.cells) {
                let (x, _) = self.place(sheet, (column, 0.0));

                Words::new(cell, x, f64::from(y))
                    .anchored("middle")
                    .write(&mut self.frame.buf);
            }

            push_b(&mut self.frame.buf, b"</g>");
        }
    }

    fn footnotes(&mut self, sheet: &Sheet, top: i32) {
        let left = match sheet.y.ticks {
            Ticks::Rows(_) => ROW_LEFT,
            _ => self.frame.pl,
        };

        for (at, line) in sheet.footnotes.iter().enumerate() {
            let y = top + FOOTNOTE * (at as i32 + 1) - 2;

            Words::new(line, f64::from(left), f64::from(y)).write(&mut self.frame.buf);
        }
    }

    fn directions(&mut self, sheet: &Sheet, directions: &Directions, y: i32) {
        let (x, _) = self.place(sheet, (directions.from, 0.0));
        let lower = format!("← {}", directions.lower);
        let higher = format!("{} →", directions.higher);

        for (given, text, x, anchor) in [
            (&directions.lower, &lower, x - DIRECTION_GAP, "end"),
            (&directions.higher, &higher, x + DIRECTION_GAP, "start"),
        ] {
            if !given.is_empty() {
                Words::new(text, x, f64::from(y))
                    .anchored(anchor)
                    .write(&mut self.frame.buf);
            }
        }
    }
}
