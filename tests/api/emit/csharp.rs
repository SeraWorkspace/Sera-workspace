use std::collections::BTreeSet;

use seraplot::bindings::api_manifest::ApiManifest;

use crate::portable::{
    camel, dispatched, families, pascal, quoted, Method, Param, Portable, Wrapped,
};
use crate::Emitter;

const KEYWORDS: &[&str] = &[
    "abstract",
    "as",
    "base",
    "bool",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "checked",
    "class",
    "const",
    "continue",
    "decimal",
    "default",
    "delegate",
    "do",
    "double",
    "else",
    "enum",
    "event",
    "explicit",
    "extern",
    "false",
    "finally",
    "fixed",
    "float",
    "for",
    "foreach",
    "goto",
    "if",
    "implicit",
    "in",
    "int",
    "interface",
    "internal",
    "is",
    "lock",
    "long",
    "namespace",
    "new",
    "null",
    "object",
    "operator",
    "out",
    "override",
    "params",
    "private",
    "protected",
    "public",
    "readonly",
    "ref",
    "return",
    "sbyte",
    "sealed",
    "short",
    "sizeof",
    "stackalloc",
    "static",
    "string",
    "struct",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "uint",
    "ulong",
    "unchecked",
    "unsafe",
    "ushort",
    "using",
    "virtual",
    "void",
    "volatile",
    "while",
];

const MEMBERS: &[&str] = &[
    "Html",
    "Save",
    "ToString",
    "Call",
    "ToSvg",
    "Dispose",
    "Equals",
    "GetHashCode",
    "GetType",
    "Finalize",
    "MemberwiseClone",
    "Record",
    "StopRecord",
    "Push",
    "PushVector",
    "ExportStandalone",
    "ExportGif",
    "GifFrameCount",
    "GifPreviewFrame",
    "ExportVideo",
    "Chart",
];

const HEADER: &str = "#nullable enable
using System.Text.Json;
using System.Text.Json.Nodes;

namespace SeraPlot
{
    public sealed partial class Chart
    {
        private static void Put<T>(JsonObject args, string key, T value)
        {
            if (value is null) return;
            args[key] = JsonSerializer.SerializeToNode(value);
        }

        private Chart Apply(string name, JsonObject args) => Call(name, args.ToJsonString());
";

const CHARTS_HEAD: &str = "    }

    public static class Charts
    {
        private static Chart Build(string name, object? args) =>
            Api.Call(name, args is null ? \"{}\" : JsonSerializer.Serialize(args));
";

const FOOTER: &str = "    }
}
";

fn type_of(ty: &Portable) -> Option<String> {
    let base = match ty.inner() {
        Portable::Float => "double".to_string(),
        Portable::Int => "long".to_string(),
        Portable::Bool => "bool".to_string(),
        Portable::Str => "string".to_string(),
        Portable::List(inner) => format!("{}[]", type_of(inner)?),
        Portable::Other(name) if name == "chart" => "Chart".to_string(),
        _ => return None,
    };

    Some(base)
}

fn word(name: &str) -> String {
    let name = camel(name);

    if KEYWORDS.contains(&name.as_str()) {
        format!("@{name}")
    } else {
        name
    }
}

fn param(param: &Param) -> Option<String> {
    let ty = type_of(&param.ty)?;
    let nullable = param.optional() || param.ty.is_optional();
    let mark = if nullable { "?" } else { "" };
    let default = if param.optional() { " = null" } else { "" };

    Some(format!("{ty}{mark} {}{default}", word(param.name())))
}

fn value(param: &Param) -> String {
    match param.ty.inner() {
        Portable::Other(name) if name == "chart" => format!("{}?.Html", word(param.name())),
        _ => word(param.name()),
    }
}

fn method(name: &str, method: &Method) -> Option<String> {
    let params: Vec<String> = method.params.iter().map(param).collect::<Option<_>>()?;

    let signature = Wrapped {
        indent: "        ",
        head: format!("public Chart {name}("),
        items: params,
        tail: ")".to_string(),
        trailing: false,
    };

    let mut lines = vec![
        String::new(),
        signature.render(),
        "        {".to_string(),
        "            var args = new JsonObject();".to_string(),
    ];

    lines.extend(
        method
            .params
            .iter()
            .map(|p| format!("            Put(args, {}, {});", quoted(p.name()), value(p))),
    );

    lines.push(format!(
        "            return Apply({}, args);",
        quoted(method.name)
    ));
    lines.push("        }".to_string());

    Some(lines.join("\n") + "\n")
}

fn factory(name: &str) -> String {
    format!(
        "\n        public static Chart {}(object? args = null) => Build({}, args);\n",
        pascal(name),
        quoted(name),
    )
}

fn render(manifest: &ApiManifest) -> String {
    let mut out = String::from(HEADER);
    let mut seen: BTreeSet<String> = MEMBERS.iter().map(|m| m.to_string()).collect();

    for item in dispatched(manifest) {
        let name = pascal(item.name);

        if seen.insert(name.clone()) {
            out.push_str(&method(&name, &item).unwrap_or_default());
        }
    }

    out.push_str(CHARTS_HEAD);

    let mut factories: BTreeSet<String> = BTreeSet::from(["Build".to_string()]);

    for (name, _) in families(manifest) {
        if factories.insert(pascal(name)) {
            out.push_str(&factory(name));
        }
    }

    out.push_str(FOOTER);
    out
}

inventory::submit! { Emitter("v2/csharp/SeraPlot/Chart.Methods.g.cs", render) }
