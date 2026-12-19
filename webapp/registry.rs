use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

static STATE_LOCK_WARNED: AtomicBool = AtomicBool::new(false);

fn warn_state_lock_once(caller: &str) {
    if !STATE_LOCK_WARNED.swap(true, Ordering::Relaxed) {
        eprintln!(
            "seraplot: webapp AppState mutex poisoned in {caller} -- page renders and event \
             callbacks will silently stop updating from here on; this warning prints once"
        );
    }
}

use pyo3::prelude::*;
use pyo3::types::PyTuple;
use tokio::sync::broadcast;

use super::components::BOOTSTRAP_JS;
use super::flow::{plan, Wire};
use super::py::NoUpdate;
use super::server::EventDispatcher;
use super::ws::OPCODE_TEXT;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComponentKind {
    Slider,
    Checkbox,
    Text,
    ChartEvent,
    Store,
}

impl ComponentKind {
    fn to_py(self, py: Python<'_>, raw: &str) -> PyObject {
        match self {
            ComponentKind::Slider => raw.parse::<f64>().unwrap_or(0.0).into_py(py),
            ComponentKind::Checkbox => (raw == "true").into_py(py),
            ComponentKind::Text => raw.into_py(py),
            ComponentKind::ChartEvent | ComponentKind::Store => py
                .import_bound("json")
                .and_then(|json| json.call_method1("loads", (raw,)))
                .map(|v| v.unbind())
                .unwrap_or_else(|_| py.None()),
        }
    }
}

struct RegisteredCallback {
    input_ids: Vec<String>,
    state_ids: Vec<String>,
    output_ids: Vec<String>,
    handler: PyObject,
}

struct Job {
    handler: PyObject,
    args: Vec<(ComponentKind, String)>,
    outputs: Vec<(String, ComponentKind)>,
}

enum Outcome {
    Skip,
    Html(String),
    Value(String),
}

struct RegisteredTimer {
    every_secs: f64,
    output_id: String,
    handler: PyObject,
}

struct PageState {
    title: String,
    layout: Vec<String>,
}

pub struct AppState {
    app_title: String,
    pages: HashMap<String, PageState>,
    current_page: String,
    component_html: HashMap<String, String>,
    values: HashMap<String, String>,
    kinds: HashMap<String, ComponentKind>,
    sessions: HashMap<u64, HashMap<String, String>>,
    next_session: AtomicU64,
    callbacks: Vec<RegisteredCallback>,
    timers: Vec<RegisteredTimer>,
    credentials: Option<(String, String)>,
    push_tx: broadcast::Sender<(u8, Vec<u8>)>,
}

impl AppState {
    pub fn new(title: &str) -> Self {
        let mut pages = HashMap::new();
        pages.insert("/".to_string(), PageState { title: title.to_string(), layout: Vec::new() });
        let (push_tx, _) = broadcast::channel(64);
        Self {
            app_title: title.to_string(),
            pages,
            current_page: "/".to_string(),
            component_html: HashMap::new(),
            values: HashMap::new(),
            kinds: HashMap::new(),
            sessions: HashMap::new(),
            next_session: AtomicU64::new(1),
            callbacks: Vec::new(),
            timers: Vec::new(),
            credentials: None,
            push_tx,
        }
    }

    pub fn page(&mut self, path: &str, title: Option<String>) {
        if !self.pages.contains_key(path) {
            let t = title.clone().unwrap_or_else(|| self.app_title.clone());
            self.pages.insert(path.to_string(), PageState { title: t, layout: Vec::new() });
        } else if let Some(t) = title {
            self.pages.get_mut(path).unwrap().title = t;
        }
        self.current_page = path.to_string();
    }

    pub fn add_component(&mut self, id: &str, html: String, initial_value: &str, kind: ComponentKind) {
        if let Some(p) = self.pages.get_mut(&self.current_page) {
            p.layout.push(id.to_string());
        }
        self.component_html.insert(id.to_string(), html);
        self.values.insert(id.to_string(), initial_value.to_string());
        self.kinds.insert(id.to_string(), kind);
    }

    pub fn set_output(&mut self, id: &str, html: String) {
        if let Some(p) = self.pages.get_mut(&self.current_page) {
            if !p.layout.iter().any(|existing| existing == id) {
                p.layout.push(id.to_string());
            }
        }
        self.component_html.insert(id.to_string(), html);
        self.kinds.entry(id.to_string()).or_insert(ComponentKind::ChartEvent);
    }

