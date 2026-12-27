pub mod lexer;
pub mod token;

pub fn lexer(content: &str) -> Vec<token::Token> {
    lexer::lexer(content)
}

#[cfg(test)]
mod tests {
    use super::{
        lexer,
        token::{Token, TokenKind},
    };

    fn token(kind: TokenKind, value: &str) -> Token {
        Token {
            kind,
            value: value.to_string(),
        }
    }

    fn newline() -> Token {
        token(TokenKind::Newline, "")
    }

    #[test]
    fn public_lexer_returns_tokens() {
        let tokens: Vec<Token> = lexer("# Hello World\n");

        assert_eq!(
            tokens,
            vec![token(TokenKind::Header, "Hello World"), newline()]
        );
    }

    #[test]
    fn headings_keep_marker_and_title_together() {
        let tokens = lexer("  # Hello World  \n## Sub Title\n");

        assert_eq!(
            tokens,
            vec![
                token(TokenKind::Header, "Hello World"),
                newline(),
                token(TokenKind::Subheader, "Sub Title"),
                newline(),
            ]
        );
    }

    #[test]
    fn paragraph_text_is_preserved() {
        let tokens = lexer("Hello, this is a paragraph.<br/>\nAnother paragraph.\n");

        assert_eq!(
            tokens,
            vec![
                token(TokenKind::Text, "Hello, this is a paragraph."),
                token(TokenKind::Newline, "<br/>"),
                token(TokenKind::Text, "Another paragraph."),
                newline(),
            ]
        );
    }

    #[test]
    fn inline_headings_split_text_and_title() {
        let tokens = lexer(" What about now? ## Hi!!! I am doing not so great tbh!\n");

        assert_eq!(
            tokens,
            vec![
                token(TokenKind::Text, "What about now?"),
                token(TokenKind::Subheader, "Hi!!! I am doing not so great tbh!"),
                newline(),
            ]
        );
    }

    #[test]
    fn explicit_break_inside_a_line() {
        let tokens = lexer("First<br/>Second\n");

        assert_eq!(
            tokens,
            vec![
                token(TokenKind::Text, "First"),
                token(TokenKind::Newline, "<br/>"),
                token(TokenKind::Text, "Second"),
                newline(),
            ]
        );
    }

    #[test]
    fn hashes_inside_words_are_text() {
        let tokens = lexer("C# and #tag are fine\n");

        assert_eq!(
            tokens,
            vec![token(TokenKind::Text, "C# and #tag are fine"), newline()]
        );
    }

    #[test]
    fn empty_and_blank_lines() {
        assert_eq!(lexer(""), Vec::<Token>::new());
        assert_eq!(lexer("\n"), vec![newline()]);
    }
}
