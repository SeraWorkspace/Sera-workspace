pub struct Contract {
    pub id: &'static str,
    pub builder: &'static str,
    pub kwargs: &'static str,
    pub check: fn(&str) -> Result<(), String>,
}

inventory::collect!(Contract);

pub fn contracts() -> Vec<&'static Contract> {
    let mut all: Vec<&'static Contract> = inventory::iter::<Contract>().collect();
    all.sort_by_key(|c| c.id);
    all
}

pub fn run(contract: &Contract) -> Result<(), String> {
    let entry = crate::bindings::fn_registry::find(contract.builder)
        .ok_or_else(|| format!("builder `{}` is not registered", contract.builder))?;
    let html = crate::bindings::fn_registry::invoke(entry, contract.kwargs);
    if html.trim().is_empty() {
        return Err("empty output".to_string());
    }
    (contract.check)(&html)
}

pub fn expect(html: &str, needle: &str) -> Result<(), String> {
    match html.contains(needle) {
        true => Ok(()),
        false => Err(format!("expected `{needle}` in the output")),
    }
}

pub fn reject(html: &str, needle: &str) -> Result<(), String> {
    match html.contains(needle) {
        true => Err(format!("unexpected `{needle}` in the output")),
        false => Ok(()),
    }
}