    pub fn add_callback(&mut self, inputs: Vec<String>, outputs: Vec<String>, states: Vec<String>, handler: PyObject) {
        for o in &outputs {
            self.kinds.entry(o.clone()).or_insert(ComponentKind::ChartEvent);
        }
        self.callbacks.push(RegisteredCallback { input_ids: inputs, state_ids: states, output_ids: outputs, handler });
    }

    pub fn add_store(&mut self, id: &str, json: String) {
        self.values.insert(id.to_string(), json);
        self.kinds.insert(id.to_string(), ComponentKind::Store);
    }

    fn kind(&self, id: &str) -> ComponentKind {
        self.kinds.get(id).copied().unwrap_or(ComponentKind::Text)
    }

    fn plan(&self, trigger: &str) -> Vec<usize> {
        let wires: Vec<Wire<'_>> = self
            .callbacks
            .iter()
            .map(|cb| Wire { inputs: &cb.input_ids, outputs: &cb.output_ids })
            .collect();
        plan(&wires, trigger)
    }

    fn job(&self, py: Python<'_>, index: usize, session: u64, changed: &HashSet<String>) -> Option<Job> {
        let cb = self.callbacks.get(index)?;
        if !cb.input_ids.iter().any(|i| changed.contains(i)) {
            return None;
        }
        Some(Job {
            handler: cb.handler.clone_ref(py),
            args: cb
                .input_ids
                .iter()
                .chain(&cb.state_ids)
                .map(|id| (self.kind(id), self.session_value(session, id)))
                .collect(),
            outputs: cb.output_ids.iter().map(|id| (id.clone(), self.kind(id))).collect(),
        })
    }

    pub fn add_timer(&mut self, every_secs: f64, output: &str, handler: PyObject) {
        self.timers.push(RegisteredTimer { every_secs, output_id: output.to_string(), handler });
    }

    pub fn set_auth(&mut self, username: &str, password: &str) {
        self.credentials = Some((username.to_string(), password.to_string()));
    }

    pub fn push(&mut self, id: &str, html: String) {
        self.component_html.insert(id.to_string(), html.clone());
        let update = serde_json::json!({ "type": "update", "id": format!("{id}-wrap"), "html": html });
        let _ = self.push_tx.send((OPCODE_TEXT, update.to_string().into_bytes()));
    }

    fn new_session(&self) -> u64 {
        self.next_session.fetch_add(1, Ordering::Relaxed)
    }

    fn session_value(&self, session: u64, id: &str) -> String {
        self.sessions
            .get(&session)
            .and_then(|vals| vals.get(id))
            .cloned()
            .or_else(|| self.values.get(id).cloned())
            .unwrap_or_default()
    }

    fn render_page(&self, path: &str) -> Option<String> {
        let page = self.pages.get(path)?;
        let body: String = page
            .layout
            .iter()
            .map(|id| format!("<div id=\"{id}-wrap\" role=\"status\" aria-live=\"polite\" aria-atomic=\"true\"></div>"))
            .collect();
        let initial: serde_json::Map<String, serde_json::Value> = page
            .layout
            .iter()
            .map(|id| (format!("{id}-wrap"), serde_json::Value::String(self.component_html.get(id).cloned().unwrap_or_default())))
            .collect();
        let initial = serde_json::Value::Object(initial).to_string().replace("</", "<\\/").replace("<!--", "<\\u0021--");
        Some(format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title></head><body>{}<script>window.__sp_initial={};{}</script></body></html>",
            page.title, body, initial, BOOTSTRAP_JS
        ))
    }
}

fn extract_html(py: Python<'_>, obj: &PyObject) -> PyResult<String> {
    if let Ok(s) = obj.extract::<String>(py) {
        return Ok(s);
    }
    obj.getattr(py, "html")?.extract::<String>(py)
}

fn outcome(py: Python<'_>, output_id: &str, kind: ComponentKind, obj: &PyObject) -> Outcome {
    if obj.bind(py).is_instance_of::<NoUpdate>() {
        return Outcome::Skip;
    }
    if kind == ComponentKind::Store {
        return match py.import_bound("json").and_then(|json| json.call_method1("dumps", (obj,))) {
            Ok(v) => v.extract::<String>().map(Outcome::Value).unwrap_or(Outcome::Skip),
            Err(e) => {
                eprintln!("seraplot webapp: store '{output_id}' got a value that is not JSON-serialisable: {e}");
                Outcome::Skip
            }
        };
    }
    match extract_html(py, obj) {
        Ok(html) => Outcome::Html(html),
        Err(e) => {
            eprintln!("seraplot webapp: callback for output '{output_id}' did not return renderable html/Chart: {e}");
            Outcome::Skip
        }
    }
}

