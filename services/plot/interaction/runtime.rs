use std::fmt::Display;
use std::io::Write;

use super::Asset;

pub(super) static SHAPE_JS: Asset = Asset::js(include_str!("assets/shape.js"));
pub(super) static STAGE_JS: Asset = Asset::js(include_str!("assets/stage.js"));
static FLOW_JS: Asset = Asset::js(include_str!("assets/flow.js"));
static DRAWN_JS: Asset = Asset::js(include_str!("assets/drawn.js"));

const MARK: &str = "<metadata data-flow=\"";
const LIVE: &str = "<metadata data-live=\"1\" data-flow=\"";
const READY: &str = "svg.__spFlow=new";
const KEY: &str = "data-legend=";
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
    let layout: &[&Asset] = match kind.starts_with(DRAWN.as_bytes()) {
        true => &[&SHAPE_JS, &STAGE_JS, &DRAWN_JS],
        false => &[&STAGE_JS, &FLOW_JS],
    };

    layout.iter().map(|asset| asset.script()).collect()
}

pub fn declared(buf: &[u8]) -> Option<String> {
    let head = &buf[..buf.len().min(HEAD)];

    find(head, LIVE)
        .filter(|_| std::str::from_utf8(buf).is_ok_and(|page| page.contains(KEY)))
        .map(|at| scripts(&buf[at..]))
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

    #[test]
    fn a_page_without_a_legend_carries_no_layout_script() {
        let bare = format!("{LIVE}{DRAWN}\"/>");
        let keyed = format!("{bare}<g data-legend=\"0\"/>");

        assert!(declared(bare.as_bytes()).is_none());
        assert!(declared(keyed.as_bytes()).is_some());
    }

    fn demos() -> impl Iterator<Item = (String, String)> {
        use crate::bindings::{alias_registry, fn_registry};

        let registry = crate::chart_variants();
        let families = registry.as_object().cloned().unwrap_or_default();

        families.into_iter().flat_map(|(family, entry)| {
            let variants = entry["variants"].as_array().cloned().unwrap_or_default();

            variants.into_iter().filter_map(move |variant| {
                let key = variant["key"].as_str()?;
                let kwargs = crate::demo_kwargs(&family, key)?;
                let json = crate::plot::chart_demo_registry::kwargs_to_json(kwargs);

                let target = alias_registry::resolve_call_target(&family);
                let html = fn_registry::invoke(fn_registry::find(&target)?, &json);

                Some((format!("{family}/{key}"), html))
            })
        })
    }

    #[test]
    fn every_page_with_a_live_layout_loads_it() {
        let live: Vec<(String, String)> = demos()
            .filter(|(_, html)| html.contains(LIVE) && html.contains(KEY))
            .collect();
        let missing: Vec<&String> = live
            .iter()
            .filter(|(_, html)| !html.contains(READY))
            .map(|(name, _)| name)
            .collect();

        assert!(live.len() > 60, "{} pages declare a layout", live.len());
        assert!(missing.is_empty(), "{missing:?}");
    }
}
