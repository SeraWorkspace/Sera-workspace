use std::collections::BTreeSet;

use seraplot::bindings::api_manifest::ApiManifest;

use crate::portable::{
    camel, dispatched, escape, families, quoted, Method, Param, Portable, Wrapped,
};
use crate::Emitter;

const KEYWORDS: &[&str] = &[
    "abstract",
    "assert",
    "boolean",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "final",
    "finally",
    "float",
    "for",
    "goto",
    "if",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "native",
    "new",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "short",
    "static",
    "strictfp",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "try",
    "void",
    "volatile",
    "while",
    "true",
    "false",
    "null",
    "var",
    "record",
];

const MEMBERS: &[&str] = &[
    "getHtml",
    "save",
    "toString",
    "call",
    "toSvg",
    "close",
    "record",
    "stopRecord",
    "push",
    "pushVector",
    "exportStandalone",
    "exportGif",
    "gifFrameCount",
    "gifPreviewFrame",
    "exportVideo",
    "equals",
    "hashCode",
    "getClass",
    "notify",
    "notifyAll",
    "wait",
    "finalize",
    "clone",
    "dispatch",
];

const HEADER: &str = "package io.github.feur25.seraplot;

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public abstract class ChartMethods {

    protected abstract Chart dispatch(String name, Map<String, Object> args);

    private static Map<String, Object> args() {
        return new LinkedHashMap<>();
    }

    private static Map<String, Object> put(Map<String, Object> args, String key, Object value) {
        if (value != null) args.put(key, value);
        return args;
    }
";

const CHARTS_HEADER: &str = "package io.github.feur25.seraplot;

import java.util.Map;

public final class Charts {

    private Charts() {
    }
";

fn type_of(ty: &Portable, boxed: bool) -> Option<String> {
    let name = match (ty.inner(), boxed || ty.is_optional()) {
        (Portable::Float, false) => "double",
        (Portable::Float, true) => "Double",
        (Portable::Int, false) => "int",
        (Portable::Int, true) => "Integer",
        (Portable::Bool, false) => "boolean",
        (Portable::Bool, true) => "Boolean",
        (Portable::Str, _) => "String",
        (Portable::List(inner), _) => match inner.as_ref() {
            Portable::Float => "double[]",
            Portable::Int => "int[]",
            Portable::Str => "List<String>",
            Portable::List(row) if row.as_ref() == &Portable::Float => "double[][]",
            _ => return None,
        },
        (Portable::Other(name), _) if name == "chart" => "Chart",
        _ => return None,
    };

    Some(name.to_string())
}

fn word(name: &str) -> String {
    escape(camel(name), KEYWORDS)
}

fn param(param: &Param) -> Option<String> {
    let ty = type_of(&param.ty, param.optional())?;

    Some(format!("{ty} {}", word(param.name())))
}

fn value(param: &Param) -> String {
    let name = word(param.name());

    match param.ty.inner() {
        Portable::Other(kind) if kind == "chart" => {
            format!("{name} == null ? null : {name}.getHtml()")
        }
        _ => name,
    }
}

fn overload(name: &str, method: &Method, arity: usize) -> Option<String> {
    let given = &method.params[..arity];
    let params: Vec<String> = given.iter().map(param).collect::<Option<_>>()?;

    let signature = Wrapped {
        indent: "    ",
        head: format!("public Chart {name}("),
        items: params,
        tail: ") {".to_string(),
        trailing: false,
    };

    let mut lines = vec![
        String::new(),
        signature.render(),
        "        Map<String, Object> args = args();".to_string(),
    ];

    lines.extend(
        given
            .iter()
            .map(|p| format!("        put(args, {}, {});", quoted(p.name()), value(p))),
    );

    lines.push(format!(
        "        return dispatch({}, args);",
        quoted(method.name)
    ));
    lines.push("    }".to_string());

    Some(lines.join("\n") + "\n")
}

fn method(name: &str, method: &Method) -> String {
    (method.required()..=method.params.len())
        .filter_map(|arity| overload(name, method, arity))
        .collect()
}

fn methods(manifest: &ApiManifest) -> String {
    let mut out = String::from(HEADER);
    let mut seen: BTreeSet<String> = MEMBERS.iter().map(|m| m.to_string()).collect();

    for item in dispatched(manifest) {
        let name = word(item.name);

        if seen.insert(name.clone()) {
            out.push_str(&method(&name, &item));
        }
    }

    out.push_str("}\n");
    out
}

fn factory(name: &str) -> String {
    let java = word(name);
    let key = quoted(name);

    let lines = [
        String::new(),
        format!("    public static Chart {java}(String json) {{"),
        format!("        return Api.call({key}, json);"),
        "    }".to_string(),
        String::new(),
        format!("    public static Chart {java}(Map<String, Object> args) {{"),
        format!("        return Api.call({key}, Json.serialize(args));"),
        "    }".to_string(),
    ];

    lines.join("\n") + "\n"
}

fn charts(manifest: &ApiManifest) -> String {
    let mut out = String::from(CHARTS_HEADER);
    let mut seen = BTreeSet::new();

    for (name, _) in families(manifest) {
        if seen.insert(word(name)) {
            out.push_str(&factory(name));
        }
    }

    out.push_str("}\n");
    out
}

macro_rules! java_file {
    ($name:literal) => {
        concat!("v2/java/src/main/java/io/github/feur25/seraplot/", $name)
    };
}

inventory::submit! { Emitter(java_file!("ChartMethods.java"), methods) }
inventory::submit! { Emitter(java_file!("Charts.java"), charts) }
