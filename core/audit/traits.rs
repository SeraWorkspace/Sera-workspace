use super::catalog::Family;

pub struct Subject<'a> {
    pub family: &'a Family,
    pub html: &'a str,
}

pub struct Trait {
    pub name: &'static str,
    pub holds: fn(&Subject) -> bool,
}

inventory::collect!(Trait);

macro_rules! chart_trait {
    ($name:literal, $holds:expr) => {
        inventory::submit! {
            Trait { name: $name, holds: $holds }
        }
    };
}

fn tagged(html: &str, open: &str, attrs: &[&str]) -> bool {
    html.match_indices(open).any(|(at, _)| {
        let tag = &html[at..];
        let end = tag.find('>').unwrap_or(tag.len());

        attrs.iter().any(|attr| tag[..end].contains(attr))
    })
}

chart_trait!("svg", |s| s.html.contains("<svg") && !s.html.contains("class=\"c3w\""));
chart_trait!("3d", |s| s.html.contains("class=\"c3w\""));
chart_trait!("map", |s| s.family.kind == "map");
chart_trait!("marks", |s| s.html.contains("data-idx=\""));
chart_trait!("bars", |s| tagged(s.html, "<rect", &["data-idx=\""]));
chart_trait!("points", |s| tagged(s.html, "<circle", &["data-idx=\""]));
chart_trait!("values", |s| tagged(s.html, "<", &["data-v=\"", "data-y=\""]));
chart_trait!("x_ticks", |s| s.html.contains("class=\"sp-xt\""));
chart_trait!("y_ticks", |s| s.html.contains("class=\"sp-yt\""));
chart_trait!("grid", |s| s.html.contains("class=\"sp-gl"));
chart_trait!("title", |s| s.html.contains("class=\"sp-ttl"));
chart_trait!("legend", |s| tagged(s.html, "<g", &["data-legend", "sp-leg-grp"]));
chart_trait!("xy_marks", |s| {
    s.html.contains("data-idx=\"") && s.html.contains("data-x=\"") && s.html.contains("data-y=\"")
});
chart_trait!("cells", |s| s.html.contains("data-c=\""));
chart_trait!("printed_values", |s| s.html.contains("sp-val\""));
chart_trait!("slices", |s| ["pie", "sunburst", "treemap"].contains(&s.family.name.as_str()));
chart_trait!("several_charts", |_| false);
chart_trait!("linked", |s| s.html.contains("data-path=\"") || s.html.contains("data-src=\""));
chart_trait!("bound_colors", |_| {
    crate::GLOBAL_COLOR_BINDINGS.lock().is_ok_and(|bindings| !bindings.is_empty())
});
chart_trait!("ring_gap", |s| s.html.contains("sp-ring-gap-ctrl"));

pub fn find(name: &str) -> Option<&'static Trait> {
    inventory::iter::<Trait>().find(|t| t.name == name)
}

impl Subject<'_> {
    pub fn has(&self, wanted: &str) -> bool {
        wanted
            .split('|')
            .filter_map(|name| find(name.trim()))
            .any(|t| (t.holds)(self))
    }

    pub fn fits(&self, needs: &[&str]) -> bool {
        needs.iter().all(|wanted| self.has(wanted))
    }
}
