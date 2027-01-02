use base64::{engine::general_purpose::STANDARD, Engine};

use crate::plot::svg_nodes::{apply, Edit, Point};
use super::Thinned;
use crate::plot::canvas_points::b64_encode;

const BYTES_PER_POINT: usize = 4;

struct Slot<'a>(usize, &'a str);

impl<'a> Slot<'a> {
    fn find(html: &'a str, open: &str, close: &str) -> Option<Self> {
        let start = html.find(open)? + open.len();
        let len = html[start..].find(close)?;

        Some(Slot(start, &html[start..start + len]))
    }

    fn edit(&self, text: String) -> Edit {
        Edit(self.0..self.0 + self.1.len(), text)
    }
}

fn unpack(chunk: &[u8]) -> Point {
    let number = |at: usize| i16::from_le_bytes([chunk[at], chunk[at + 1]]) as f64;

    (number(0), number(2))
}

pub fn thin(html: &str, n: usize) -> Option<Thinned> {
    let packed = Slot::find(html, "var PTS=b64('", "')")?;
    let count = Slot::find(html, ",N=", ",MODE=")?;
    let raw = STANDARD.decode(packed.1).ok()?;
    let points: Vec<Point> = raw.chunks_exact(BYTES_PER_POINT).map(unpack).collect();

    if points.len() <= n {
        return None;
    }

    let kept = super::kept(&points, n);

    let thinned: Vec<u8> = kept
        .iter()
        .flat_map(|at| &raw[at * BYTES_PER_POINT..(at + 1) * BYTES_PER_POINT])
        .copied()
        .collect();

    let edits = vec![
        count.edit(kept.len().to_string()),
        packed.edit(b64_encode(&thinned)),
    ];

    Some(Thinned {
        html: apply(html, edits),
        markers_follow: true,
    })
}
