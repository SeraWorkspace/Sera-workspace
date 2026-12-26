use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde_json::Value;

const DATA: &str = "DATA";
const NAME_LENGTH: usize = 40;

pub type Code = BTreeMap<String, BTreeSet<String>>;

#[derive(Debug, Default)]
pub struct Script {
    pub code: String,
    pub settings: String,
    pub data: String,
    pub numbers: usize,
}

fn pattern(cell: &'static OnceLock<regex::Regex>, source: &str) -> &'static regex::Regex {
    cell.get_or_init(|| regex::Regex::new(source).expect("embedded code pattern"))
}

fn literal_start() -> &'static regex::Regex {
    static LITERAL: OnceLock<regex::Regex> = OnceLock::new();

    pattern(&LITERAL, r#"=\s*([\[{]\s*["\[{\d-])"#)
}

fn chart_settings() -> &'static regex::Regex {
    static SETTINGS: OnceLock<regex::Regex> = OnceLock::new();

    pattern(&SETTINGS, r"^\s*\(function\(\)\{var \w+=-?\d[^\n]*\n")
}

fn named_function() -> &'static regex::Regex {
    static FUNCTION: OnceLock<regex::Regex> = OnceLock::new();

    pattern(&FUNCTION, r"\bfunction (\w+)\(")
}

fn numbers(value: &Value) -> usize {
    match value {
        Value::Number(_) => 1,
        Value::Array(items) => items.iter().map(numbers).sum(),
        Value::Object(fields) => fields.values().map(numbers).sum(),
        _ => 0,
    }
}

fn literal(text: &str) -> Option<(Value, usize)> {
    let mut stream = serde_json::Deserializer::from_str(text).into_iter::<Value>();
    let value = stream.next()?.ok()?;

    Some((value, stream.byte_offset()))
}

impl Script {
    pub fn new(body: &str) -> Script {
        let mut script = Script::default();
        let mut code = String::with_capacity(body.len());
        let mut at = 0;

        while let Some(found) = literal_start().captures_at(body, at) {
            let start = found.get(1).map_or(body.len(), |m| m.start());

            code.push_str(&body[at..start]);

            match literal(&body[start..]) {
                Some((value, length)) => {
                    script.numbers += numbers(&value);
                    script.data.push_str(&body[start..start + length]);
                    code.push_str(DATA);
                    at = start + length;
                }
                None => {
                    code.push_str(&body[start..start + 1]);
                    at = start + 1;
                }
            }
        }

        code.push_str(&body[at..]);

        let split = chart_settings().find(&code).map_or(0, |m| m.end());

        script.settings = code[..split].to_string();
        script.code = code[split..].to_string();
        script
    }
}

fn label(kind: &str, text: &str) -> String {
    let readable: String = text
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || "._#-".contains(c) { c } else { ' ' })
        .collect();

    let words: Vec<&str> = readable.split_whitespace().collect();
    let short: String = words.join(" ").chars().take(NAME_LENGTH).collect();

    format!("{kind} `{}`", short.trim())
}

pub fn parts(kind: &str, text: &str) -> Vec<(String, String)> {
    let text = text.trim();

    if text.is_empty() {
        return Vec::new();
    }

    let head = named_function().find(text).map_or(text, |m| &text[..m.start()]);
    let block = label(kind, if head.trim().is_empty() { text } else { head });

    let starts: Vec<(usize, String)> = named_function()
        .captures_iter(text)
        .filter_map(|found| {
            let name = found.get(1)?.as_str();

            Some((found.get(0)?.start(), format!("{block} function {name}")))
        })
        .collect();

    let ends = starts.iter().skip(1).map(|(at, _)| *at).chain([text.len()]);

    let functions = starts
        .iter()
        .zip(ends)
        .map(|((start, name), end)| (name.clone(), text[*start..end].to_string()));

    let opening = (!head.trim().is_empty()).then(|| (block.clone(), head.to_string()));

    opening.into_iter().chain(functions).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_data_is_taken_out_of_the_shared_code() {
        let a = Script::new("var data=[{\"t\":\"Paris\",\"v\":3}];draw(data)");
        let b = Script::new("var data=[{\"t\":\"Rome\",\"v\":4},{\"t\":\"Oslo\",\"v\":5}];draw(data)");

        assert_eq!(a.code, "var data=DATA;draw(data)");
        assert_eq!(a.code, b.code);
        assert_ne!(a.data, b.data);
        assert_eq!((a.numbers, b.numbers), (1, 2));
    }

    #[test]
    fn an_index_or_a_call_argument_stays_in_the_code() {
        let script = Script::new("x=a[0];ctx.setLineDash([5,3]);y={};");

        assert_eq!(script.code, "x=a[0];ctx.setLineDash([5,3]);y={};");
        assert!(script.data.is_empty());
    }

    #[test]
    fn the_first_line_of_a_scene_holds_the_settings_of_the_chart() {
        let script = Script::new("(function(){var W=900,H=560,X=[1,2];\nvar N=X.length;\nfoo();})()");

        assert_eq!(script.settings, "(function(){var W=900,H=560,X=DATA;\n");
        assert_eq!(script.code, "var N=X.length;\nfoo();})()");
    }

    #[test]
    fn code_is_split_into_its_named_functions() {
        let names: Vec<String> = parts("script", "var a=1;function one(){}function two(){}")
            .into_iter()
            .map(|(name, _)| name)
            .collect();

        assert_eq!(
            names,
            [
                "script `var a 1`",
                "script `var a 1` function one",
                "script `var a 1` function two",
            ]
        );
    }
}
