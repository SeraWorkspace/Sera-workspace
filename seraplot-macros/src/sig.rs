use crate::util::DocArgs;
use proc_macro2::TokenStream as TS2;
use quote::quote;
use std::collections::HashMap;
use syn::parse::Parser;

const PORTABLE: &[(&str, &str)] = &[
    ("f32", "float"),
    ("f64", "float"),
    ("i32", "int"),
    ("i64", "int"),
    ("u8", "int"),
    ("u32", "int"),
    ("u64", "int"),
    ("usize", "int"),
    ("bool", "bool"),
    ("&str", "str"),
    ("String", "str"),
    ("&Chart", "chart"),
    ("&crate::Chart", "chart"),
];

fn unwrap<'a>(ty: &'a str, open: &str) -> Option<&'a str> {
    ty.strip_prefix(open)?.strip_suffix('>')
}

pub(crate) fn portable_type(rust: &str) -> String {
    if let Some(inner) = unwrap(rust, "Option<") {
        return format!("{}?", portable_type(inner));
    }

    if let Some(inner) = unwrap(rust, "Vec<") {
        return format!("list[{}]", portable_type(inner));
    }

    PORTABLE
        .iter()
        .find(|(name, _)| *name == rust)
        .map(|(_, portable)| portable.to_string())
        .unwrap_or_else(|| rust.to_string())
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');

    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }

    out.push('"');
    out
}

fn literal_json(lit: &syn::Lit) -> Option<String> {
    match lit {
        syn::Lit::Str(s) => Some(json_string(&s.value())),
        syn::Lit::Float(f) => Some(f.base10_digits().to_string()),
        syn::Lit::Int(i) => Some(i.base10_digits().to_string()),
        syn::Lit::Bool(b) => Some(b.value.to_string()),
        _ => None,
    }
}

pub(crate) fn default_json(expr: &syn::Expr) -> Option<String> {
    match expr {
        syn::Expr::Lit(lit) => literal_json(&lit.lit),
        syn::Expr::Unary(unary) if matches!(unary.op, syn::UnOp::Neg(_)) => {
            default_json(&unary.expr).map(|digits| format!("-{digits}"))
        }
        syn::Expr::Path(path) if path.path.is_ident("None") => Some("null".to_string()),
        syn::Expr::Group(group) => default_json(&group.expr),
        syn::Expr::Paren(paren) => default_json(&paren.expr),
        _ => None,
    }
}

fn sig_defaults(tokens: &TS2) -> HashMap<String, Option<String>> {
    let parser = syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
    let Ok(list) = parser.parse2(tokens.clone()) else {
        return HashMap::new();
    };

    list.into_iter()
        .filter_map(|expr| match expr {
            syn::Expr::Assign(assign) => match *assign.left {
                syn::Expr::Path(path) => path
                    .path
                    .get_ident()
                    .map(|ident| (ident.to_string(), default_json(&assign.right))),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

fn param_type(pt: &syn::PatType) -> String {
    let ty = &pt.ty;

    quote!(#ty).to_string().replace(' ', "")
}

pub(crate) fn method_sig_block(
    method: &syn::ImplItemFn,
    doc_args: &DocArgs,
    reg_name: &str,
    dispatch: bool,
) -> TS2 {
    let sig_tokens: Option<TS2> = method
        .attrs
        .iter()
        .find(|a| a.path().is_ident("sera_sig"))
        .and_then(|a| a.parse_args::<TS2>().ok());

    let defaults = sig_tokens.as_ref().map(sig_defaults).unwrap_or_default();

    let params: Vec<TS2> = method
        .sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            syn::FnArg::Typed(pt) => Some(pt),
            _ => None,
        })
        .filter_map(|pt| match &*pt.pat {
            syn::Pat::Ident(pi) => Some((pi.ident.to_string(), param_type(pt))),
            _ => None,
        })
        .map(|(name, rust_ty)| {
            let portable = portable_type(&rust_ty);

            let default = match defaults.get(&name) {
                Some(Some(json)) => quote!(Some(#json)),
                _ => quote!(None),
            };

            let required = !defaults.contains_key(&name);

            quote! {
                crate::bindings::method_registry::MethodParam(#name, #portable, #default, #required)
            }
        })
        .collect();

    let aliases: Vec<&str> = doc_args.aliases.iter().map(String::as_str).collect();

    quote! {
        inventory::submit! {
            crate::bindings::method_registry::MethodSig {
                name: #reg_name,
                aliases: &[#(#aliases),*],
                params: &[#(#params),*],
                dispatch: #dispatch,
            }
        }
    }
}
