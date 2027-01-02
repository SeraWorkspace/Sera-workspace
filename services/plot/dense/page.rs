use std::borrow::Cow;
use std::sync::LazyLock;

use base64::Engine;

use super::bounds::Bounds;
use super::reduce::{reduce, Reduced};
use super::scan::{attribute, pieces, Kind};
use super::{DenseChart, Limits};
use crate::plot::canvas_points::b64_encode;
use crate::plot::interaction::emphasis::GROW_CSS;

const TAG: &str = " data-sp-dense=\"1\"";
const MARK: &str = " data-idx=\"";
const SPLIT: char = '\u{1e}';
const LEVEL: u8 = 1;

const FRAME: &str = concat!(
    "<foreignObject class=\"sp-dense\" width=\"100%\" height=\"100%\">",
    "<canvas xmlns=\"http://www.w3.org/1999/xhtml\"></canvas></foreignObject>"
);
const HITS: &str = "<g class=\"sp-dense-hits\"></g><g class=\"sp-dense-cursor\">";
const DATA: &str = "<script type=\"text/plain\" class=\"sp-dense-data\">";
const RUN: &str = include_str!("assets/dense.js");

const REACH: [&str; 4] = ["data-idx", "data-lbl", "__spModel", "XMLSerializer"];

static SHELL: LazyLock<[usize; REACH.len()]> = LazyLock::new(|| {
    let shell = crate::html::hover::build_chart_html("", "", "[]");

    reach(&crate::tag_axes(shell))
});

fn reach(text: &str) -> [usize; REACH.len()] {
    let rules = GROW_CSS.text();
    let grown = text.matches(rules).count();

    REACH.map(|name| text.matches(name).count() - grown * rules.matches(name).count())
}

struct Page<'a> {
    before: &'a str,
    head: &'a str,
    body: &'a str,
    after: &'a str,
}

impl<'a> Page<'a> {
    fn split(html: &'a str) -> Option<Self> {
        let start = html[..html.find(TAG)?].rfind("<svg")?;
        let open = start + html[start..].find('>')? + 1;
        let close = open + html[open..].find("</svg>")?;
        let body = &html[open..close];

        (!body.contains("<svg")).then_some(Self {
            before: &html[..start],
            head: &html[start..open],
            body,
            after: &html[close..],
        })
    }

    fn frame(&self) -> Option<Bounds> {
        let side = |name| attribute(self.head, name)?.parse().ok();

        Some(Bounds(0.0, 0.0, side("width")?, side("height")?))
    }

    fn keeps_marks_apart(&self) -> bool {
        let outside = reach(self.before)
            .into_iter()
            .zip(reach(self.after))
            .map(|(before, after)| before + after);

        let rescales = self.head.contains(" data-sp=\"") && self.body.contains(" data-legend=\"");

        !rescales && outside.zip(*SHELL).all(|(found, shell)| found <= shell)
    }

    fn pack(&self) -> Option<String> {
        if !self.keeps_marks_apart() || self.body.contains(SPLIT) {
            return None;
        }

        let frame = self.frame()?;
        let found = pieces(self.body, frame)?;
        let limits = Limits::default();
        let marks = found.iter().filter(|piece| piece.kind == Kind::Mark).count();

        if marks <= limits.canvas {
            return None;
        }

        let mut packed = Packed::default();

        if marks > limits.merge {
            let reduced = reduce(&found, frame);

            reduced
                .pieces
                .iter()
                .for_each(|(kind, text)| packed.push(*kind, text));

            if reduced.after < reduced.before {
                packed.push(Kind::Kept, &notice(frame, &reduced));
            }
        } else {
            found
                .iter()
                .for_each(|piece| packed.push(piece.kind, piece.text));
        }

        Some(packed.write(self))
    }
}

