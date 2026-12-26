use std::collections::BTreeSet;

use seraplot::bindings::api_manifest::ApiManifest;

use crate::portable::{
    camel, dispatched, escape, families, quoted, Method, Param, Portable, Wrapped,
};
use crate::Emitter;

const RESERVED: &[&str] = &[
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "new",
    "null",
    "return",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
    "let",
    "static",
];

const MEMBERS: &[&str] = &["html", "call", "toSvg", "save", "toString", "constructor"];

const HEADER: &str = "export * from './pkg/seraplot';

export interface ChartArgs<V extends string = string> {
  title?: string;
  variant?: V;
  [key: string]: unknown;
}
";

const CLASS_HEAD: &str = "
export declare class Chart {
  html: string;
  constructor(html: string);
  call(name: string, argsJson?: string): Chart;
  toSvg(): string;
  save(path: string): Chart;
  toString(): string;
";

const FOOTER: &str = "}

export declare function call(name: ChartFamily | string, json: string): Chart;

export declare const charts: {
  [F in ChartFamily]: (args?: ChartArgs<ChartVariants[F]>) => Chart;
};
";

fn type_of(ty: &Portable) -> String {
    match ty {
        Portable::Float | Portable::Int => "number".to_string(),
        Portable::Bool => "boolean".to_string(),
        Portable::Str => "string".to_string(),
        Portable::List(inner) => format!("{}[]", type_of(inner)),
        Portable::Optional(inner) => format!("{} | null", type_of(inner)),
        Portable::Other(name) if name == "chart" => "Chart | string".to_string(),
        Portable::Other(_) => "unknown".to_string(),
    }
}

fn param(param: &Param) -> String {
    let name = escape(param.name().to_string(), RESERVED);
    let mark = if param.optional() { "?" } else { "" };

    format!("{name}{mark}: {}", type_of(&param.ty))
}

fn declaration(name: &str, method: &Method) -> String {
    let signature = Wrapped {
        indent: "  ",
        head: format!("{name}("),
        items: method.params.iter().map(param).collect(),
        tail: "): Chart;".to_string(),
        trailing: false,
    };

    signature.render() + "\n"
}

fn variants_entry(name: &str, variants: &[&str]) -> String {
    if variants.is_empty() {
        return format!("  {}: string;\n", quoted(name));
    }

    let union: Vec<String> = variants.iter().map(|v| quoted(v)).collect();
    let line = format!("  {}: {};", quoted(name), union.join(" | "));

    if line.chars().count() <= 100 {
        return line + "\n";
    }

    let mut lines = vec![format!("  {}:", quoted(name))];
    lines.extend(variants.iter().map(|v| format!("    | {}", quoted(v))));

    lines.join("\n") + ";\n"
}

fn render(manifest: &ApiManifest) -> String {
    let families = families(manifest);
    let mut out = String::from(HEADER);

    out.push_str("\nexport type ChartFamily =\n");

    for (name, _) in &families {
        out.push_str(&format!("  | {}\n", quoted(name)));
    }

    out.push_str("  ;\n\nexport interface ChartVariants {\n");

    for (name, variants) in &families {
        out.push_str(&variants_entry(name, variants));
    }

    out.push('}');
    out.push('\n');
    out.push_str(CLASS_HEAD);

    let mut seen: BTreeSet<String> = MEMBERS.iter().map(|m| m.to_string()).collect();

    for method in dispatched(manifest) {
        for name in [camel(method.name), method.name.to_string()] {
            if seen.insert(name.clone()) {
                out.push_str(&declaration(&name, &method));
            }
        }
    }

    out.push_str(FOOTER);
    out
}

inventory::submit! { Emitter("v2/npm/index.d.ts", render) }
