// The token class which is used in 'third_pass.py' for object conversion

use crate::tokens::tokentypes;
#[derive(Debug, Clone)]
pub struct Token {
    pub tokenkind: tokentypes::TokenType,
    pub operator_precedence: u8,
}

impl Token {
    pub fn build_token(tokenkind: tokentypes::TokenType) -> Self {
        return Self {
            tokenkind,
            operator_precedence: tokentypes::TokenType::return_precedence(tokenkind),
        };
    }
}
