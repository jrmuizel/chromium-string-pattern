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
fn eat_wildcards(pattern: &str, byte_pos: &mut usize) -> i32 {
    let mut num_question_marks = 0;
    let mut has_asterisk = false;

    let mut chars = pattern[*byte_pos..].chars();
    let mut consumed_bytes = 0;

    while let Some(ch) = chars.next() {
        match ch {
            '?' => num_question_marks += 1,
            '*' => has_asterisk = true,
            _ => break,
        }
        consumed_bytes += ch.len_utf8();
    }

    *byte_pos += consumed_bytes;

    if has_asterisk {
        -1
    } else {
        num_question_marks
    }
}

/// Helper to get the next character from a string at a given byte position
fn next_char(s: &str, byte_pos: usize) -> Option<char> {
    s[byte_pos..].chars().next()
}

/// String slice implementation of search_for_chars
fn search_for_chars_impl(
    pattern: &str,
    pattern_byte_pos: &mut usize,
    string: &str,
    string_byte_pos: &mut usize,
    mut maximum_distance: i32,
) -> bool {
    let pattern_start = *pattern_byte_pos;
    let mut string_current = *string_byte_pos;
    let mut escape = false;

    loop {
        if *pattern_byte_pos >= pattern.len() {
            // If this is the end of the pattern, only accept the end of the string
            if string_current >= string.len() {
                *string_byte_pos = string_current;
                return true;
            }
            // Fall through to mismatch case below
        } else {
            let pattern_char = next_char(pattern, *pattern_byte_pos).unwrap();

            // If we have found a wildcard, we're done
            if !escape && is_wildcard(pattern_char) {
                *string_byte_pos = string_current;
                return true;
            }

            // Check if the escape character is found
            if !escape && pattern_char == '\\' {
                escape = true;
                *pattern_byte_pos += pattern_char.len_utf8();
                continue;
            }

            escape = false;

            if string_current >= string.len() {
                return false;
            }

            // Check if the chars match
            let string_char = next_char(string, string_current).unwrap();
            if pattern_char == string_char {
                *pattern_byte_pos += pattern_char.len_utf8();
                string_current += string_char.len_utf8();
                continue;
            }
        }

        // Mismatch. If we have reached the maximum distance, return false,
        // otherwise restart at the beginning of the pattern with the next character
        // in the string.
        if maximum_distance == 0 {
            return false;
        }

        // Check if we can advance the string position
        if let Some(ch) = next_char(string, *string_byte_pos) {
            // Because unlimited distance is represented as -1, decrementing it
            // keeps it negative and will never reach 0.
            if maximum_distance >= 0 {
                maximum_distance -= 1;
            }
            // For -1 (unlimited), we don't decrement, keeping it at -1

            // Restart pattern from the start, advance string by one character
            *string_byte_pos += ch.len_utf8();
            *pattern_byte_pos = pattern_start;
            string_current = *string_byte_pos;

            // Reset escape flag when restarting
            escape = false;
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
pub fn match_pattern(string: &str, pattern: &str) -> bool {
    let mut string_byte_pos = 0;
    let mut pattern_byte_pos = 0;

    loop {
        let maximum_wildcard_length = eat_wildcards(pattern, &mut pattern_byte_pos);

        if !search_for_chars_impl(
            pattern,
            &mut pattern_byte_pos,
            string,
            &mut string_byte_pos,
            maximum_wildcard_length,
        ) {
            return false;
        }

        if pattern_byte_pos >= pattern.len() {
            // Pattern is exhausted, check if we're at the end of the string
            return string_byte_pos >= string.len();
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
