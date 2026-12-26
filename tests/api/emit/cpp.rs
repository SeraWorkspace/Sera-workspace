use std::collections::BTreeSet;

use seraplot::bindings::api_manifest::ApiManifest;

use crate::portable::{camel, dispatched, escape, quoted, Method, Param, Portable, Wrapped};
use crate::Emitter;

const KEYWORDS: &[&str] = &[
    "alignas",
    "alignof",
    "and",
    "asm",
    "auto",
    "bool",
    "break",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "delete",
    "do",
    "double",
    "else",
    "enum",
    "explicit",
    "export",
    "extern",
    "false",
    "float",
    "for",
    "friend",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "mutable",
    "namespace",
    "new",
    "noexcept",
    "not",
    "operator",
    "or",
    "private",
    "protected",
    "public",
    "register",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "struct",
    "switch",
    "template",
    "this",
    "throw",
    "true",
    "try",
    "typedef",
    "typename",
    "union",
    "unsigned",
    "using",
    "virtual",
    "void",
    "volatile",
    "while",
    "xor",
];

const MEMBERS: &[&str] = &["html", "save", "call", "toSvg", "self", "release"];

const HEADER: &str = r#"#pragma once
#include <charconv>
#include <optional>
#include <string>
#include <vector>

namespace seraplot {
namespace detail {

class JsonArgs {
public:
    void number(const char* key, double value) {
        char buf[32];
        auto end = std::to_chars(buf, buf + sizeof(buf), value).ptr;
        raw(key, std::string(buf, end));
    }

    void integer(const char* key, long long value) { raw(key, std::to_string(value)); }

    void boolean(const char* key, bool value) { raw(key, value ? "true" : "false"); }

    void text(const char* key, const std::string& value) { raw(key, quote(value)); }

    template <class C>
    void chart(const char* key, C& value) { raw(key, quote(value.html())); }

    template <class T>
    void list(const char* key, const std::vector<T>& values) {
        std::string out = "[";
        for (size_t i = 0; i < values.size(); ++i) {
            if (i) out += ",";
            out += item(values[i]);
        }
        raw(key, out + "]");
    }

    std::string str() const { return "{" + body_ + "}"; }

private:
    std::string body_;

    void raw(const char* key, const std::string& json) {
        if (!body_.empty()) body_ += ",";
        body_ += quote(key) + ":" + json;
    }

    static std::string item(double value) {
        char buf[32];
        auto end = std::to_chars(buf, buf + sizeof(buf), value).ptr;
        return std::string(buf, end);
    }

    static std::string item(long long value) { return std::to_string(value); }

    static std::string item(const std::string& value) { return quote(value); }

    template <class T>
    static std::string item(const std::vector<T>& values) {
        std::string out = "[";
        for (size_t i = 0; i < values.size(); ++i) {
            if (i) out += ",";
            out += item(values[i]);
        }
        return out + "]";
    }

    static std::string quote(const std::string& value) {
        std::string out = "\"";
        for (char c : value) {
            switch (c) {
                case '"': out += "\\\""; break;
                case '\\': out += "\\\\"; break;
                case '\n': out += "\\n"; break;
                case '\r': out += "\\r"; break;
                case '\t': out += "\\t"; break;
                default: out += c;
            }
        }
        return out + "\"";
    }
};

}

template <class Self>
class ChartMethods {
public:
"#;

const FOOTER: &str = "
private:
    Self& self() { return static_cast<Self&>(*this); }
};

}
";

fn type_of(ty: &Portable) -> Option<(String, &'static str)> {
    let pair = match ty.inner() {
        Portable::Float => ("double".to_string(), "number"),
        Portable::Int => ("long long".to_string(), "integer"),
        Portable::Bool => ("bool".to_string(), "boolean"),
        Portable::Str => ("std::string".to_string(), "text"),
        Portable::List(inner) => match inner.as_ref() {
            Portable::Float => ("std::vector<double>".to_string(), "list"),
            Portable::Int => ("std::vector<long long>".to_string(), "list"),
            Portable::Str => ("std::vector<std::string>".to_string(), "list"),
            Portable::List(row) if row.as_ref() == &Portable::Float => {
                ("std::vector<std::vector<double>>".to_string(), "list")
            }
            _ => return None,
        },
        Portable::Other(name) if name == "chart" => ("Self".to_string(), "chart"),
        _ => return None,
    };

    Some(pair)
}

fn word(name: &str) -> String {
    escape(camel(name), KEYWORDS)
}

fn param(param: &Param) -> Option<String> {
    let (ty, _) = type_of(&param.ty)?;
    let name = word(param.name());

    let decl = match (param.optional() || param.ty.is_optional(), param.optional()) {
        (true, true) => format!("std::optional<{ty}> {name} = std::nullopt"),
        (true, false) => format!("std::optional<{ty}> {name}"),
        (false, _) if ty == "Self" => format!("Self& {name}"),
        (false, _) if ty.starts_with("std::") => format!("const {ty}& {name}"),
        (false, _) => format!("{ty} {name}"),
    };

    Some(decl)
}

fn put(param: &Param) -> Option<String> {
    let (_, writer) = type_of(&param.ty)?;
    let key = quoted(param.name());
    let name = word(param.name());

    let line = if param.optional() || param.ty.is_optional() {
        format!("        if ({name}) args.{writer}({key}, *{name});")
    } else {
        format!("        args.{writer}({key}, {name});")
    };

    Some(line)
}

fn method(name: &str, method: &Method) -> Option<String> {
    let params: Vec<String> = method.params.iter().map(param).collect::<Option<_>>()?;
    let puts: Vec<String> = method.params.iter().map(put).collect::<Option<_>>()?;

    let signature = Wrapped {
        indent: "    ",
        head: format!("Self& {name}("),
        items: params,
        tail: ") {".to_string(),
        trailing: false,
    };

    let mut lines = vec![
        String::new(),
        signature.render(),
        "        detail::JsonArgs args;".to_string(),
    ];

    lines.extend(puts);
    lines.push(format!(
        "        return self().call({}, args.str());",
        quoted(method.name)
    ));
    lines.push("    }".to_string());

    Some(lines.join("\n") + "\n")
}

fn render(manifest: &ApiManifest) -> String {
    let mut out = String::from(HEADER);
    let mut seen: BTreeSet<String> = MEMBERS.iter().map(|m| m.to_string()).collect();

    for item in dispatched(manifest) {
        let name = word(item.name);

        if seen.insert(name.clone()) {
            out.push_str(&method(&name, &item).unwrap_or_default());
        }
    }

    out.push_str(FOOTER);
    out
}

inventory::submit! { Emitter("v2/cpp/include/chart_methods.g.hpp", render) }
