// The token class which is used in 'third_pass.py' for object conversion

use crate::tokens::tokentypes;
#[derive(Debug)]
pub struct Token {
    value: char,
    tokenkind: tokentypes::TokenType,
    operator_precedence: u8,
}

impl Token {
    pub fn build_token(value: char, tokenkind: tokentypes::TokenType) -> Self {
        return Self {
            value,
            tokenkind,
            operator_precedence: tokentypes::TokenType::return_precedence(tokenkind),
        };
    }
}
