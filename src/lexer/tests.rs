use crate::lexer::Lexer;
use crate::token;

#[test]
fn test_words() {
    let src = "Hello world";
    let mut l = Lexer::new(src.to_owned());
    let hello = l.next();
    assert_eq!(token::Token::Word("Hello".to_string()), hello);
    let world = l.next();
    assert_eq!(token::Token::Word("world".to_string()), world);
    let eof = l.next();
    assert_eq!(token::Token::EOF, eof);
}