impl Job {
    fn run(self, py: Python<'_>) -> Vec<(String, Outcome)> {
        let label = self.outputs.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>().join(", ");
        let args: Vec<PyObject> = self.args.iter().map(|(kind, raw)| kind.to_py(py, raw)).collect();
        let result = match self.handler.call1(py, PyTuple::new_bound(py, &args)) {
            Ok(r) => r,
            Err(e) => {
                e.print(py);
                eprintln!("seraplot webapp: callback for output '{label}' raised an exception (see traceback above)");
                return Vec::new();
            }
        };
        let values: Vec<PyObject> = if self.outputs.len() == 1 {
            vec![result]
        } else {
            match result.extract::<Vec<PyObject>>(py) {
                Ok(v) if v.len() == self.outputs.len() => v,
                _ => {
                    eprintln!("seraplot webapp: callback for outputs '{label}' must return one value per output");
                    return Vec::new();
                }
            }
        };
        self.outputs
            .into_iter()
            .zip(values)
            .map(|((id, kind), obj)| {
                let o = outcome(py, &id, kind, &obj);
                (id, o)
            })
            .collect()
    }
}

impl EventDispatcher for Mutex<AppState> {
    fn page_html(&self, path: &str) -> Option<String> {
        match self.lock() {
            Ok(state) => state.render_page(path),
            Err(_) => {
                warn_state_lock_once("page_html");
                None
            }
        }
    }

    fn open_session(&self) -> u64 {
        match self.lock() {
            Ok(state) => state.new_session(),
            Err(_) => {
                warn_state_lock_once("open_session");
                0
            }
        }
    }

    fn credentials(&self) -> Option<(String, String)> {
        match self.lock() {
            Ok(state) => state.credentials.clone(),
            Err(_) => None,
        }
    }

    fn subscribe(&self) -> broadcast::Receiver<(u8, Vec<u8>)> {
        match self.lock() {
            Ok(state) => state.push_tx.subscribe(),
            Err(_) => broadcast::channel(1).1,
        }
    }

    fn timer_intervals(&self) -> Vec<f64> {
        match self.lock() {
            Ok(state) => state.timers.iter().map(|t| t.every_secs).collect(),
            Err(_) => Vec::new(),
        }
    }

    fn tick_timer(&self, index: usize) {
        Python::with_gil(|py| {
            let job = match self.lock() {
                Ok(state) => state.timers.get(index).map(|t| Job {
                    handler: t.handler.clone_ref(py),
                    args: Vec::new(),
                    outputs: vec![(t.output_id.clone(), state.kind(&t.output_id))],
                }),
                Err(_) => {
                    warn_state_lock_once("tick_timer");
                    None
                }
            };
            let Some(job) = job else { return };
            for (id, o) in job.run(py) {
                if let (Outcome::Html(html), Ok(mut state)) = (o, self.lock()) {
                    state.push(&id, html);
                }
            }
        });
    }

    fn on_event(&self, session: u64, component_id: &str, value: &str) -> Vec<(String, String)> {
        let order = match self.lock() {
            Ok(mut state) => {
                state.sessions.entry(session).or_default().insert(component_id.to_string(), value.to_string());
                state.plan(component_id)
            }
            Err(_) => {
                warn_state_lock_once("on_event");
                return Vec::new();
            }
        };
        let mut changed = HashSet::from([component_id.to_string()]);
        let mut updates = Vec::new();
        Python::with_gil(|py| {
            for index in order {
                let job = match self.lock() {
                    Ok(state) => state.job(py, index, session, &changed),
                    Err(_) => return,
                };
                let Some(job) = job else { continue };
                let results = job.run(py);
                let Ok(mut state) = self.lock() else { return };
                for (id, o) in results {
                    match o {
                        Outcome::Skip => continue,
                        Outcome::Html(html) => {
                            state.component_html.insert(id.clone(), html.clone());
                            updates.push((format!("{id}-wrap"), html));
                        }
                        Outcome::Value(v) => {
                            state.sessions.entry(session).or_default().insert(id.clone(), v);
                        }
                    }
                    changed.insert(id);
                }
            }
        });
        updates
    }
}

#[cfg(test)]
mod live_update_dom_id_tests {
    use super::*;

