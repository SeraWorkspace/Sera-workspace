use std::collections::BTreeSet;

const CLOSE_ENOUGH: f64 = 0.5;
const LISTED: usize = 24;

fn bigrams(name: &str) -> BTreeSet<(char, char)> {
    let padded: Vec<char> = format!("^{}$", name.to_lowercase()).chars().collect();

    padded.windows(2).map(|pair| (pair[0], pair[1])).collect()
}

fn overlap(left: &str, right: &str) -> f64 {
    let (left, right) = (bigrams(left), bigrams(right));
    let shared = left.intersection(&right).count();

    2.0 * shared as f64 / (left.len() + right.len()).max(1) as f64
}

fn edits(left: &str, right: &str) -> usize {
    let right: Vec<char> = right.chars().collect();
    let mut row: Vec<usize> = (0..=right.len()).collect();

    for (at, typed) in left.chars().enumerate() {
        let mut corner = row[0];
        row[0] = at + 1;

        for (column, wanted) in right.iter().enumerate() {
            let replaced = corner + usize::from(typed != *wanted);

            corner = row[column + 1];
            row[column + 1] = replaced.min(corner + 1).min(row[column] + 1);
        }
    }

    row[right.len()]
}

fn likeness(typed: &str, candidate: &str) -> f64 {
    let (typed, candidate) = (typed.to_lowercase(), candidate.to_lowercase());
    let longest = typed.chars().count().max(candidate.chars().count()).max(1);
    let kept = 1.0 - edits(&typed, &candidate) as f64 / longest as f64;

    kept.max(overlap(&typed, &candidate))
}

pub fn closest<T: AsRef<str>>(
    typed: &str,
    candidates: impl IntoIterator<Item = T>,
) -> Option<T> {
    candidates
        .into_iter()
        .map(|candidate| (likeness(typed, candidate.as_ref()), candidate))
        .filter(|(score, _)| *score > CLOSE_ENOUGH)
        .reduce(|best, next| if next.0 > best.0 { next } else { best })
        .map(|(_, candidate)| candidate)
}

pub fn listing<T: AsRef<str>>(names: &[T]) -> String {
    let shown: Vec<&str> = names.iter().take(LISTED).map(AsRef::as_ref).collect();
    let hidden = names.len().saturating_sub(LISTED);

    match hidden {
        0 => shown.join(", "),
        _ => format!("{} and {hidden} more", shown.join(", ")),
    }
}
