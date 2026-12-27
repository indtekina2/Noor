#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Header,
    Subheader,
    Newline,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub value: String,
}

pub fn keyword_decoder(word: &str) -> TokenKind {
    match word {
        "<br/>" => TokenKind::Newline,
        _ => TokenKind::Text,
    }
}
