use super::axis::{Row, Ticks};
use super::{Look, Sheet, Side, Table};
use crate::plot::statistical::common::Frame;

const LEFT: i32 = 62;
const TOP: i32 = 46;
const HEADED_TOP: i32 = 58;
const BOTTOM: i32 = 48;
const LEGEND_TEXT: usize = 34;
const LEAST_PLOT: i32 = 24;
const SIDE_END: i32 = 16;
const MOST_LEFT: f64 = 0.4;
const ROW_LETTER: f64 = 5.9;
const SIDE_LETTER: f64 = 5.7;
const TABLE_LETTER: f64 = 5.6;
const TABLE_TEXT: usize = 18;
const TABLE_KEY: i32 = 34;

pub const STRIP: i32 = 64;
pub const ROW_LEFT: i32 = 16;
pub const ROW_INDENT: i32 = 12;
pub const TABLE_TOP: i32 = 20;
pub const TABLE_ROW: i32 = 15;
pub const FOOTNOTE: i32 = 14;
pub const X_LABEL: i32 = 44;

pub struct Margins {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Margins {
    pub fn new(look: &Look, sheet: &Sheet) -> Self {
        let strip = match sheet.columns.is_empty() {
            true => 0,
            false => STRIP,
        };

        let table = sheet.table.as_ref().map_or(0, Table::height);

        let sides = match sheet.sides.as_slice() {
            [] => 0,
            sides => sides.iter().map(side_width).sum::<i32>() + SIDE_END,
        };

        let most = (f64::from(look.width) * MOST_LEFT) as i32;

        let (left, top) = match &sheet.y.ticks {
            Ticks::Rows(rows) => (rows_width(rows).min(most), HEADED_TOP),
            _ => (sheet.table.as_ref().map_or(0, names_width), TOP),
        };

        Self {
            left: left.max(LEFT),
            top,
            right: legend_width(look, sheet) + sides,
            bottom: BOTTOM + strip + table + notes_height(sheet),
        }
    }

    pub fn frame(&self, look: &Look) -> Frame {
        let mut frame = Frame::new_html(
            look.title,
            look.width,
            look.height,
            self.left,
            self.top,
            self.bottom,
            self.right,
            24_000,
        );

        frame.pw = frame.pw.max(LEAST_PLOT);
        frame.ph = frame.ph.max(LEAST_PLOT);
        frame
    }
}

impl Table {
    pub fn height(&self) -> i32 {
        TABLE_TOP + TABLE_ROW * self.rows.len() as i32
    }
}

pub fn notes_height(sheet: &Sheet) -> i32 {
    match sheet.footnotes.len() as i32 {
        0 => 0,
        lines => 6 + FOOTNOTE * lines,
    }
}

pub fn side_width(side: &Side) -> i32 {
    let longest = side
        .cells
        .iter()
        .map(|cell| cell.text.chars().count())
        .chain([side.title.chars().count()])
        .max()
        .unwrap_or(0);

    18 + (longest as f64 * SIDE_LETTER) as i32
}

pub fn shortened(text: &str, most: usize) -> String {
    match text.chars().count() > most {
        true => text.chars().take(most.saturating_sub(1)).chain(['…']).collect(),
        false => text.to_string(),
    }
}

pub fn table_name(name: &str) -> String {
    shortened(name, TABLE_TEXT)
}

pub fn row_name(row: &Row, left: i32) -> String {
    let room = left - ROW_LEFT - row.indent as i32 * ROW_INDENT - 10;

    shortened(&row.text, (f64::from(room) / ROW_LETTER).max(1.0) as usize)
}

fn names_width(table: &Table) -> i32 {
    let longest = table
        .rows
        .iter()
        .map(|row| table_name(&row.name).chars().count())
        .max()
        .unwrap_or(0);

    TABLE_KEY + (longest as f64 * TABLE_LETTER) as i32
}

fn rows_width(rows: &[Row]) -> i32 {
    let longest = rows
        .iter()
        .map(|row| {
            let text = (row.text.chars().count() + 1) as f64 * ROW_LETTER;

            text as i32 + row.indent as i32 * ROW_INDENT
        })
        .max()
        .unwrap_or(0);

    ROW_LEFT + longest + 10
}

fn legend_width(look: &Look, sheet: &Sheet) -> i32 {
    if look.legend_position == "none" {
        return 0;
    }

    let longest = sheet
        .curves
        .iter()
        .map(|curve| curve.name.chars().count().min(LEGEND_TEXT))
        .max()
        .unwrap_or(0);

    match longest {
        0 => 0,
        longest => 44 + longest as i32 * 6,
    }
}
