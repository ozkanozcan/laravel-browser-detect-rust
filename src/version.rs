//! Version helpers shared by the stages.

use std::cmp::Ordering;

/// Parse the leading digits of a version piece, as PHP's `(int)` cast does: `"2b8pre"` is 2, `"x"` is 0.
pub(crate) fn leading_int(piece: Option<&str>) -> u32 {
    let piece = piece.unwrap_or_default().trim();
    let digits = piece.len() - piece.trim_start_matches(|c: char| c.is_ascii_digit()).len();

    piece[..digits].parse().unwrap_or(0)
}

/// Join `major.minor.patch` and drop trailing `.0` pieces: `63.0.0` is `63`, `10.15.7` stays, `0.0.0` is empty.
///
/// The same rule as the PHP package's `trimVersion`, so `browserVersion()` reads like the original.
pub(crate) fn human_version(major: u32, minor: u32, patch: u32) -> String {
    let joined = format!("{major}.{minor}.{patch}");

    let trimmed = if joined == "0.0.0" {
        ""
    } else if let Some(rest) = joined.strip_suffix(".0.0") {
        rest
    } else if let Some(rest) = joined.strip_suffix(".0") {
        rest
    } else {
        joined.as_str()
    };

    trimmed.trim_matches('.').to_owned()
}

/// Compare two dotted version strings piece by piece, numerically. A longer version is newer when the shared pieces
/// are equal (`11.0` is newer than `11`), which is what PHP's `version_compare` does.
pub(crate) fn compare(left: &str, right: &str) -> Ordering {
    let mut left = left.split('.');
    let mut right = right.split('.');

    loop {
        match (left.next(), right.next()) {
            (None, None) => return Ordering::Equal,
            (Some(_), None) => return Ordering::Greater,
            (None, Some(_)) => return Ordering::Less,
            (Some(a), Some(b)) => {
                let order = match (a.parse::<u64>(), b.parse::<u64>()) {
                    (Ok(a), Ok(b)) => a.cmp(&b),
                    _ => a.cmp(b),
                };

                if order != Ordering::Equal {
                    return order;
                }
            }
        }
    }
}

/// Apply a comparison operator the way PHP's `version_compare` accepts them. An unknown operator is `false`.
pub(crate) fn satisfies(order: Ordering, operator: &str) -> bool {
    match operator {
        "<" | "lt" => order == Ordering::Less,
        "<=" | "le" => order != Ordering::Greater,
        ">" | "gt" => order == Ordering::Greater,
        ">=" | "ge" => order != Ordering::Less,
        "=" | "==" | "eq" => order == Ordering::Equal,
        "!=" | "<>" | "ne" => order != Ordering::Equal,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leading_int_reads_digits_only() {
        assert_eq!(leading_int(Some("41")), 41);
        assert_eq!(leading_int(Some("2b8pre")), 2);
        assert_eq!(leading_int(Some("beta")), 0);
        assert_eq!(leading_int(None), 0);
    }

    #[test]
    fn human_version_trims_trailing_zero_pieces() {
        assert_eq!(human_version(0, 0, 0), "");
        assert_eq!(human_version(63, 0, 0), "63");
        assert_eq!(human_version(40, 1, 0), "40.1");
        assert_eq!(human_version(41, 0, 2224), "41.0.2224");
        assert_eq!(human_version(10, 15, 7), "10.15.7");
        assert_eq!(human_version(0, 5, 0), "0.5");
    }

    #[test]
    fn versions_compare_like_php() {
        assert_eq!(compare("11", "11"), Ordering::Equal);
        assert_eq!(compare("11.0", "11"), Ordering::Greater);
        assert_eq!(compare("9", "11"), Ordering::Less);
        assert_eq!(compare("10.1", "10.01"), Ordering::Equal);
        assert!(satisfies(Ordering::Less, "<="));
        assert!(satisfies(Ordering::Equal, "eq"));
        assert!(!satisfies(Ordering::Equal, "~"));
    }
}
