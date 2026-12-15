pub enum TokenKind {
    Header,
    Subheader,
    Text,
}

// pub struct Token {
//     kind: TokenKind,
//     Text: str,
// }

// For testing, returning with string, later replace with Token
pub fn lexer(content: String) {
    let mut word = String::from("");

    for character in content.chars() {
        // whitespace means new keyword or word
        if character == ' ' {
            tokenize(&word);
            word = String::from("");
            continue;
        } else {
            // read the characters in a string
            word.push(character);
        }
    }
}

fn tokenize(word: &str)->TokenKind{
    if word == "#" {
        TokenKind::Header
    } else if word == "##" {
        TokenKind::Subheader
    } else {
        TokenKind::Text
    }
}
