use std::sync::OnceLock;

type Tidy = fn(&str) -> String;

pub struct Asset {
    source: &'static str,
    tidy: Tidy,
    compact: OnceLock<String>,
}

impl Asset {
    pub const fn new(source: &'static str) -> Self {
        Self::with(source, str::to_owned)
    }

    pub const fn js(source: &'static str) -> Self {
        Self::with(source, tight)
    }

    const fn with(source: &'static str, tidy: Tidy) -> Self {
        Self {
            source,
            tidy,
            compact: OnceLock::new(),
        }
    }

    pub fn text(&self) -> &str {
        self.compact.get_or_init(|| {
            self.source
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(self.tidy)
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

fn tight(line: &str) -> String {
    line.split('\'')
        .enumerate()
        .map(|(i, part)| match i % 2 {
            0 => unspaced(part),
            _ => part.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("'")
}

fn unspaced(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();

    let around = |i: usize| {
        let before = i.checked_sub(1).and_then(|b| chars.get(b));
        before.zip(chars.get(i + 1))
    };

    chars
        .iter()
        .enumerate()
        .filter(|(i, c)| **c != ' ' || around(*i).is_some_and(|(a, b)| separated(*a, *b)))
        .map(|(_, c)| c)
        .collect()
}

fn separated(before: char, after: char) -> bool {
    let word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$');

    (word(before) && word(after)) || (before == after && matches!(before, '+' | '-'))
}

#[cfg(test)]
mod tests {
    use super::Asset;

    #[test]
    fn indentation_and_blank_lines_never_reach_the_page() {
        let asset = Asset::new("a {\n  b: c;\n\n}\n");

        assert_eq!(asset.style(), "<style>a {\nb: c;\n}</style>");
    }

    #[test]
    fn scripts_lose_the_spaces_that_separate_nothing() {
        let asset = Asset::js("var a = b ? 1 : 2;\n\nreturn a + +b;\n");

        assert_eq!(asset.text(), "var a=b?1:2;\nreturn a+ +b;");
    }

    #[test]
    fn quoted_text_keeps_its_spaces() {
        let asset = Asset::js("put(el, 'a > b , c' + n + ' d');");

        assert_eq!(asset.text(), "put(el,'a > b , c'+n+' d');");
    }
}
