// Copyright 2015 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Ported to Rust

/// Returns true if the character is a wildcard (* or ?).
const fn is_wildcard(c: char) -> bool {
    c == '*' || c == '?'
}


/// Consumes consecutive wildcard characters (? or *). Returns the maximum number
/// of characters matched by the sequence of wildcards, or -1 if the wildcards
/// match an arbitrary number of characters (which is the case if it contains at
/// least one *).
fn eat_wildcards(pattern: &mut &str) -> i32 {
    let mut num_question_marks = 0;
    let mut has_asterisk = false;

    while let Some(ch) = pattern.chars().next() {
        match ch {
            '?' => num_question_marks += 1,
            '*' => has_asterisk = true,
            _ => break,
        }
        // Advance the pattern slice by trimming the consumed character
        *pattern = &pattern[ch.len_utf8()..];
    }

    if has_asterisk {
        -1
    } else {
        num_question_marks
    }
}

/// Searches for the next subpattern of `pattern` in `string`, up to the given
/// `maximum_distance`. The subpattern extends from the start of `pattern` up to
/// the first wildcard character (or the end of the string). If the value of
/// `maximum_distance` is negative, the maximum distance is considered infinite.
fn search_for_chars(
    pattern: &mut &str,
    string: &mut &str,
    mut maximum_distance: i32,
) -> bool {
    let pattern_start = *pattern;
    let mut string_start = *string;
    let mut escape = false;

    loop {
        if pattern.is_empty() {
            // If this is the end of the pattern, only accept the end of the string
            if string.is_empty() {
                return true;
            }
            // Fall through to mismatch case below
        } else if let Some(pattern_char) = pattern.chars().next() {
            // If we have found a wildcard, we're done
            if !escape && is_wildcard(pattern_char) {
                return true;
            }

            // Check if the escape character is found. If so, skip it and move to the
            // next character.
            if !escape && pattern_char == '\\' {
                escape = true;
                *pattern = &pattern[pattern_char.len_utf8()..];
                continue;
            }

            escape = false;

            if string.is_empty() {
                return false;
            }

            // Check if the chars match
            if let Some(string_char) = string.chars().next() {
                if pattern_char == string_char {
                    *pattern = &pattern[pattern_char.len_utf8()..];
                    *string = &string[string_char.len_utf8()..];
                    continue;
                }
            }
        }

        // Mismatch. If we have reached the maximum distance, return false,
        // otherwise restart at the beginning of the pattern with the next character
        // in the string.
        // TODO(bauerb): This is a naive implementation of substring search, which
        // could be implemented with a more efficient algorithm, e.g.
        // Knuth-Morris-Pratt (at the expense of requiring preprocessing).
        if maximum_distance == 0 {
            return false;
        }

        // Check if we can advance the string position
        if let Some(ch) = string_start.chars().next() {
            // Because unlimited distance is represented as -1, this will never reach 0
            // and therefore fail the match above.
            maximum_distance -= 1;

            // Advance string_start by one character, then restart pattern from the start
            string_start = &string_start[ch.len_utf8()..];
            *pattern = pattern_start;
            *string = string_start;

        } else {
            return false;
        }
    }
}

/// Returns true if the `string` passed in matches the `pattern`. The pattern
/// string can contain wildcards like * and ?.
///
/// The backslash character (\) is an escape character for * and ?.
/// ? matches 0 or 1 character, while * matches 0 or more characters.
pub fn match_pattern(mut string: &str, mut pattern: &str) -> bool {
    loop {
        let maximum_wildcard_length = eat_wildcards(&mut pattern);

        if !search_for_chars(&mut pattern, &mut string, maximum_wildcard_length) {
            return false;
        }

        if pattern.is_empty() {
            // Pattern is exhausted, check if we're at the end of the string
            return string.is_empty();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_patterns() {
        assert!(match_pattern("www.google.com", "*.com"));
        assert!(match_pattern("www.google.com", "*"));
        assert!(!match_pattern("www.google.com", "www*.g*.org"));
        assert!(match_pattern("Hello", "H?l?o"));
        assert!(!match_pattern("www.google.com", "http://*)"));
        assert!(!match_pattern("www.msn.com", "*.COM"));
        assert!(match_pattern("Hello*1234", "He??o\\*1*"));
    }

    #[test]
    fn test_empty_strings() {
        assert!(!match_pattern("", "*.*"));
        assert!(match_pattern("", "*"));
        assert!(match_pattern("", "?"));
        assert!(match_pattern("", ""));
        assert!(!match_pattern("Hello", ""));
    }

    #[test]
    fn test_wildcards() {
        assert!(match_pattern("Hello*", "Hello*"));
        assert!(match_pattern("abcd", "*???"));
        assert!(!match_pattern("abcd", "???"));
        assert!(match_pattern("abcb", "a*b"));
        assert!(!match_pattern("abcb", "a?b"));
    }

    #[test]
    fn test_utf8_matching() {
        // Test UTF8 matching with heart symbol
        assert!(match_pattern("heart: ♠", "*♠"));
        assert!(match_pattern("heart: ♠.", "heart: ?."));
        assert!(match_pattern("hearts: ♠♠", "*"));
    }

    #[test]
    fn test_exponential_cases() {
        // Some test cases that might cause naive implementations to exhibit
        // exponential run time or fail
        assert!(match_pattern("Hello", "He********************************o"));
        assert!(match_pattern("123456789012345678", "?????????????????*"));
        assert!(match_pattern("aaaaaaaaaaab", "a*a*a*a*a*a*a*a*a*a*a*b"));
    }
}
