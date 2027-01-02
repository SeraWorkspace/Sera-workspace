use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::catalog::{self, Family};
use super::contracts;
use super::metric::{judge, Verdict};
use super::probe::{self, Record};
use super::scale;
use super::signature::{Backdrop, Renderer, Signature};
use super::theme::{self, Reach};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Variants,
    Defaults,
    Claims,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Tier(pub &'static str, pub usize, pub Scope, pub u64);

pub const TIERS: [Tier; 3] = [
    Tier("1k", 1_000, Scope::Variants, 20),
    Tier("100k", 100_000, Scope::Defaults, 60),
    Tier("1m", 1_000_000, Scope::Claims, 120),
];

pub const BROWSER_TIER: Tier = Tier("10k", 10_000, Scope::Variants, 30);


pub fn html_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("SERA_AUDIT_HTML")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
}


pub fn tiers() -> Vec<Tier> {
    let mut all = TIERS.to_vec();

    if html_dir().is_some() {
        all.insert(1, BROWSER_TIER);
    }

    all
}


fn keep_html(family: &str, variant: &str, n: usize, html: &str) {
    let tier = TIERS
        .iter()
        .chain([&BROWSER_TIER])
        .find(|tier| tier.1 == n)
        .map(|tier| tier.0);

    let (Some(dir), Some(tier)) = (html_dir(), tier) else {
        return;
    };

    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }

    let _ = std::fs::write(dir.join(format!("{family}__{variant}__{tier}.html")), html);
}


pub const CLAIM_FAMILIES: [&str; 6] = ["bar", "line", "scatter", "histogram", "pie", "boxplot"];

#[derive(Clone, Debug, Serialize)]
pub struct Check {
    pub metric: &'static str,
    pub value: f64,
    pub verdict: Verdict,
    pub note: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Outcome {
    pub family: String,
    pub variant: String,
    pub tier: String,
    pub renderer: Option<Renderer>,
    pub ms: Option<f64>,
    pub bytes: Option<usize>,
    pub record: Option<RecordLite>,
    pub checks: Vec<Check>,
}

impl Outcome {
    fn new(family: &str, variant: &str, tier: &str) -> Self {
        Outcome {
            family: family.to_string(),
            variant: variant.to_string(),
            tier: tier.to_string(),
            renderer: None,
            ms: None,
            bytes: None,
            record: None,
            checks: Vec::new(),
        }
    }

    fn check(&mut self, metric: &'static str, value: f64, note: impl Into<String>) {
        let verdict = judge(metric, value);
        self.checks.push(Check { metric, value, verdict, note: note.into() });
    }

    fn holds(&mut self, metric: &'static str, ok: bool, note: impl Into<String>) {
        self.check(metric, f64::from(u8::from(ok)), if ok { String::new() } else { note.into() });
    }

    pub fn worst(&self) -> Verdict {
        self.checks.iter().map(|c| c.verdict).max().unwrap_or(Verdict::Pass)
    }

