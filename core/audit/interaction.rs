use std::path::{Path, PathBuf};

use super::catalog::Family;
use crate::bindings::fn_registry;

pub struct Pages(PathBuf);

impl Pages {
    pub fn from_env() -> Option<Self> {
        std::env::var_os("SERA_AUDIT_PAGES")
            .filter(|dir| !dir.is_empty())
            .map(|dir| Self(PathBuf::from(dir)))
    }

    pub fn dir(&self) -> &Path {
        &self.0
    }

    pub fn export(&self, families: &[Family]) -> std::io::Result<usize> {
        std::fs::create_dir_all(&self.0)?;

        let mut written = 0;

        for (name, html) in families.iter().flat_map(pages) {
            std::fs::write(self.0.join(name), html)?;
            written += 1;
        }

        Ok(written)
    }
}

fn pages(family: &Family) -> impl Iterator<Item = (String, String)> + '_ {
    family.variants.iter().filter_map(move |variant| {
        let html = fn_registry::invoke(family.entry()?, variant.demo.as_deref()?);

        (!html.trim().is_empty())
            .then(|| (format!("{}__{}.html", family.name, variant.key), html))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::audit::catalog;

    #[test]
    fn every_bar_variant_with_a_demo_gives_a_named_page() {
        let families = catalog::families();
        let bar = families
            .iter()
            .find(|f| f.name == "bar")
            .expect("bar is a family");

        let expected = bar.variants.iter().filter(|v| v.demo.is_some()).count();
        let names: Vec<String> = pages(bar).map(|(name, _)| name).collect();

        assert_eq!(names.len(), expected);
        assert!(names.contains(&"bar__basic.html".to_string()));
    }
}
