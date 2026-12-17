use crate::tokens::token::Token;
use crate::tokens::tokentypes::TokenType;

pub fn second_pass(mut token_list: Vec<Token>) -> Option<Vec<Token>> {
    let mut i: usize = 0;

    while i < token_list.len() {
        match &token_list[i..] {
            // Catches token pairs like [x, 5] converts it into [5, *, x]
            [
                Token {
                    tokenkind: TokenType::Variable(..),
                    ..
                },
                Token {
                    tokenkind: TokenType::Integer(..),
                    ..
                }
                | Token {
                    tokenkind: TokenType::Float(..),
                    ..
                },
                ..,
            ] => {
                let variable_token = token_list[i].clone();
                let integer_token = token_list[i + 1].clone();

                token_list[i] = integer_token;
                token_list.insert(i + 1, Token::build_token(TokenType::Multiply));
                token_list[i + 2] = variable_token;
            }

            // Catches token pairs like [5, x] converts it into [5, *, x]
            [
                Token {
                    tokenkind: TokenType::Integer(..),
                    ..
                }
                | Token {
                    tokenkind: TokenType::Float(..),
                    ..
                },
                Token {
                    tokenkind: TokenType::Variable(..),
                    ..
                },
                ..,
            ] => {
                token_list.insert(i + 1, Token::build_token(TokenType::Multiply));
            }

            // Catches token pairs like [x, (] or [5, (] converts it into [x, *, (] or [5, *, (]
            [
                Token {
                    tokenkind: TokenType::Integer(..),
                    ..
                }
                | Token {
                    tokenkind: TokenType::Float(..),
                    ..
                },
                Token {
                    tokenkind: TokenType::LeftBracket,
                    ..
                },
                ..,
            ] => {
                token_list.insert(i + 1, Token::build_token(TokenType::Multiply));
            }

            // Catches token pairs  like [), x] or [), 5] converts it into [), *, x] or [), *, 5]
            [
                Token {
                    tokenkind: TokenType::RightBracket,
                    ..
                },
                Token {
                    tokenkind: TokenType::Integer(..),
                    ..
                }
                | Token {
                    tokenkind: TokenType::Float(..),
                    ..
                },
                ..,
            ] => {
                token_list.insert(i + 1, Token::build_token(TokenType::Multiply));
            }

            //Catches token pairs like [>, =] converts it into [>=]
            [
                Token {
                    tokenkind: TokenType::GreaterThan,
                    ..
                },
                Token {
                    tokenkind: TokenType::EqualTo,
                    ..
                },
                ..,
            ] => {
                token_list[i] = Token::build_token(TokenType::GreaterThanOrEqualTo);
                token_list.remove(i + 1);
            }

            // Catches token pairs like [<, =] converts it into [<=]
            [
                Token {
                    tokenkind: TokenType::LessThan,
                    ..
                },
                Token {
                    tokenkind: TokenType::EqualTo,
                    ..
                },
                ..,
            ] => {
                token_list[i] = Token::build_token(TokenType::LessThanOrEqualTo);
                token_list.remove(i + 1);
            }

            // Catches token pairs like [!, =] converts it into [!=]
            [
                Token {
                    tokenkind: TokenType::Factorial,
                    ..
                },
                Token {
                    tokenkind: TokenType::EqualTo,
                    ..
                },
                ..,
            ] => {
                token_list[i] = Token::build_token(TokenType::NotEqualTo);
                token_list.remove(i + 1);
            }

            // Catches token pairs like [+, -] converts it into [-]
            [
                Token {
                    tokenkind: TokenType::Plus,
                    ..
                },
                Token {
                    tokenkind: TokenType::Minus,
                    ..
                },
                ..,
            ] => {
                token_list.remove(i);
            }

            // Catches token pairs like [-, +] converts it into [-]
            [
                Token {
                    tokenkind: TokenType::Minus,
                    ..
                },
                Token {
                    tokenkind: TokenType::Plus,
                    ..
                },
                ..,
            ] => {
                token_list.remove(i + 1);
            }

            // Catches token pairs like [-, -] converts it into [+]
            [
                Token {
                    tokenkind: TokenType::Minus,
                    ..
                },
                Token {
                    tokenkind: TokenType::Minus,
                    ..
                },
                ..,
            ] => {
                token_list.remove(i + 1);
            }

            // Catches token pairs like [+, +] converts into [+]
            [
                Token {
                    tokenkind: TokenType::Plus,
                    ..
                },
                Token {
                    tokenkind: TokenType::Plus,
                    ..
                },
                ..,
            ] => {
                token_list.remove(i + 1);
            }

            _ => {}
        }

        i += 1;
    }
    Some(token_list)
}