fn notice(frame: Bounds, reduced: &Reduced) -> String {
    let outside = match reduced.outside {
        0 => String::new(),
        count => format!(", {} outside the chart", thousands(count)),
    };

    format!(
        concat!(
            "<text class=\"sp-dense-note\" x=\"{}\" y=\"{}\" text-anchor=\"end\" ",
            "font-family=\"Arial,sans-serif\" font-size=\"10\" fill=\"#6b7280\">",
            "Reduced view: {} marks drawn as {}{}</text>"
        ),
        frame.2 - 8.0,
        frame.3 - 5.0,
        thousands(reduced.before),
        thousands(reduced.after),
        outside
    )
}

fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let first = digits.len() % 3;

    digits
        .char_indices()
        .flat_map(|(at, digit)| {
            let gap = at > 0 && at % 3 == first;

            gap.then_some(',').into_iter().chain([digit])
        })
        .collect()
}

#[derive(Default)]
struct Packed {
    front: String,
    back: String,
    cursor: String,
    stream: String,
}

impl Packed {
    fn push(&mut self, kind: Kind, text: &str) {
        if !self.stream.is_empty() {
            self.stream.push(SPLIT);
        }

        match kind {
            Kind::Kept => {
                self.kept_side().push_str(text);
                self.stream.push_str(&format!("k{}", text.len()));
            }
            Kind::Parked => {
                self.stream.push('p');
                self.stream.push_str(text);
            }
            Kind::Mark | Kind::Label => {
                if self.cursor.is_empty() && kind == Kind::Mark {
                    self.cursor.push_str(text);
                }

                self.stream.push('m');
                self.stream.push_str(text);
            }
        }
    }

    fn kept_side(&mut self) -> &mut String {
        match self.cursor.is_empty() {
            true => &mut self.front,
            false => &mut self.back,
        }
    }

    fn write(&self, page: &Page) -> String {
        let data = b64_encode(&miniz_oxide::deflate::compress_to_vec(
            self.stream.as_bytes(),
            LEVEL,
        ));

        [
            page.before,
            page.head,
            &self.front,
            FRAME,
            &self.back,
            HITS,
            &self.cursor,
            "</g></svg>",
            DATA,
            &data,
            "</script><script>",
            RUN,
            "</script>",
            &page.after["</svg>".len()..],
        ]
        .concat()
    }
}

pub fn tag(builder: &str, html: String) -> String {
    let limit = Limits::default().canvas;

    if !DenseChart::covers(builder) || html.matches(MARK).nth(limit).is_none() {
        return html;
    }

    match html.find("<svg") {
        Some(at) => {
            let (before, after) = html.split_at(at + "<svg".len());

            [before, TAG, after].concat()
        }
        None => html,
    }
}

pub fn leave(html: &str) -> Cow<'_, str> {
    if html.contains(DATA) {
        return Cow::Borrowed(html);
    }

    Page::split(html)
        .and_then(|page| page.pack())
        .map_or(Cow::Borrowed(html), Cow::Owned)
}

pub fn open(html: &str) -> Cow<'_, str> {
    unpack(html).map_or(Cow::Borrowed(html), Cow::Owned)
}

fn unpack(html: &str) -> Option<String> {
    let page = Page::split(html)?;
    let (front, rest) = page.body.split_once(FRAME)?;
    let (back, _) = rest.split_once(HITS)?;
    let (_, rest) = page.after.split_once(DATA)?;
    let (data, rest) = rest.split_once("</script>")?;
    let (_, after) = rest.split_once("</script>")?;

    let bytes = base64::engine::general_purpose::STANDARD.decode(data).ok()?;
    let stream = String::from_utf8(miniz_oxide::inflate::decompress_to_vec(&bytes).ok()?).ok()?;

    let kept = [front, back].concat();
    let mut kept = kept.as_str();
    let mut out = [page.before, page.head].concat();

    for piece in stream.split(SPLIT) {
        match piece.split_at_checked(1)? {
            ("k", length) => {
                let (text, rest) = kept.split_at_checked(length.parse().ok()?)?;

                out.push_str(text);
                kept = rest;
            }
            (_, text) => out.push_str(text),
        }
    }

    out.push_str("</svg>");
    out.push_str(after);

    Some(out)
}
