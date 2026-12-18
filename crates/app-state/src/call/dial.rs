//! Numbers typed in the dial pad of the Calls page.

/// The fewest digits a phone number has: Teams greys out Call below that.
const MIN_DIGITS: usize = 3;
const MAX_DIGITS: usize = 15;

/// The number to dial for what is typed in the Calls page field, or `None` when it is not a
/// phone number (a name being searched, for one). Spaces, dashes, dots and brackets are left
/// out, and a leading `00` is the international `+`.
pub fn dialable_number(text: &str) -> Option<String> {
    let text = text.trim();
    let (plus, rest) = match text.strip_prefix('+') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let mut digits = String::new();
    for character in rest.chars() {
        match character {
            '0'..='9' => digits.push(character),
            ' ' | '-' | '.' | '(' | ')' | '/' => {}
            _ => return None,
        }
    }
    let (plus, digits) = match digits.strip_prefix("00") {
        Some(international) if !plus => (true, international.to_owned()),
        _ => (plus, digits),
    };
    if !(MIN_DIGITS..=MAX_DIGITS).contains(&digits.len()) {
        return None;
    }
    Some(if plus { format!("+{digits}") } else { digits })
}

#[cfg(test)]
mod tests {
    use super::dialable_number;

    #[test]
    fn an_international_number_keeps_its_plus_without_spaces() {
        assert_eq!(
            dialable_number(" +41 79 123 45 67 ").as_deref(),
            Some("+41791234567")
        );
    }

    #[test]
    fn a_leading_double_zero_is_the_international_plus() {
        assert_eq!(
            dialable_number("0041 (79) 123-45.67").as_deref(),
            Some("+41791234567")
        );
    }

    #[test]
    fn a_national_number_stays_as_typed() {
        assert_eq!(
            dialable_number("079 123 45 67").as_deref(),
            Some("0791234567")
        );
    }

    #[test]
    fn names_and_short_numbers_are_not_dialled() {
        assert_eq!(dialable_number("Alex"), None);
        assert_eq!(dialable_number("12"), None);
        assert_eq!(dialable_number("+"), None);
        assert_eq!(dialable_number("1234567890123456"), None);
        assert_eq!(dialable_number("079 12a"), None);
    }
}
