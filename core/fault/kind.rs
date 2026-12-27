#[derive(Debug)]
pub struct Kind(
    pub &'static str,
    pub &'static str,
    pub &'static [&'static str],
);

inventory::collect!(Kind);

impl Kind {
    pub const fn code(&self) -> &'static str {
        self.0
    }

    pub const fn class(&self) -> &'static str {
        self.1
    }

    pub const fn bases(&self) -> &'static [&'static str] {
        self.2
    }
}

pub fn kinds() -> Vec<&'static Kind> {
    let mut found: Vec<&'static Kind> = inventory::iter::<Kind>().collect();

    found.sort_by_key(|kind| kind.code());
    found
}

macro_rules! kinds {
    ($($name:ident => ($code:literal, $class:literal, [$($base:literal),*])),* $(,)?) => {
        $(
            pub static $name: Kind = Kind($code, $class, &[$($base),*]);

            inventory::submit! { Kind($code, $class, &[$($base),*]) }
        )*
    };
}

kinds! {
    UNKNOWN_FUNCTION => ("unknown_function", "UnknownFunctionError", []),
    UNKNOWN_ARGUMENT => ("unknown_argument", "UnknownArgumentError", ["TypeError"]),
    UNKNOWN_VALUE => ("unknown_value", "UnknownValueError", []),
    MISSING_ARGUMENT => ("missing_argument", "MissingArgumentError", ["TypeError"]),
    MISPLACED_ARGUMENT => ("misplaced_argument", "MisplacedArgumentError", ["TypeError"]),
    WRONG_TYPE => ("wrong_type", "WrongTypeError", ["TypeError"]),
    INVALID_COLOR => ("invalid_color", "InvalidColorError", []),
    OUT_OF_RANGE => ("out_of_range", "OutOfRangeError", []),
    LENGTH_MISMATCH => ("length_mismatch", "LengthMismatchError", []),
    EMPTY_DATA => ("empty_data", "EmptyDataError", []),
    INVALID_INPUT => ("invalid_input", "InvalidInputError", []),
    NOTHING_DRAWN => ("nothing_drawn", "NothingDrawnError", []),
    INTERNAL => ("internal", "InternalError", ["RuntimeError"]),
}
