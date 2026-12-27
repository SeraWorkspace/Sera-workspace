use super::family::{family_of, Family};
use crate::core::fault::{Fault, Kind};
use serde_json::{Map, Value};
use std::borrow::Cow;

pub struct Arg<'a> {
    pub name: &'a str,
    pub value: Cow<'a, Value>,
    len: Option<usize>,
}

impl<'a> Arg<'a> {
    pub fn new(name: &'a str, value: &'a Value) -> Self {
        Self {
            name,
            value: Cow::Borrowed(value),
            len: value.as_array().map(Vec::len),
        }
    }

    pub fn sampled(name: &'a str, sample: Value, len: usize) -> Self {
        Self {
            name,
            value: Cow::Owned(sample),
            len: Some(len),
        }
    }

    pub fn owned(name: &'a str, value: Value) -> Self {
        Self {
            name,
            len: value.as_array().map(Vec::len),
            value: Cow::Owned(value),
        }
    }

    pub fn is_given(&self) -> bool {
        !self.value.is_null()
    }

    pub fn len(&self) -> Option<usize> {
        self.len
    }
}

pub struct Call<'a> {
    pub builder: &'a str,
    pub function: &'a str,
    pub family: Option<&'static Family>,
    pub args: Vec<Arg<'a>>,
}

impl<'a> Call<'a> {
    pub fn new(builder: &'a str, args: Vec<Arg<'a>>) -> Self {
        Self {
            builder,
            function: builder.strip_prefix("build_").unwrap_or(builder),
            family: family_of(builder),
            args,
        }
    }

    pub fn from_payload(builder: &'a str, payload: &'a Map<String, Value>) -> Self {
        let args = payload
            .iter()
            .map(|(name, value)| Arg::new(name, value))
            .collect();

        Self::new(builder, args)
    }

    pub fn given(&self) -> impl Iterator<Item = &Arg<'a>> {
        self.args.iter().filter(|arg| arg.is_given())
    }

    pub fn arg(&self, name: &str) -> Option<&Arg<'a>> {
        self.given().find(|arg| arg.name == name)
    }

    pub fn count(&self, name: &str) -> Option<usize> {
        self.arg(name)?.len()
    }

    pub fn text(&self, name: &str) -> Option<&str> {
        self.arg(name)?
            .value
            .as_str()
            .filter(|text| !text.is_empty())
    }

    pub fn name(&self) -> &str {
        self.family.map_or(self.function, |family| &family.name)
    }

    pub fn is_family(&self, names: &[&str]) -> bool {
        names.contains(&self.name())
    }

    pub fn variant(&self) -> Option<&str> {
        let family = self.family?;

        match self.text("variant") {
            Some(variant) => Some(family.canonical(variant).unwrap_or(variant)),
            None => Some(family.default.as_str()).filter(|default| !default.is_empty()),
        }
    }

    pub fn fault(&self, kind: &'static Kind, problem: String) -> Fault {
        Fault::new(kind, self.name(), problem).on(self.text("variant"))
    }

    pub fn remark(&self, text: &str) -> String {
        match self.text("variant") {
            Some(variant) => format!("{}(variant={variant:?}): {text}", self.name()),
            None => format!("{}(): {text}", self.name()),
        }
    }

    pub fn columns(&self) -> String {
        let columns: Vec<String> = self
            .given()
            .filter_map(|arg| Some(format!("{} ({} items)", arg.name, arg.len()?)))
            .collect();

        match columns.is_empty() {
            true => "no list of data".to_string(),
            false => columns.join(", "),
        }
    }
}