    #[test]
    fn on_event_update_id_matches_an_id_actually_present_in_the_rendered_page() {
        pyo3::prepare_freethreaded_python();
        Python::with_gil(|py| {
            let state = Mutex::new(AppState::new("Test"));
            {
                let mut s = state.lock().unwrap();
                s.add_component("dd", "<select id=\"dd\"></select>".to_string(), "A", ComponentKind::Text);
                s.set_output("out", "<p>initial</p>".to_string());
                let handler: PyObject = py
                    .eval_bound("lambda v: '<p>' + v + '</p>'", None, None)
                    .unwrap()
                    .into();
                s.add_callback(vec!["dd".to_string()], vec!["out".to_string()], Vec::new(), handler);
            }

            let session = EventDispatcher::open_session(&state);
            let updates = EventDispatcher::on_event(&state, session, "dd", "B");
            assert_eq!(updates.len(), 1);
            let (update_id, _html) = &updates[0];

            let page = EventDispatcher::page_html(&state, "/").unwrap();
            assert!(
                page.contains(&format!("id=\"{update_id}\"")),
                "the id targeted by a live update ({update_id}) must exist in the initial page, \
                 otherwise the browser's getElementById lookup silently finds nothing and the \
                 update never reaches the DOM. Page: {page}"
            );
        });
    }

    #[test]
    fn two_sessions_do_not_clobber_each_others_input_values() {
        pyo3::prepare_freethreaded_python();
        Python::with_gil(|py| {
            let state = Mutex::new(AppState::new("Test"));
            {
                let mut s = state.lock().unwrap();
                s.add_component("slider", "<input>".to_string(), "0", ComponentKind::Slider);
                s.set_output("out", "<p>0</p>".to_string());
                let handler: PyObject = py.eval_bound("lambda v: '<p>' + str(v) + '</p>'", None, None).unwrap().into();
                s.add_callback(vec!["slider".to_string()], vec!["out".to_string()], Vec::new(), handler);
            }

            let session_a = EventDispatcher::open_session(&state);
            let session_b = EventDispatcher::open_session(&state);
            EventDispatcher::on_event(&state, session_a, "slider", "10");
            let updates_b = EventDispatcher::on_event(&state, session_b, "slider", "20");

            assert_eq!(updates_b[0].1, "<p>20.0</p>");
            let s = state.lock().unwrap();
            assert_eq!(s.session_value(session_a, "slider"), "10");
            assert_eq!(s.session_value(session_b, "slider"), "20");
        });
    }

    #[test]
    fn typed_slider_argument_arrives_as_a_python_float_not_a_string() {
        pyo3::prepare_freethreaded_python();
        Python::with_gil(|py| {
            let state = Mutex::new(AppState::new("Test"));
            {
                let mut s = state.lock().unwrap();
                s.add_component("slider", "<input>".to_string(), "5", ComponentKind::Slider);
                s.set_output("out", "<p></p>".to_string());
                let handler: PyObject = py.eval_bound("lambda v: '<p>' + str(v * 2) + '</p>'", None, None).unwrap().into();
                s.add_callback(vec!["slider".to_string()], vec!["out".to_string()], Vec::new(), handler);
            }
            let session = EventDispatcher::open_session(&state);
            let updates = EventDispatcher::on_event(&state, session, "slider", "7.5");
            assert_eq!(updates[0].1, "<p>15.0</p>");
        });
    }

    #[test]
    fn initial_chart_html_cannot_break_out_of_the_bootstrap_script() {
        let mut s = AppState::new("Test");
        s.set_output("chart", "<div><script>var a=1;</script><!-- x --></div>".to_string());
        let page = s.render_page("/").unwrap();
        let boot = page.split("window.__sp_initial=").nth(1).unwrap();
        let json = &boot[..boot.find(";(function(){").unwrap()];
        assert!(!json.contains("</script>") && !json.contains("<!--"));
        let parsed: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(parsed["chart-wrap"], "<div><script>var a=1;</script><!-- x --></div>");
        assert!(page.contains("id=\"chart-wrap\""));
    }

