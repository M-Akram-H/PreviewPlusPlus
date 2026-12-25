//! Guesses what was meant.

/// How many letters have to be changed, added, removed or swapped with their neighbour.
pub fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut rows = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            rows[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let is_changed = usize::from(a[i - 1] != b[j - 1]);
                let mut best = (rows[i - 1][j] + 1).min(rows[i][j - 1] + 1).min(rows[i - 1][j - 1] + is_changed);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    best = best.min(rows[i - 2][j - 2] + 1);
                }
                best
            };
        }
    }
    rows[a.len()][b.len()]
}

/// The one of `known` that `word` is closest to, unless it is too far from all of them.
pub fn closest<'a>(word: &str, known: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let limit = if word.len() <= 4 { 1 } else { 2 };
    let word = word.to_lowercase();
    let measured = known.into_iter().map(|known| (distance(&word, &known.to_lowercase()), known));
    measured.filter(|(distance, _)| *distance <= limit).min_by_key(|(distance, _)| *distance).map(|(_, known)| known)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_slips_are_recognised() {
        let known = ["flowchart", "sequenceDiagram", "pie"];
        assert_eq!(closest("flowchrt", known), Some("flowchart"));
        assert_eq!(closest("sequencediagram", known), Some("sequenceDiagram"));
        assert_eq!(closest("pei", known), Some("pie"));
        assert_eq!(closest("table", known), None);
        assert_eq!((distance("ab", "ba"), distance("abc", "abc"), distance("", "ab")), (1, 0, 2));
    }
}
