use crate::plot::canvas_points::{
    HierarchyChartEntry, LabeledChartEntry, NativeChartEntry, NativeChartOpts, OhlcChartEntry,
};
#[cfg(feature = "sera-pulse")]
use crate::plot::push_registry::{PushMeta, ScalarMeta};
use crate::plot::statistical::apply_chart_theme;
use std::borrow::Cow;

pub trait NativeInput {
    const DRAWS_HIERARCHY: bool;

    fn title(&self) -> Cow<'_, str>;

    fn numbers(&self, name: &str) -> Option<Cow<'_, [f64]>>;

    fn positions(&self) -> Option<Cow<'_, [f64]>>;

    fn texts(&self, name: &str) -> Option<Cow<'_, [String]>>;

    fn whole(&self, name: &str) -> Option<i32>;

    fn flag(&self, name: &str) -> Option<bool>;

    fn text(&self, name: &str) -> Option<Cow<'_, str>>;

    fn color(&self) -> u32;

    fn column_count(&self) -> usize;
}

pub struct Drawn {
    pub html: String,
    pub hid: u64,
    pub family: &'static str,
    #[cfg(feature = "sera-pulse")]
    pub meta: PushMeta,
}

impl Drawn {
    fn dressed(self, theme: Option<Cow<'_, str>>) -> Self {
        let Some(theme) = theme else {
            return self;
        };

        Self {
            html: apply_chart_theme(self.html, &theme),
            ..self
        }
    }
}

#[cfg(feature = "sera-pulse")]
impl Drawn {
    pub fn register(self, source: impl Into<crate::plot::chart_source_registry::Source>) {
        crate::plot::push_registry::register(self.hid, self.meta);
        crate::plot::chart_source_registry::register(self.hid, self.family, source);
    }
}

fn is_complete(columns: &[&[f64]]) -> bool {
    columns
        .iter()
        .all(|column| column.iter().all(|number| number.is_finite()))
}

struct Size(i32, i32);

struct Settings<'a> {
    size: Size,
    color_hex: u32,
    gridlines: bool,
    x_label: Cow<'a, str>,
    y_label: Cow<'a, str>,
    show_regression: bool,
    regression_type: Cow<'a, str>,
    cols: i32,
    categories: Cow<'a, [String]>,
    variant: Cow<'a, str>,
}

impl<'a> Settings<'a> {
    fn read<T: NativeInput>(input: &'a T, Size(width, height): Size) -> Self {
        Self {
            size: Size(
                input.whole("width").unwrap_or(width),
                input.whole("height").unwrap_or(height),
            ),
            color_hex: input.color(),
            gridlines: input.flag("gridlines").unwrap_or(true),
            x_label: input.text("x_label").unwrap_or_default(),
            y_label: input.text("y_label").unwrap_or_default(),
            show_regression: input.flag("show_regression").unwrap_or(false),
            regression_type: input.text("regression_type").unwrap_or("linear".into()),
            cols: input.column_count() as i32,
            categories: input.texts("categories").unwrap_or_default(),
            variant: input.text("variant").unwrap_or_default(),
        }
    }

    fn options(&self) -> NativeChartOpts<'_> {
        NativeChartOpts {
            width: self.size.0,
            height: self.size.1,
            color_hex: self.color_hex,
            gridlines: self.gridlines,
            x_label: &self.x_label,
            y_label: &self.y_label,
            show_regression: self.show_regression,
            regression_type: &self.regression_type,
            cols: self.cols,
            categories: &self.categories,
            variant: &self.variant,
        }
    }
}

trait Shape: inventory::Collect {
    fn name(&self) -> &'static str;

    fn draw<T: NativeInput>(&self, input: &T) -> Option<Drawn>;
}

impl Shape for NativeChartEntry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn draw<T: NativeInput>(&self, input: &T) -> Option<Drawn> {
        let y = input.numbers("values").or_else(|| input.numbers("y"))?;

        if y.len() <= self.threshold {
            return None;
        }

        let x = input
            .positions()
            .unwrap_or_else(|| (0..y.len()).map(|at| at as f64).collect());

