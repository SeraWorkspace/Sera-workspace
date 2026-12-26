use std::sync::OnceLock;

pub struct Asset {
    source: &'static str,
    compact: OnceLock<String>,
}

impl Asset {
    pub const fn new(source: &'static str) -> Self {
        Self {
            source,
            compact: OnceLock::new(),
        }
    }

    pub fn text(&self) -> &str {
        self.compact.get_or_init(|| {
            self.source
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join("\n")
        })
    }

    pub fn script(&self) -> String {
        format!("<script>{}</script>", self.text())
    }

    pub fn style(&self) -> String {
        format!("<style>{}</style>", self.text())
    }
}

#[cfg(test)]
mod tests {
    use super::Asset;

    #[test]
    fn indentation_and_blank_lines_never_reach_the_page() {
        let asset = Asset::new("a {\n  b: c;\n\n}\n");

        assert_eq!(asset.style(), "<style>a {\nb: c;\n}</style>");
    }
}
