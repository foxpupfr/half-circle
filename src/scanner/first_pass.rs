use crate::tokens::token::{self, Token};
use crate::tokens::tokentypes::TokenType;

// First pass for basic token splitting
pub fn first_pass(expr_to_scan: String) -> Option<Vec<Token>> {
    let mut token_list: Vec<token::Token> = Vec::new();
    let mut i: usize = 0; // "i" stands for index i think 

    while i < expr_to_scan.len() {
        match expr_to_scan.chars().nth(i).unwrap() {
            ' ' => {} // Avoids whitespace

            '+' => token_list.push(Token::build_token(TokenType::Plus)),

            '-' => token_list.push(Token::build_token(TokenType::Minus)),

            '*' => token_list.push(Token::build_token(TokenType::Multiply)),

            '/' => token_list.push(Token::build_token(TokenType::Divide)),

            '=' => token_list.push(Token::build_token(TokenType::EqualTo)),

            '>' => token_list.push(Token::build_token(TokenType::GreaterThan)),

            '<' => token_list.push(Token::build_token(TokenType::LessThan)),

            '(' => token_list.push(Token::build_token(TokenType::LeftBracket)),

            ')' => token_list.push(Token::build_token(TokenType::RightBracket)),

            '!' => token_list.push(Token::build_token(TokenType::Factorial)),

            '^' => token_list.push(Token::build_token(TokenType::Exponentiation)),

            // For variables 'a to z' are considered variables
            var if var.is_ascii_lowercase() => {
                token_list.push(Token::build_token(TokenType::Variable(var)))
            }

            // For constants 'A to Z' are considered constants
            constant if constant.is_ascii_uppercase() => {
                token_list.push(Token::build_token(TokenType::Constant(constant)))
            }

            // For numbers
            number if number.is_ascii_digit() => {
                // Function which lexes numbers ahead and bundles them
                let Some((number, index_skip)) = lex_numbers_ahead(expr_to_scan.clone(), i) else {
                    return None;
                };
                i += index_skip;

                // If bundled number is integer
                if number.parse::<i64>().is_ok() {
                    let converted_number: i64 = number.parse::<i64>().unwrap();
                    token_list.push(Token::build_token(TokenType::Integer(converted_number)));

                // If bundled number is float
                } else if number.parse::<f64>().is_ok() {
                    let converted_number: f64 = number.parse::<f64>().unwrap();
                    token_list.push(Token::build_token(TokenType::Float(converted_number)));
                };
            }

            // Does nothing for cases which are not included
            // Should be filled up to give out error message
            _ => {}
        }

        i += 1;
    }
    // Returns token list in Option<T> format
    Some(token_list)
}
fn lex_numbers_ahead(expr_to_scan: String, i: usize) -> Option<(String, usize)> {
    let mut number = String::new();
    let mut index_skip: usize = 0;
    // i is usize
    loop {
        let chr = expr_to_scan.chars().nth(i + index_skip).unwrap();
        let next_chr = expr_to_scan.chars().nth(i + index_skip + 1).unwrap();

        if chr.is_ascii_digit() {
            number.push(chr);
        } else if chr == '.' && next_chr.is_ascii_digit() {
            number.push('.');
        } else if chr == '.' && next_chr == '.' {
        } else {
            break;
        }

        index_skip += 1;
    }
    index_skip -= 1;

    if number.matches(".").count() > 1 {
        println!("\x1B[91mScanner Error : invalid use of '.'\x1B[0m");
        return None;
    }

    // Returns Option<(number : String, index_skip: usize)>
    Some((number, index_skip))
}
