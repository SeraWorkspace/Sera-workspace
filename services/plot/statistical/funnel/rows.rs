#[derive(Clone, Copy, Debug)]
pub struct Rows {
    pub top: i32,
    pub room: i32,
    pub gap: i32,
    pub count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub y: i32,
    pub height: i32,
}

impl Row {
    pub fn middle(&self) -> i32 {
        self.y + self.height / 2
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.height
    }
}

impl Rows {
    pub fn crowded(&self) -> bool {
        self.height() < 1
    }

    pub fn at(&self, index: usize) -> Row {
        match self.crowded() {
            true => self.squeezed(index),
            false => self.spaced(index),
        }
    }

    fn height(&self) -> i32 {
        let count = self.count.max(1) as i32;

        (self.room - self.gap * (count - 1)) / count
    }

    fn spaced(&self, index: usize) -> Row {
        let height = self.height();

        Row {
            y: self.top + index as i32 * (height + self.gap),
            height,
        }
    }

    fn squeezed(&self, index: usize) -> Row {
        let y = self.edge(index);

        Row {
            y,
            height: (self.edge(index + 1) - y).max(1),
        }
    }

    fn edge(&self, index: usize) -> i32 {
        let share = index as f64 / self.count as f64;

        self.top + (share * f64::from(self.room)) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::super::{render_funnel_html, FunnelConfig, FunnelVariant};
    use super::*;

    const ROOM: i32 = 414;

    fn rows(count: usize) -> Rows {
        Rows {
            top: 46,
            room: ROOM,
            gap: 3,
            count,
        }
    }

    #[test]
    fn a_few_stages_keep_their_gap() {
        let rows = rows(5);

        assert!(!rows.crowded());
        assert_eq!(rows.at(0), Row { y: 46, height: 80 });
        assert_eq!(rows.at(1), Row { y: 129, height: 80 });
    }

    #[test]
    fn every_stage_stays_inside_the_chart() {
        for count in [1, 7, 103, 104, 105, 414, 1_000, 1_000_000] {
            let rows = rows(count);
            let last = rows.at(count - 1);

            assert!(last.height >= 1, "{count}");
            assert!(last.bottom() <= 46 + ROOM, "{count}");
        }
    }

    #[test]
    fn crowded_stages_fill_the_chart_from_top_to_bottom() {
        let rows = rows(1_000);

        assert!(rows.crowded());
        assert_eq!(rows.at(0).y, 46);
        assert!(rows.at(999).bottom() >= 46 + ROOM - 1);
        assert!((1..1_000).all(|index| rows.at(index).y >= rows.at(index - 1).y));
    }

    fn coordinates(path: &str) -> Vec<f64> {
        path.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .filter_map(|number| number.parse().ok())
            .collect()
    }

    fn value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
        tag.split_once(&format!(" {name}=\""))?
            .1
            .split_once('"')
            .map(|(value, _)| value)
    }

    fn bottom_of(tag: &str) -> f64 {
        let number = |name| value(tag, name).and_then(|text| text.parse::<f64>().ok());

        match value(tag, "d") {
            Some(path) => coordinates(path)
                .chunks_exact(2)
                .map(|point| point[1])
                .fold(0.0, f64::max),
            None => number("y").unwrap_or(f64::MAX) + number("height").unwrap_or(f64::MAX),
        }
    }

    #[test]
    fn a_thousand_stages_fit_in_every_variant() {
        let labels: Vec<String> = (0..1_000).map(|i| format!("Stage {i}")).collect();
        let values: Vec<f64> = (0..1_000).map(|i| f64::from(1_000 - i)).collect();
        let series = vec![
            ("A".to_string(), values.clone()),
            ("B".to_string(), values.clone()),
        ];
        let stages = vec![labels.clone(), labels.clone()];

        for &variant in FunnelVariant::all() {
            let html = render_funnel_html(&FunnelConfig {
                variant,
                labels: &labels,
                values: &values,
                series: &series,
                stage_labels: &stages,
                ..FunnelConfig::default()
            });
            let svg = html.split("</svg>").next().unwrap_or("");
            let marks: Vec<&str> = svg.split(" data-idx=\"").skip(1).collect();
            let height = f64::from(FunnelConfig::default().height);

            assert!(marks.len() >= 1_000, "{variant:?}");
            assert!(marks.iter().all(|tag| bottom_of(tag) <= height), "{variant:?}");
        }
    }

    fn few(variant: FunnelVariant) -> String {
        let labels = ["Visits", "Signups", "Trial", "Paid", "Renewed"].map(String::from);

        render_funnel_html(&FunnelConfig {
            variant,
            labels: &labels,
            values: &[1000.0, 520.0, 210.0, 85.0, 40.0],
            ..FunnelConfig::default()
        })
    }

    fn text_tag<'a>(html: &'a str, text: &str) -> &'a str {
        let end = html.find(&format!(">{text}</text>")).expect("the text is drawn");
        let start = html[..end].rfind("<text").expect("a text tag");

        &html[start..end]
    }

    #[test]
    fn a_narrow_chevron_never_crosses_itself() {
        let html = few(FunnelVariant::Chevron);

        for mark in html.split("<path data-idx=\"").skip(1) {
            let points = coordinates(value(mark, "d").expect("a path"));
            let (left, right) = (points[0], points[2]);
            let (notch, point) = (points[10], points[4]);

            assert!(left < right && notch < right && right < point, "{points:?}");
        }
    }

    #[test]
    fn a_name_wider_than_its_stage_stays_readable() {
        for variant in [
            FunnelVariant::Basic,
            FunnelVariant::Rounded,
            FunnelVariant::Stepped,
            FunnelVariant::Conversion,
            FunnelVariant::Chevron,
        ] {
            let html = few(variant);

            assert!(text_tag(&html, "Visits").contains("fill=\"#ffffff\""), "{variant:?}");
            assert!(text_tag(&html, "Renewed").contains("paint-order"), "{variant:?}");
        }
    }

    #[test]
    fn drop_off_rates_are_drawn_over_the_stages() {
        let html = few(FunnelVariant::Conversion);
        let last = html.rfind("<path data-idx=").expect("a stage");

        assert!(html[last..].contains("&#8595; 48.00%") || html[last..].contains("&#8595; 48%"));
        assert_eq!(html[last..].matches("&#8595;").count(), 4);
    }
}
