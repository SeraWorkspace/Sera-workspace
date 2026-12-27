mod attempt;
mod kind;
mod panic;
mod similar;
#[cfg(test)]
mod tests;

pub use kind::*;
pub use panic::{guard, Panic};
pub use similar::{closest, listing};

use serde::Serialize;
use std::fmt;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Fault {
    pub code: &'static str,
    pub class: &'static str,
    pub function: String,
    pub variant: Option<String>,
    pub argument: Option<String>,
    pub problem: String,
    pub received: String,
    pub expected: String,
    pub fix: String,
    pub choices: Vec<String>,
}

impl Fault {
    pub fn new(kind: &'static Kind, function: &str, problem: String) -> Self {
        Self {
            code: kind.code(),
            class: kind.class(),
            function: function.to_string(),
            problem,
            ..Self::default()
        }
    }

    pub fn on(self, variant: Option<&str>) -> Self {
        Self {
            variant: variant.map(str::to_string),
            ..self
        }
    }

    pub fn derives_from(&self, base: &str) -> bool {
        kinds()
            .iter()
            .any(|kind| kind.code() == self.code && kind.bases().contains(&base))
    }

    pub fn argument(self, name: &str) -> Self {
        Self {
            argument: Some(name.to_string()),
            ..self
        }
    }

    pub fn received(self, received: impl Into<String>) -> Self {
        Self {
            received: received.into(),
            ..self
        }
    }

    pub fn expected(self, expected: impl Into<String>) -> Self {
        Self {
            expected: expected.into(),
            ..self
        }
    }

    pub fn fix(self, fix: impl Into<String>) -> Self {
        Self {
            fix: fix.into(),
            ..self
        }
    }

    pub fn choices<T: Into<String>>(self, choices: impl IntoIterator<Item = T>) -> Self {
        Self {
            choices: choices.into_iter().map(Into::into).collect(),
            ..self
        }
    }

    fn title(&self) -> String {
        match &self.variant {
            Some(variant) => format!("{}(variant={variant:?})", self.function),
            None => format!("{}()", self.function),
        }
    }

    fn lines(&self) -> impl Iterator<Item = (&'static str, &String)> {
        [
            ("received", &self.received),
            ("expected", &self.expected),
            ("fix", &self.fix),
        ]
        .into_iter()
        .filter(|(_, text)| !text.is_empty())
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}: {}", self.title(), self.problem)?;

        for (name, text) in self.lines() {
            write!(out, "\n  {name}: {text}")?;
        }

        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Faults(Vec<Fault>);

impl Faults {
    pub fn collect(faults: Vec<Fault>) -> Result<(), Self> {
        if faults.is_empty() {
            Ok(())
        } else {
            Err(Self(faults))
        }
    }

    pub fn first(&self) -> &Fault {
        &self.0[0]
    }

    pub fn iter(&self) -> impl Iterator<Item = &Fault> {
        self.0.iter()
    }

    pub fn to_json(&self) -> serde_json::Value {
        let mut value = serde_json::to_value(self.first()).unwrap_or_default();

        value["message"] = self.to_string().into();
        value["others"] = serde_json::to_value(&self.0[1..]).unwrap_or_default();
        value
    }
}

impl From<Fault> for Faults {
    fn from(fault: Fault) -> Self {
        Self(vec![fault])
    }
}

impl fmt::Display for Faults {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let messages: Vec<String> = self.0.iter().map(Fault::to_string).collect();

        out.write_str(&messages.join("\n"))
    }
}

impl std::error::Error for Fault {}

impl std::error::Error for Faults {}
