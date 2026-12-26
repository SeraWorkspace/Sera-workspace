use std::fs;
use std::path::PathBuf;

const BLESS: &str = "SERA_BLESS";

pub struct Golden(PathBuf, &'static str);

impl Golden {
    pub fn new(relative: &'static str) -> Self {
        Self(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative),
            relative,
        )
    }

    pub fn check(&self, fresh: &str) -> Option<String> {
        let Golden(path, relative) = self;

        if std::env::var_os(BLESS).is_some() {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir).expect("create the golden directory");
            }

            fs::write(path, fresh).expect("write the golden file");
            return None;
        }

        let current = fs::read_to_string(path)
            .unwrap_or_default()
            .replace("\r\n", "\n");

        let hint = format!("{relative} is stale: run `{BLESS}=1 cargo test --test api`");

        (current != fresh).then_some(hint)
    }
}
