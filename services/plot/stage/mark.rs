use super::Column;

pub enum Field {
    Numbers(&'static str, Column),
    Words(&'static str, Vec<String>),
    Amount(&'static str, f64),
    Flag(&'static str),
}

impl Field {
    pub fn numbers(name: &'static str, values: impl IntoIterator<Item = f64>) -> Self {
        Self::Numbers(name, Column::of(values))
    }

    pub fn to_js(&self) -> String {
        match self {
            Self::Numbers(name, column) => format!("{name}:{}", column.to_js()),
            Self::Words(name, words) => format!("{name}:{}", list(words)),
            Self::Amount(name, value) => format!("{name}:{value}"),
            Self::Flag(name) => format!("{name}:true"),
        }
    }
}

pub trait Mark {
    fn kind(&self) -> &'static str;

    fn count(&self) -> usize;

    fn fields(&self) -> Vec<Field>;

    fn needs(&self) -> Vec<&'static str> {
        vec![self.kind()]
    }

    fn to_js(&self) -> String {
        let fields: String = self
            .fields()
            .iter()
            .map(|field| format!(",{}", field.to_js()))
            .collect();

        format!("{{kind:'{}',count:{}{fields}}}", self.kind(), self.count())
    }
}

pub fn quoted(text: &str) -> String {
    let safe = text
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace("</", "<\\/");

    format!("'{safe}'")
}

pub fn list<T: AsRef<str>>(words: &[T]) -> String {
    let quoted: Vec<String> = words.iter().map(|word| quoted(word.as_ref())).collect();

    format!("[{}]", quoted.join(","))
}
