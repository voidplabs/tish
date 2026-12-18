use core::fmt::Display;

// If this was Go, we'd have to have to do
// struct Token {
//     Type iota
//     Literal string
// }
// that's why i love rust
//
#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    // buffer for the literal content
    Word(String),

    EOF,
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EOF => write!(f, "EOF"),
            Self::Word(literal) => write!(f, "Word({})", literal),
        }
    }
}
