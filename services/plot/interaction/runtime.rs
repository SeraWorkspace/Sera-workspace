use std::fmt::Display;
use std::io::Write;

use super::Asset;

static STAGE_JS: Asset = Asset::js(include_str!("assets/stage.js"));
static FLOW_JS: Asset = Asset::js(include_str!("assets/flow.js"));
static DRAWN_JS: Asset = Asset::js(include_str!("assets/drawn.js"));

const MARK: &str = "<metadata data-flow=\"";
const LIVE: &str = "<metadata data-live=\"1\" data-flow=\"";
const READY: &str = "svg.__spFlow=new";
const HEAD: usize = 1 << 16;

pub(super) const DRAWN: &str = "drawn";

pub(super) struct Note<'a>(&'a mut Vec<u8>);

impl<'a> Note<'a> {
    pub(super) fn open(buf: &'a mut Vec<u8>, flow: &str, live: bool) -> Self {
        let head = if live { LIVE } else { MARK };

        buf.extend_from_slice(head.as_bytes());
        buf.extend_from_slice(flow.as_bytes());
        buf.push(b'"');

        Self(buf)
    }

    pub(super) fn set(&mut self, name: &str, value: impl Display) {
        let _ = write!(self.0, " data-{name}=\"{value}\"");
    }
}

impl Drop for Note<'_> {
    fn drop(&mut self) {
        self.0.extend_from_slice(b"/>");
    }
}

fn find(text: &[u8], mark: &str) -> Option<usize> {
    text.windows(mark.len())
        .position(|window| window == mark.as_bytes())
        .map(|at| at + mark.len())
}

fn scripts(kind: &[u8]) -> String {
    let layout = match kind.starts_with(DRAWN.as_bytes()) {
        true => &DRAWN_JS,
        false => &FLOW_JS,
    };

    [&STAGE_JS, layout].map(Asset::script).concat()
}

pub fn declared(buf: &[u8]) -> Option<String> {
    let head = &buf[..buf.len().min(HEAD)];

    find(head, LIVE).map(|at| scripts(&buf[at..]))
}

pub fn ensure(html: String) -> String {
    if html.contains(READY) {
        return html;
    }

    let Some(at) = find(html.as_bytes(), MARK) else {
        return html;
    };

    let layout = scripts(&html.as_bytes()[at..]);

    crate::html::hover::inject_before_body(&html, &format!("{layout}</body>"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layout_script_is_loaded_once() {
        let page = format!("<html><body>{MARK}{DRAWN}\"/></body></html>");
        let once = ensure(page);

        assert_eq!(once.matches(READY).count(), 1);
        assert_eq!(ensure(once.clone()), once);
    }
}
