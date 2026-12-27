use crate::lexer::token::{Token, TokenKind};

pub fn lexer(content: &str) -> Vec<Token> {
    let mut tokens = Vec::new();

    for line in content.lines() {
        let line_start = tokens.len();
        let mut rest = line;
        let mut active_kind = TokenKind::Text;

        while let Some((index, marker)) = next_marker(rest) {
            let text = rest[..index].trim();
            if !text.is_empty() {
                tokens.push(Token {
                    kind: active_kind,
                    value: text.to_string(),
                });
            }

            match marker {
                Marker::ExplicitBreak => {
                    tokens.push(Token {
                        kind: TokenKind::Newline,
                        value: "<br/>".to_string(),
                    });
                    rest = &rest[index + "<br/>".len()..];
                    active_kind = TokenKind::Text;
                }
                Marker::Header => {
                    rest = &rest[index + "#".len()..];
                    active_kind = TokenKind::Header;
                }
                Marker::Subheader => {
                    rest = &rest[index + "##".len()..];
                    active_kind = TokenKind::Subheader;
                }
            }
        }

        let text = rest.trim();
        if !text.is_empty() {
            tokens.push(Token {
                kind: active_kind,
                value: text.to_string(),
            });
        }

        // A trailing `<br/>` already terminates the line; otherwise add an
        // implicit newline for the actual line boundary.
        let ended_with_break = tokens[line_start..]
            .last()
            .is_some_and(|token| token.kind == TokenKind::Newline && token.value == "<br/>");
        if !ended_with_break {
            tokens.push(Token {
                kind: TokenKind::Newline,
                value: String::new(),
            });
        }
    }

    tokens
}

enum Marker {
    Header,
    Subheader,
    ExplicitBreak,
}

fn next_marker(text: &str) -> Option<(usize, Marker)> {
    let explicit_break = text.find("<br/>");
    let mut heading = None;

    for (index, character) in text.char_indices() {
        if character != '#' {
            continue;
        }

        // A heading marker starts a new segment, not in the middle of a word.
        let at_segment_start = text[..index]
            .chars()
            .next_back()
            .map_or(true, char::is_whitespace);
        if !at_segment_start {
            continue;
        }

        let (marker, marker_len) = if text[index..].starts_with("##") {
            (Marker::Subheader, 2)
        } else {
            (Marker::Header, 1)
        };

        // Require whitespace (or end of line) after the marker, so `#tag`
        // and `###` are not treated as headings.
        let after_marker = text[index + marker_len..].chars().next();
        if after_marker.is_some_and(|character| !character.is_whitespace()) {
            continue;
        }

        heading = Some((index, marker));
        break;
    }

    match (explicit_break, heading) {
        (Some(br), Some(heading)) if br < heading.0 => Some((br, Marker::ExplicitBreak)),
        (Some(_), Some(heading)) => Some(heading),
        (Some(br), None) => Some((br, Marker::ExplicitBreak)),
        (None, Some(heading)) => Some(heading),
        (None, None) => None,
    }
}