    pub fn key(&self, metric: &str) -> String {
        format!("{}/{}/{}/{}", self.family, self.variant, self.tier, metric)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sample {
    pub ms: f64,
    pub record: RecordLite,
    pub signature: Signature,
    pub fingerprint: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Memory {
    pub temp_bytes: u64,
    pub temp_peak_bytes: u64,
    pub retained_bytes: u64,
    pub chart_bytes: u64,
    pub residue_bytes: u64,
    pub serde_bytes: u64,
    pub binding_bytes: u64,
    pub emit_bytes: u64,
    pub emit_ms: f64,
    pub scopes: Vec<(String, u64, u64)>,
}

impl From<&Record> for Memory {
    fn from(r: &Record) -> Self {
        let dispatch = std::iter::once(("dispatch".to_string(), r.tally(None)));
        let phases = probe::Phase::ALL.iter().map(|p| (p.key().to_string(), r.tally(Some(*p))));

        Memory {
            temp_bytes: r.temp_bytes(),
            temp_peak_bytes: r.temp_peak_bytes(),
            retained_bytes: r.retained_bytes,
            chart_bytes: r.chart_bytes,
            residue_bytes: r.residue_bytes(),
            serde_bytes: r.serde_bytes(),
            binding_bytes: r.binding_bytes(),
            emit_bytes: r.emit_bytes(),
            emit_ms: r.phase_ms(probe::Phase::Emit),
            scopes: dispatch
                .chain(phases)
                .filter(|(_, tally)| tally.0 > 0)
                .map(|(key, tally)| (key, tally.0, tally.1))
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RecordLite {
    pub total_ms: f64,
    pub phases_ms: Vec<(String, f64)>,
    pub allocs: u64,
    pub alloc_bytes: u64,
    pub peak_bytes: u64,
    pub output_bytes: usize,
    pub binding: String,
    pub memory: Memory,
    pub sources: Vec<String>,
}

impl From<&Record> for RecordLite {
    fn from(r: &Record) -> Self {
        RecordLite {
            total_ms: r.total_ms(),
            phases_ms: probe::Phase::ALL
                .iter()
                .map(|p| (p.key().to_string(), r.phase_ms(*p)))
                .filter(|(_, ms)| *ms > 0.0)
                .collect(),
            allocs: r.allocs,
            alloc_bytes: r.alloc_bytes,
            peak_bytes: r.peak_bytes,
            output_bytes: r.output_bytes,
            binding: r.binding.clone(),
            memory: Memory::from(r),
            sources: r.sources.clone(),
        }
    }
}

pub fn fingerprint(html: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut digits = false;
    for b in html.bytes() {
        let d = b.is_ascii_digit();
        if !(d && digits) {
            (if d { b'0' } else { b }).hash(&mut h);
        }
        digits = d;
    }
    h.finish()
}

fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(|a, b| a.total_cmp(b));
    xs.get(xs.len() / 2).copied().unwrap_or(0.0)
}

pub const PANIC: &str = "panic: ";

pub fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    let text = payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "non-string panic payload".to_string());
    format!("{PANIC}{text}")
}

type Entry = &'static crate::bindings::fn_registry::FnEntry;

#[cfg(feature = "ffi")]
fn through_binding(entry: Entry, json: &str) -> (String, Record) {
    use std::ffi::CString;

    let name = CString::new(entry.name).unwrap_or_default();
    let payload = CString::new(json).unwrap_or_default();

    probe::observe(entry.name, json, || {
        let raw = unsafe { crate::bindings::chart_ffi::sera_call(name.as_ptr(), payload.as_ptr()) };

        if raw.is_null() {
            return crate::bindings::fn_registry::invoke(entry, json);
        }

        unsafe { CString::from_raw(raw) }.into_string().unwrap_or_default()
    })
}

#[cfg(not(feature = "ffi"))]
fn through_binding(entry: Entry, json: &str) -> (String, Record) {
    probe::observe(entry.name, json, || crate::bindings::fn_registry::invoke(entry, json))
}

fn guarded(entry: Entry, json: &str) -> Result<(String, Record), String> {
    let call = std::panic::AssertUnwindSafe(|| through_binding(entry, json));

    std::panic::catch_unwind(call).map_err(panic_text)
}

pub fn quiet_panics() {
    std::panic::set_hook(Box::new(|_| {}));
}

pub fn sample(builder: &str, json: &str, runs: usize) -> Result<Sample, String> {
    sample_with_html(builder, json, runs).map(|(s, _)| s)
}


pub fn sample_with_html(builder: &str, json: &str, runs: usize) -> Result<(Sample, String), String> {
    let entry = crate::bindings::fn_registry::find(builder).ok_or_else(|| format!("`{builder}` is not registered"))?;
    let (mut html, mut record) = guarded(entry, json)?;
    let mut times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let started = Instant::now();
        let (out, rec) = guarded(entry, json)?;
        times.push(started.elapsed().as_secs_f64() * 1e3);
        html = out;
        record = rec;
    }
    let ms = if times.is_empty() { record.total_ms() } else { median(times) };
    let sample = Sample {
        ms,
        record: RecordLite::from(&record),
        signature: Signature::of(&html),
        fingerprint: fingerprint(&html),
    };

    Ok((sample, html))
}

fn kb_metric(kind: &str) -> &'static str {
    match kind {
        "3d" => "kb.demo.3d",
        "map" => "kb.demo.map",
        _ => "kb.demo.2d",
    }
}

fn judge_markup(o: &mut Outcome, s: &Signature, strict: bool) {
    o.holds("output.non_empty", s.renderer != Renderer::Empty, "builder returned an empty string");
    if s.renderer == Renderer::Empty {
        return;
    }
    let xml_ok = s.xml_error.is_none();
    o.holds("xml.valid", xml_ok, s.xml_error.clone().unwrap_or_default());
    o.holds("values.finite", s.non_finite.is_empty(), s.non_finite.join(","));
    o.holds("self_contained", s.external_refs == 0, format!("{} external references", s.external_refs));
    if !strict {
        return;
    }
    o.holds("plot.area", s.plot_area, "zero-sized plot area");
    if s.renderer == Renderer::Svg {
        o.holds("marks.present", s.marks > 0, "no data-idx/data-series marks");
        o.holds("marks.thickness", !s.degenerate(), format!("all {} rect marks are at most 2px thick", s.marks));
        o.holds("a11y.role", s.a11y, "svg has no role or aria-label");
    }
    if !matches!(s.backdrop, Backdrop::NotApplicable) {
        o.holds("backdrop.light", s.backdrop != Backdrop::Dark, "dark background under the default theme");
        o.holds(
            "backdrop.classed",
            matches!(s.backdrop, Backdrop::Light | Backdrop::Dark),
            format!("background is {:?}", s.backdrop),
        );
    }
}

fn judge_memory(o: &mut Outcome, r: &RecordLite) {
    let m = &r.memory;
    let output = r.output_bytes.max(1) as f64;

    let transient = format!("{} B transient for {} B out", m.temp_bytes, r.output_bytes);

    o.check("temp_ratio.demo", m.temp_bytes as f64 / output, transient);
    o.check("residue_kb.demo", m.residue_bytes as f64 / 1024.0, "");
    o.check("serde_ratio.demo", m.serde_bytes as f64 / output, "");
    o.check("emit_ratio.demo", m.emit_bytes as f64 / output, "");

    if !r.binding.is_empty() {
        let boundary = format!("{} binding", r.binding);

        o.check("binding_ratio.demo", m.binding_bytes as f64 / output, boundary);
    }
}

pub fn demo(family: &Family) -> Vec<(Outcome, u64)> {
    let mut out = Vec::new();
    for v in &family.variants {
        let mut o = Outcome::new(&family.name, &v.key, "demo");
        o.holds("dispatch.resolves", family.resolved, format!("`{}` resolves to no builder", family.builder));
        let Some(json) = v.demo.as_deref() else {
            o.holds("demo.available", false, "no chart_demo kwargs for this variant");
            out.push((o, 0));
            continue;
        };
        o.holds("demo.available", true, "");
        let s = match sample(&family.builder, json, 3) {
            Ok(s) => s,
            Err(e) => {
                o.holds("output.no_panic", false, e);
                out.push((o, 0));
                continue;
            }
        };
        o.holds("output.no_panic", true, "");
        o.renderer = Some(s.signature.renderer);
        o.ms = Some(s.ms);
        o.bytes = Some(s.signature.bytes);
        o.record = Some(s.record.clone());
        o.check("gen_ms.demo", s.ms, "");
        o.check(kb_metric(&family.kind), s.signature.bytes as f64 / 1024.0, "");
        o.check("allocs.demo", s.record.allocs as f64, "");
        judge_memory(&mut o, &s.record);
        judge_markup(&mut o, &s.signature, true);
        out.push((o, s.fingerprint));
    }
    let default_print = family
        .default_variant()
        .and_then(|d| out.iter().find(|(o, _)| o.variant == d.key))
        .map(|(_, p)| *p)
        .unwrap_or(0);
    let default_demo = family.default_variant().and_then(|d| d.demo.clone());
    for (o, print) in out.iter_mut() {
        let is_default = family.default_variant().is_some_and(|d| d.key == o.variant);
        if is_default {
            continue;
        }
        if *print != 0 && default_print != 0 {
            o.holds("variant.distinct", *print != default_print, "renders exactly like the default variant");
        }
        if let Some(base) = default_demo.as_deref() {
            let key = if catalog::is_scene_key(&o.variant) { "scene" } else { "variant" };
            let json = scale::with(base, key, serde_json::Value::String(o.variant.clone()));
            match sample(&family.builder, &json, 0) {
                Ok(s) => o.holds(
                    "variant.by_name",
                    s.signature.renderer != Renderer::Empty,
                    format!("{key}=\"{}\" on the default demo data renders nothing", o.variant),
                ),
                Err(e) => o.holds("output.no_panic", false, format!("{key}=\"{}\" on the default demo data: {e}", o.variant)),
            }
        }
    }

    let themed: Vec<(Outcome, u64)> = family
        .variants
        .iter()
        .filter_map(|v| v.demo.as_deref().map(|json| (v, json)))
        .flat_map(|(v, json)| themed_outcomes(family, &v.key, json))
        .map(|o| (o, 0))
        .collect();

    out.extend(themed);
    out
}

fn themed_outcomes(family: &Family, variant: &str, json: &str) -> Vec<Outcome> {
    let Some(entry) = family.entry() else {
        return Vec::new();
    };

    let Ok((plain, _)) = guarded(entry, json) else {
        return Vec::new();
    };

    theme::themes()
        .map(|t| {
            let mut o = Outcome::new(&family.name, variant, t.name());
            let json = scale::with(json, "theme", serde_json::Value::String(t.name().to_string()));

            let verdict = guarded(entry, &json).and_then(|(themed, _)| {
                Reach { theme: t, plain: &plain, themed: &themed }.verdict()
            });

            o.holds("theme.applied", verdict.is_ok(), verdict.err().unwrap_or_default());
            o
        })
        .collect()
}

pub fn in_scope(family: &Family, variant: &str, scope: Scope) -> bool {
    match scope {
        Scope::Variants => true,
        Scope::Defaults => family.default_variant().is_some_and(|d| d.key == variant),
        Scope::Claims => {
            CLAIM_FAMILIES.contains(&family.name.as_str()) && family.default_variant().is_some_and(|d| d.key == variant)
        }
    }
}

pub fn scaled_case(family: &Family, variant: &str, n: usize, max_points: Option<usize>) -> Result<Option<Sample>, String> {
    let Some(demo) = family.variants.iter().find(|v| v.key == variant).and_then(|v| v.demo.as_deref()) else {
        return Ok(None);
    };
    let Some(json) = scale::scaled(demo, n) else {
        return Ok(None);
    };
    let json = match max_points {
        Some(m) => scale::with(&json, "max_points", serde_json::json!(m)),
        None => json,
    };
    let runs = match n {
        0..=10_000 => 3,
        _ => 1,
    };
    let (sample, html) = sample_with_html(&family.builder, &json, runs)?;

    if max_points.is_none() {
        keep_html(&family.name, variant, n, &html);
    }

    Ok(Some(sample))
}

pub fn judge_scaled(family: &Family, variant: &str, tier: Tier, result: &Result<Sample, String>) -> Outcome {
    let Tier(name, n, _, _) = tier;
    let mut o = Outcome::new(&family.name, variant, name);
    let metric: &'static str = match name {
        "1k" => "gen_ms.1k",
        "10k" => "gen_ms.10k",
        "100k" => "gen_ms.100k",
        _ => "gen_ms.1m",
    };
    let s = match result {
        Ok(s) => s,
        Err(e) if e.starts_with(PANIC) => {
            o.holds("output.no_panic", false, e.clone());
            return o;
        }
        Err(e) => {
            o.check(metric, f64::INFINITY, e.clone());
            return o;
        }
    };
    o.renderer = Some(s.signature.renderer);
    o.ms = Some(s.ms);
    o.bytes = Some(s.signature.bytes);
    o.record = Some(s.record.clone());
    o.check(metric, s.ms, "");
    judge_markup(&mut o, &s.signature, false);
    if n == 100_000 {
        o.check("bytes_per_point.100k", s.signature.bytes as f64 / n as f64, "");
        if let Some(threshold) = family.native_threshold {
            o.holds(
                "native.switch",
                s.signature.renderer == Renderer::Canvas,
                format!("still {:?} above the native threshold {threshold}", s.signature.renderer),
            );
        }
    }
    if n == 1_000_000 {
        o.check("peak_mb.1m", s.record.peak_bytes as f64 / (1024.0 * 1024.0), "");
    }
    o
}

pub fn judge_decimation(family: &Family, variant: &str, small: Option<&Sample>, big: Option<&Sample>) -> Option<Outcome> {
    let (small, big) = (small?, big?);
    let mut o = Outcome::new(&family.name, variant, "decimation");
    o.bytes = Some(big.signature.bytes);
    o.ms = Some(big.ms);
    let ratio = big.signature.bytes as f64 / small.signature.bytes.max(1) as f64;
    o.check("decimation.ratio", ratio, format!("{} B at 100k with max_points=1000 vs {} B at 1k", big.signature.bytes, small.signature.bytes));
    Some(o)
}

pub fn contract_outcomes() -> Vec<Outcome> {
    contracts::contracts()
        .into_iter()
        .map(|c| {
            let mut parts = c.id.splitn(2, '/');
            let family = parts.next().unwrap_or(c.id);
            let rest = parts.next().unwrap_or("");
            let mut o = Outcome::new(family, rest, "contract");
            match contracts::run(c) {
                Ok(()) => o.holds("contract", true, ""),
                Err(e) => o.holds("contract", false, e),
            }
            o
        })
        .collect()
}

pub fn mem_cap_mb() -> u64 {
    std::env::var("SERA_AUDIT_MEM_MB").ok().and_then(|v| v.parse().ok()).filter(|&mb| mb > 0).unwrap_or(2048)
}

pub struct Isolate<'a>(pub &'a std::path::Path, pub Duration, pub u64);