        if !is_complete(&[&x, &y]) {
            return None;
        }

        let settings = Settings::read(input, Size(900, 500));
        let (html, hid) = (self.render)(&input.title(), &x, &y, &settings.options());

        Some(Drawn {
            html,
            hid,
            family: self.name,
            #[cfg(feature = "sera-pulse")]
            meta: PushMeta::from_xy(&x, &y, settings.size.0, settings.size.1),
        })
    }
}

impl Shape for LabeledChartEntry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn draw<T: NativeInput>(&self, input: &T) -> Option<Drawn> {
        let values = input.numbers("values")?;

        if values.len() <= self.threshold || !is_complete(&[&values]) {
            return None;
        }

        let labels = input.texts("labels")?;

        if labels.len() * input.column_count().max(1) < values.len() {
            return None;
        }

        let settings = Settings::read(input, Size(900, 500));
        let (html, hid) = (self.render)(&input.title(), &labels, &values, &settings.options());

        #[cfg(feature = "sera-pulse")]
        let axis = match settings.cols {
            0 => crate::plot::default::bar::bar_plot_h(settings.size.1),
            _ => 1000,
        };

        Some(Drawn {
            html,
            hid,
            family: self.name,
            #[cfg(feature = "sera-pulse")]
            meta: PushMeta::from_values(&values, axis),
        })
    }
}

impl Shape for OhlcChartEntry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn draw<T: NativeInput>(&self, input: &T) -> Option<Drawn> {
        let open = input.numbers("open")?;
        let high = input.numbers("high")?;
        let low = input.numbers("low")?;
        let close = input.numbers("close")?;

        let prices: [&[f64]; 4] = [&open, &high, &low, &close];

        if close.len() <= self.threshold || !is_complete(&prices) {
            return None;
        }

        let labels = input.texts("labels").unwrap_or_default();
        let settings = Settings::read(input, Size(1100, 500));

        let (html, hid) = (self.render)(
            &input.title(),
            &labels,
            &open,
            &high,
            &low,
            &close,
            &settings.options(),
        );

        Some(Drawn {
            html,
            hid,
            family: self.name,
            #[cfg(feature = "sera-pulse")]
            meta: PushMeta::from_vector_shared_scale(&prices, (settings.size.1 - 36 - 48).max(10)),
        })
    }
}

impl Shape for HierarchyChartEntry {
    fn name(&self) -> &'static str {
        self.name
    }

    fn draw<T: NativeInput>(&self, input: &T) -> Option<Drawn> {
        let values = input.numbers("values").filter(|_| T::DRAWS_HIERARCHY)?;

        if values.len() <= self.threshold || !is_complete(&[&values]) {
            return None;
        }

        let labels = input.texts("labels")?;
        let parents = input.texts("parents")?;

        if labels.len().min(parents.len()) < values.len() {
            return None;
        }

        let settings = Settings::read(input, Size(760, 520));

        let (html, hid, _min_val, _range_val) = (self.render)(
            &input.title(),
            &labels,
            &parents,
            &values,
            &settings.options(),
        );

        Some(Drawn {
            html,
            hid,
            family: self.name,
            #[cfg(feature = "sera-pulse")]
            meta: PushMeta::Scalar(ScalarMeta {
                min_val: _min_val,
                range_val: _range_val,
                axis_px: 1000,
            }),
        })
    }
}

fn draw_as<S: Shape, T: NativeInput>(target: &str, input: &T) -> Option<Drawn> {
    inventory::iter::<S>()
        .find(|shape| shape.name() == target)?
        .draw(input)
}

#[cfg_attr(feature = "audit", crate::sera_audit(phase = Native))]
pub fn draw<T: NativeInput>(target: &str, input: &T) -> Option<Drawn> {
    draw_as::<NativeChartEntry, T>(target, input)
        .or_else(|| draw_as::<LabeledChartEntry, T>(target, input))
        .or_else(|| draw_as::<OhlcChartEntry, T>(target, input))
        .or_else(|| draw_as::<HierarchyChartEntry, T>(target, input))
        .map(|drawn| drawn.dressed(input.text("theme")))
}
