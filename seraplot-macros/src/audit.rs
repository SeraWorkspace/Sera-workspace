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

fn chart_type(func: &ItemFn) -> Option<&Type> {
    let ReturnType::Type(_, ty) = &func.sig.output else {
        return None;
    };

    let name = ty.to_token_stream().to_string();
    let holds_chart = name == "String" || name.starts_with("Result < String");

    holds_chart.then_some(ty.as_ref())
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
    let body = match chart_type(&func) {
        Some(chart) => quote!({
            let __sp_audit = #open;
            __sp_audit.close((|| -> #chart #block)())
        }),
        None => quote!({
            let __sp_audit = #open;
            #block
        }),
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
