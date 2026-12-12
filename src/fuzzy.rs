pub fn score(query: &str, candidate: &str) -> Option<i32> {
    let query: Vec<char> = query.to_lowercase().chars().collect();
    let candidate: Vec<char> = candidate.to_lowercase().chars().collect();

    if query.is_empty() {
        return Some(0);
    }

    let mut score = 0;
    let mut cursor = 0;
    let mut previous_match = None;

    for needle in query.iter() {
        let relative_match = candidate[cursor..]
            .iter()
            .position(|character| character == needle)?;
        let index = cursor + relative_match;
        score -= (relative_match as i32) * 2;

        if index == 0 {
            score += 12;
        } else if is_word_boundary(candidate[index - 1]) {
            score += 8;
        }

        if previous_match.is_some_and(|previous| previous + 1 == index) {
            score += 10;
        }

        previous_match = Some(index);
        cursor = index + 1;
    }

    score -= (candidate.len().saturating_sub(query.len()) / 4) as i32;
    Some(score)
}

fn is_word_boundary(character: char) -> bool {
    matches!(character, '/' | '\\' | '_' | '-' | '.' | ' ')
}

#[cfg(test)]
mod tests {
    use super::score;

    #[test]
    fn matches_characters_in_order_case_insensitively() {
        assert!(score("nsc", "native/src/core.c").is_some());
        assert_eq!(score("CORE", "core.c"), score("core", "core.c"));
        assert!(score("czx", "native/src/core.c").is_none());
    }

    #[test]
    fn ranks_prefix_and_consecutive_matches_higher() {
        assert!(score("core", "core.c") > score("core", "native/src/core.c"));
        assert!(score("core", "core.c") > score("cr", "core.c"));
    }

    #[test]
    fn empty_query_matches_every_candidate() {
        assert_eq!(score("", "native/src/core.c"), Some(0));
    }
}
