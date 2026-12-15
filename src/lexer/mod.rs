use crate::token;
mod tests;
const EOF: u8 = 0;

pub struct Lexer {
    input: String,
    ch: u8,
    pos: usize,
}

impl Lexer {
    pub fn new(input: String) -> Self {
        let mut l = Self {
            input: input,
            ch: 0,
            pos: 0,
        };

        l.ch = l.input.as_bytes()[0];
        l
    }

    fn read(&mut self) {
        if self.pos + 1 >= self.input.len() {
            self.ch = EOF;
            return;
        }
        self.pos += 1;
        self.ch = self.input.as_bytes()[self.pos];
    }

    fn read_str(&mut self) -> String {
        let mut out = String::new();
        while self.ch != b' ' && self.ch != EOF {
            out.push(self.ch as char);
            self.read();
        }
        out
    }

    fn skip_white_space(&mut self) {
        while self.ch == b' ' {
            self.read();
        }
    }

    // This is the API that parser uses for getting the next token
    pub fn next(&mut self) -> token::Token {
        self.skip_white_space();
        let token = match self.ch {
            EOF => token::Token::EOF,
            _ => token::Token::Word(self.read_str()),
        };
        self.read();
        token
    }
}
