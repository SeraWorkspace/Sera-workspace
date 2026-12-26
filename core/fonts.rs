const FALLBACK: &[u8] = include_bytes!("../asset/fonts/Ubuntu-Light.ttf");
const FALLBACK_NAME: &str = "Ubuntu";

const SANS: [&str; 9] = [
    "Arial",
    "Helvetica",
    "Liberation Sans",
    "Segoe UI",
    "DejaVu Sans",
    "Noto Sans",
    "Roboto",
    "Ubuntu",
    "Cantarell",
];

macro_rules! svg_fonts {
    ($name:ident, $usvg:path) => {
        pub(crate) mod $name {
            use std::sync::{Arc, OnceLock};

            use $usvg as usvg;

            use usvg::fontdb::{Database, Family, Query};
            use usvg::Options;

            use super::{FALLBACK, FALLBACK_NAME, SANS};

            fn installed(fonts: &Database, name: &str) -> bool {
                let query = Query {
                    families: &[Family::Name(name)],
                    ..Query::default()
                };

                fonts.query(&query).is_some()
            }

            pub(super) fn completed(mut fonts: Database) -> Database {
                let found = SANS.into_iter().find(|name| installed(&fonts, name));

                let family = found.unwrap_or_else(|| {
                    fonts.load_font_data(FALLBACK.to_vec());
                    FALLBACK_NAME
                });

                fonts.set_sans_serif_family(family);

                if !installed(&fonts, "Times New Roman") {
                    fonts.set_serif_family(family);
                }

                if !installed(&fonts, "Courier New") {
                    fonts.set_monospace_family(family);
                }

                fonts
            }

            pub(crate) fn database() -> Arc<Database> {
                static FONTS: OnceLock<Arc<Database>> = OnceLock::new();

                FONTS
                    .get_or_init(|| {
                        let mut fonts = Database::new();

                        fonts.load_system_fonts();
                        Arc::new(completed(fonts))
                    })
                    .clone()
            }

            pub(crate) fn options() -> Options<'static> {
                Options {
                    fontdb: database(),
                    ..Options::default()
                }
            }

            #[cfg(test)]
            mod tests {
                use super::*;

                fn text(fonts: Database) -> bool {
                    let options = Options {
                        fontdb: Arc::new(fonts),
                        ..Options::default()
                    };

                    let svg = concat!(
                        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90\" height=\"30\">",
                        "<text x=\"5\" y=\"20\" font-family=\"Arial,sans-serif\">Revenue</text>",
                        "</svg>",
                    );

                    usvg::Tree::from_str(svg, &options).unwrap().root().has_children()
                }

                #[test]
                fn text_is_drawn_on_a_system_without_any_font() {
                    assert!(!text(Database::new()));
                    assert!(text(completed(Database::new())));
                }

                #[test]
                fn text_is_drawn_with_the_fonts_of_this_system() {
                    assert!(text(Database::clone(&database())));
                }
            }
        }
    };
}

svg_fonts!(png, resvg::usvg);

#[cfg(feature = "sera-report")]
svg_fonts!(pdf, svg2pdf::usvg);
