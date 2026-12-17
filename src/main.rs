mod helpers;
mod scanner;
mod tokens;

use helpers::cli_helpers;
use tokens::token;

fn main() {
    let mut expr_to_solve: String =
        cli_helpers::input("\n\x1B[0;35mPlease enter the expression to evaluate : \x1B[0m");
    expr_to_solve += " "; // Adding space as an EOF charecter 
    println!("\n{expr_to_solve}");

    // Tokenization
    println!("\n\x1B[0;35mTHE  ENGINE IS SCANNING THE EXPRESSION...\x1B[0m\n");

    let token_list: Vec<token::Token> = scanner::first_pass::first_pass(expr_to_solve).unwrap();

    for i in &token_list{
        println!("{:?}", i);
    }

    println!("\n");

    let token_list_to_parse: Vec<token::Token> =
        scanner::second_pass::second_pass(token_list).unwrap();

    for i in token_list_to_parse{
        println!("{:?}", i);
    }
}