    #[test]
    fn a_chart_output_used_as_an_input_hands_python_the_event_as_a_dict() {
        pyo3::prepare_freethreaded_python();
        Python::with_gil(|py| {
            let state = Mutex::new(AppState::new("Test"));
            {
                let mut s = state.lock().unwrap();
                s.set_output("chart", "<svg></svg>".to_string());
                s.set_output("detail", "<p></p>".to_string());
                let handler: PyObject = py
                    .eval_bound("lambda ev: '<p>' + ev['type'] + ':' + ev['label'] + ':' + str(ev['idx']) + '</p>' if ev else '<p>none</p>'", None, None)
                    .unwrap()
                    .into();
                s.add_callback(vec!["chart".to_string()], vec!["detail".to_string()], Vec::new(), handler);
            }
            let session = EventDispatcher::open_session(&state);
            let updates = EventDispatcher::on_event(&state, session, "chart", r#"{"type":"click","idx":2,"label":"Gamma","value":25,"data":{}}"#);
            assert_eq!(updates, vec![("detail-wrap".to_string(), "<p>click:Gamma:2</p>".to_string())]);
            let updates = EventDispatcher::on_event(&state, session, "chart", "not json");
            assert_eq!(updates[0].1, "<p>none</p>");
        });
    }

    fn cb(py: Python<'_>, src: &str) -> PyObject {
        py.eval_bound(src, None, None).unwrap().into()
    }

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_store_written_by_one_callback_cascades_into_its_dependents() {
        pyo3::prepare_freethreaded_python();
        Python::with_gil(|py| {
            let state = Mutex::new(AppState::new("Test"));
            {
                let mut s = state.lock().unwrap();
                s.add_component("dd", String::new(), "a", ComponentKind::Text);
                s.add_store("picked", "null".to_string());
                s.set_output("left", String::new());
                s.set_output("right", String::new());
                s.add_callback(strs(&["picked"]), strs(&["left", "right"]), Vec::new(), cb(py, "lambda p: ('<b>' + p['name'] + '</b>', '<i>' + str(p['n']) + '</i>')"));
                s.add_callback(strs(&["dd"]), strs(&["picked"]), Vec::new(), cb(py, "lambda v: {'name': v.upper(), 'n': len(v)}"));
            }
            let session = EventDispatcher::open_session(&state);
            let updates = EventDispatcher::on_event(&state, session, "dd", "abc");
            assert_eq!(updates, vec![("left-wrap".to_string(), "<b>ABC</b>".to_string()), ("right-wrap".to_string(), "<i>3</i>".to_string())]);
        });
    }

    #[test]
    fn no_update_leaves_an_output_alone_and_stops_its_cascade() {
        pyo3::prepare_freethreaded_python();
        Python::with_gil(|py| {
            let state = Mutex::new(AppState::new("Test"));
            {
                let mut s = state.lock().unwrap();
                s.add_component("dd", String::new(), "a", ComponentKind::Text);
                s.add_store("mid", "0".to_string());
                s.set_output("out", String::new());
                s.set_output("echo", String::new());
                let no_update = Py::new(py, NoUpdate).unwrap().into_any();
                let globals = pyo3::types::PyDict::new_bound(py);
                globals.set_item("no_update", no_update).unwrap();
                let h: PyObject = py.eval_bound("lambda v: (no_update, '<p>' + v + '</p>')", Some(&globals), None).unwrap().into();
                s.add_callback(strs(&["dd"]), strs(&["mid", "echo"]), Vec::new(), h);
                s.add_callback(strs(&["mid"]), strs(&["out"]), Vec::new(), cb(py, "lambda m: '<p>never</p>'"));
            }
            let session = EventDispatcher::open_session(&state);
            let updates = EventDispatcher::on_event(&state, session, "dd", "x");
            assert_eq!(updates, vec![("echo-wrap".to_string(), "<p>x</p>".to_string())]);
        });
    }

    #[test]
    fn state_values_are_passed_after_inputs_without_triggering() {
        pyo3::prepare_freethreaded_python();
        Python::with_gil(|py| {
            let state = Mutex::new(AppState::new("Test"));
            {
                let mut s = state.lock().unwrap();
                s.add_component("go", String::new(), "", ComponentKind::Text);
                s.add_component("name", String::new(), "Ada", ComponentKind::Text);
                s.set_output("out", String::new());
                s.add_callback(strs(&["go"]), strs(&["out"]), strs(&["name"]), cb(py, "lambda click, name: '<p>' + name + '</p>'"));
            }
            let session = EventDispatcher::open_session(&state);
            assert!(EventDispatcher::on_event(&state, session, "name", "Grace").is_empty());
            let updates = EventDispatcher::on_event(&state, session, "go", "click");
            assert_eq!(updates[0].1, "<p>Grace</p>");
        });
    }
}
