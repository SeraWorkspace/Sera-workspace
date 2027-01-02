use base64::Engine;

use crate::plot::interaction::Lens;

const START: &str = "(function(){var cv=document.getElementById('spcv";

#[derive(Clone)]
pub(super) struct Script<'a>(&'a str);

impl<'a> Script<'a> {
    pub(super) fn of(html: &'a str) -> Option<Self> {
        let canvas = html.find("<canvas id=\"spcv")?;
        let start = canvas + html[canvas..].find(START)?;

        Some(Self(&html[start..]))
    }

    pub(super) fn lens(&self) -> Lens {
        Lens::declared(self.0)
    }

    pub(super) fn skip(&mut self, marker: &str) -> Option<()> {
        let at = self.0.find(marker)?;

        self.0 = &self.0[at + marker.len()..];
        Some(())
    }

    pub(super) fn until(&mut self, marker: &str) -> Option<&'a str> {
        let (inside, after) = self.0.split_once(marker)?;

        self.0 = after;
        Some(inside)
    }

    pub(super) fn number(&mut self, name: &str) -> Option<f64> {
        self.skip(&format!("{name}="))?;

        let end = self.0.find([',', ';'])?;

        self.0[..end].parse().ok()
    }

    pub(super) fn numbers<const N: usize>(&mut self, names: [&str; N]) -> Option<[f64; N]> {
        let mut found = [0.0; N];

        for (value, name) in found.iter_mut().zip(names) {
            *value = self.number(name)?;
        }

        Some(found)
    }

    pub(super) fn text(&mut self, before: &str) -> Option<String> {
        self.skip(&format!("{before}'"))?;
        self.literal()
    }

    pub(super) fn texts(&mut self, name: &str) -> Option<Vec<String>> {
        self.skip(&format!("var {name}=["))?;

        let mut found = Vec::new();

        while !self.0.starts_with(']') {
            self.skip("'")?;
            found.push(self.literal()?);
        }

        Some(found)
    }

    fn literal(&mut self) -> Option<String> {
        let end = self.0.find(['\'', '\\'])?;

        if self.0[end..].starts_with('\'') {
            let text = self.0[..end].to_string();
            self.0 = &self.0[end + 1..];

            return Some(text);
        }

        let mut text = String::new();
        let mut letters = self.0.char_indices();

        while let Some((at, letter)) = letters.next() {
            match letter {
                '\'' => {
                    self.0 = &self.0[at + 1..];
                    return Some(text);
                }
                '\\' => text.push(escaped(letters.next()?.1, &mut letters)?),
                _ => text.push(letter),
            }
        }

        None
    }
}

fn escaped(letter: char, rest: &mut std::str::CharIndices) -> Option<char> {
    let digits = match letter {
        'n' => return Some('\n'),
        'r' => return Some('\r'),
        't' => return Some('\t'),
        'x' => 2,
        'u' => 4,
        other => return Some(other),
    };

    let code: String = rest.take(digits).map(|(_, digit)| digit).collect();

    char::from_u32(u32::from_str_radix(&code, 16).ok()?)
}

pub(super) fn pixels(packed: &str, lens: Lens) -> Option<Vec<(i16, i16)>> {
    let raw = base64::engine::general_purpose::STANDARD
        .decode(packed)
        .ok()?;

    let place = |low: u8, high: u8| {
        let value = i16::from_le_bytes([low, high]);

        lens.unpack(i32::from(value)) as i16
    };

    let pairs = raw
        .chunks_exact(4)
        .map(|pair| (place(pair[0], pair[1]), place(pair[2], pair[3])));

    Some(pairs.collect())
}

pub(super) fn round(value: f64) -> f64 {
    (value + 0.5).floor()
}

pub(super) fn plain(value: f64) -> String {
    if value.abs() >= 1e21 {
        return format!("{value:e}").replace('e', "e+");
    }

    format!("{}", value + 0.0)
}

pub(super) fn fixed(value: f64) -> String {
    let halfway = (value * 8.0).fract() == 0.0;

    let value = if halfway {
        (value * 100.0).round() / 100.0
    } else {
        value
    };

    format!("{:.2}", value + 0.0)
}

pub(super) fn grouped(value: f64) -> String {
    let digits = format!("{:.0}", value.abs());
    let mut text = String::with_capacity(digits.len() * 4 / 3 + 1);

    if value < 0.0 {
        text.push('-');
    }

    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at) % 3 == 0 {
            text.push(',');
        }

        text.push(digit);
    }

    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_like_the_browser_writes_them() {
        assert_eq!(fixed(0.125), "0.13");
        assert_eq!(fixed(-0.125), "-0.13");
        assert_eq!(fixed(1.005), "1.00");
        assert_eq!(fixed(-0.0), "0.00");

        assert_eq!(plain(round(-2.5)), "-2");
        assert_eq!(plain(round(-0.4)), "0");
        assert_eq!(plain(0.1), "0.1");
        assert_eq!(plain(1e21), "1e+21");

        assert_eq!(grouped(999.0), "999");
        assert_eq!(grouped(-1234567.0), "-1,234,567");
    }

    #[test]
    fn a_text_is_read_back_with_its_escapes() {
        let mut script =
            Script(r"var XL='l\'été \\ 東京\n\u003cb\x3e';var GN=['a','b\'c'];var Z=[];");

        assert_eq!(script.text("XL=").unwrap(), "l'été \\ 東京\n<b>");
        assert_eq!(script.texts("GN").unwrap(), ["a", "b'c"]);
        assert!(script.texts("Z").unwrap().is_empty());
        assert!(script.text("absent=").is_none());
    }
}
