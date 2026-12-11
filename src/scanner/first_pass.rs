use crate::tokens::token::{self, Token};
use crate::tokens::tokentypes::TokenType;

pub fn first_pass(expr_to_scan: String) {
    let expr_to_scan: Vec<char> = expr_to_scan.chars().collect();
    let mut token_list: Vec<token::Token> = Vec::new();
    let mut i: usize = 0; // "i" stands for index i think 

    while i < expr_to_scan.len() {
        println!("{}", expr_to_scan[i]);
        println!("{:?}", token_list);

        match expr_to_scan[i] {
            '+' => token_list.push(Token::build_token('+', TokenType::Plus)),
            '-' => token_list.push(Token::build_token('-', TokenType::Minus)),
            '*' => token_list.push(Token::build_token('*', TokenType::Multiply)),
            '/' => token_list.push(Token::build_token('/', TokenType::Divide)),
            '=' => token_list.push(Token::build_token('=', TokenType::EqualTo)),
            '>' => token_list.push(Token::build_token('>', TokenType::GreaterThan)),
            '<' => token_list.push(Token::build_token('<', TokenType::LessThan)),
            '(' => token_list.push(Token::build_token('(', TokenType::LeftBracket)),



            _ => todo!(),
        }

        i += 1;
    }
}
