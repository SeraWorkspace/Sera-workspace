use proc_macro::TokenStream;
use proc_macro2::TokenStream as TS2;
use quote::{quote, ToTokens};
use syn::{
    parse::{Parse, ParseStream},
    FnArg, Ident, ItemFn, LitStr, Pat, ReturnType, Token, Type,
};

pub enum Probe {
    Call(syn::Expr),
    Builder(Option<LitStr>),
    Variant,
    Phase(Ident),
    Binding(LitStr),
}

impl Parse for Probe {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let kind: Ident = input.parse()?;
        let assigned = input.peek(Token![=]);
        if assigned {
            input.parse::<Token![=]>()?;
        }
        match (kind.to_string().as_str(), assigned) {
            ("call", true) => Ok(Probe::Call(input.parse()?)),
            ("builder", true) => Ok(Probe::Builder(Some(input.parse()?))),
            ("builder", false) => Ok(Probe::Builder(None)),
            ("variant", false) => Ok(Probe::Variant),
            ("phase", true) => Ok(Probe::Phase(input.parse()?)),
            ("binding", true) => Ok(Probe::Binding(input.parse()?)),
            _ => Err(syn::Error::new(
                kind.span(),
                concat!(
                    "expected `call = <expr>`, `builder`, `builder = \"name\"`, `variant`, ",
                    "`phase = <Phase>` or `binding = \"ffi\"`"
                ),
            )),
        }
    }
}

#[derive(Default)]
struct MethodCase {
    on: Vec<LitStr>,
    shows: String,
    args: String,
}

impl Parse for MethodCase {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut case = MethodCase::default();

        while !input.is_empty() {
            let key: Ident = input.parse()?;

            input.parse::<Token![=]>()?;

            let value: LitStr = input.parse()?;

            match key.to_string().as_str() {
                "on" => case.on.push(value),
                "shows" => case.shows = value.value(),
                "args" => case.args = value.value(),
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        "expected `on = \"trait\"`, `shows = \"effect\"` or `args = \"json\"`",
                    ))
                }
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(case)
    }
}

pub fn take_method_case(attrs: &mut Vec<syn::Attribute>, name: &str) -> TS2 {
    let Some(at) = attrs.iter().position(|a| a.path().is_ident("sera_audit")) else {
        return TS2::new();
    };

    match attrs.remove(at).parse_args::<MethodCase>() {
        Err(e) => e.to_compile_error(),
        Ok(MethodCase { on, shows, args }) => quote! {
            #[cfg(feature = "audit")]
            inventory::submit! {
                crate::core::audit::methods::MethodCase {
                    name: #name,
                    on: &[#(#on),*],
                    shows: #shows,
                    args: #args,
                }
            }
        },
    }
}

fn str_params(func: &ItemFn) -> Vec<Ident> {
    func.sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            FnArg::Typed(pt) => match (&*pt.pat, &*pt.ty) {
                (Pat::Ident(pi), Type::Reference(r)) if r.elem.to_token_stream().to_string() == "str" => {
                    Some(pi.ident.clone())
                }
                _ => None,
            },
            FnArg::Receiver(_) => None,
        })
        .collect()
}

fn str_input(func: &ItemFn) -> TS2 {
    let params = str_params(func);
    let payload = params
        .iter()
        .find(|ident| *ident == "json" || *ident == "input")
        .or(params.first());

    match payload {
        Some(ident) => quote!(#ident),
        None => quote!(""),
    }
}

fn returns_string(func: &ItemFn) -> bool {
    match &func.sig.output {
        ReturnType::Type(_, ty) => ty.to_token_stream().to_string() == "String",
        ReturnType::Default => false,
    }
}

fn opener(probe: &Probe, func: &ItemFn) -> TS2 {
    let input = str_input(func);
    let fn_name = func.sig.ident.to_string();
    match probe {
        Probe::Call(name) => quote!(crate::core::audit::Probe::call(#name, #input)),
        Probe::Builder(Some(name)) => quote!(crate::core::audit::Probe::builder(#name, #input)),
        Probe::Builder(None) => quote!(crate::core::audit::Probe::builder(#fn_name, #input)),
        Probe::Variant => quote!(crate::core::audit::Probe::variant(file!(), #fn_name)),
        Probe::Phase(phase) => quote!(crate::core::audit::Probe::phase(crate::core::audit::Phase::#phase)),
        Probe::Binding(kind) => quote!(crate::core::audit::Probe::binding(#kind, #input)),
    }
}

pub fn sera_audit_fn(attr: TokenStream, item: TokenStream) -> TokenStream {
    let probe = match syn::parse::<Probe>(attr) {
        Ok(p) => p,
        Err(e) => return e.to_compile_error().into(),
    };
    let Ok(func) = syn::parse::<ItemFn>(item.clone()) else {
        return item;
    };
    let open = opener(&probe, &func);
    let ItemFn { attrs, vis, sig, block } = &func;
    let body = if returns_string(&func) {
        quote!({
            let __sp_audit = #open;
            __sp_audit.close((|| -> String #block)())
        })
    } else {
        quote!({
            let __sp_audit = #open;
            #block
        })
    };
    TokenStream::from(quote! {
        #(#attrs)*
        #vis #sig #body
    })
}

pub fn decorate(probe: TS2, item: TokenStream) -> TokenStream {
    let mut out: TS2 = quote!(#[cfg_attr(feature = "audit", crate::sera_audit(#probe))]);
    out.extend(TS2::from(item));
    TokenStream::from(out)
}