impl Isolate<'_> {
    pub fn run(&self, args: &[String]) -> Result<Option<Sample>, String> {
        let mut child = Command::new(self.0)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let started = Instant::now();
        let pid = sysinfo::Pid::from_u32(child.id());
        let mut sys = sysinfo::System::new();
        let kind = sysinfo::ProcessRefreshKind::new().with_memory();
        let cap = self.2.saturating_mul(1024 * 1024);
        loop {
            match child.try_wait().map_err(|e| e.to_string())? {
                Some(_) => break,
                None if started.elapsed() > self.1 => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("timed out after {} s", self.1.as_secs()));
                }
                None if sys.refresh_process_specifics(pid, kind) && sys.process(pid).is_some_and(|p| p.memory() > cap) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("used more than {} MB", self.2));
                }
                None => std::thread::sleep(Duration::from_millis(5)),
            }
        }
        let mut stdout = String::new();
        if let Some(mut pipe) = child.stdout.take() {
            use std::io::Read;
            let _ = pipe.read_to_string(&mut stdout);
        }
        let line = stdout.lines().rev().find(|l| !l.trim().is_empty()).ok_or("the case process crashed or printed nothing")?;
        match line.strip_prefix('!') {
            Some(failure) => Err(failure.to_string()),
            None => serde_json::from_str(line).map_err(|e| e.to_string()),
        }
    }
}

pub fn catalog() -> Vec<Family> {
    catalog::families()
}
