use std::cmp::Ordering;

pub(crate) fn natural_cmp(left: &str, right: &str) -> Ordering {
    let left = left.to_lowercase();
    let right = right.to_lowercase();
    let mut left_chars = left.chars().peekable();
    let mut right_chars = right.chars().peekable();
    loop {
        match (left_chars.peek(), right_chars.peek()) {
            (Some(a), Some(b)) if a.is_ascii_digit() && b.is_ascii_digit() => {
                let left_number: String =
                    std::iter::from_fn(|| left_chars.next_if(|c| c.is_ascii_digit())).collect();
                let right_number: String =
                    std::iter::from_fn(|| right_chars.next_if(|c| c.is_ascii_digit())).collect();
                let left_trimmed = left_number.trim_start_matches('0');
                let right_trimmed = right_number.trim_start_matches('0');
                let length_order = left_trimmed.len().cmp(&right_trimmed.len());
                if length_order != Ordering::Equal {
                    return length_order;
                }
                let value_order = left_trimmed.cmp(right_trimmed);
                if value_order != Ordering::Equal {
                    return value_order;
                }
                let zeros_order = left_number.len().cmp(&right_number.len());
                if zeros_order != Ordering::Equal {
                    return zeros_order;
                }
            }
            (Some(_), Some(_)) => {
                let order = left_chars.next().cmp(&right_chars.next());
                if order != Ordering::Equal {
                    return order;
                }
            }
            (None, None) => return left.cmp(&right),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
        }
    }
}
