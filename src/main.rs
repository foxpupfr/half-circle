mod tokens;
mod helpers;
mod scanner;

use helpers::cli_helpers;

fn main() {
    let mut expr_to_parse : String = cli_helpers::input("\n\x1B[0;35mPlease enter the expression to evaluate : \x1B[0m");
    expr_to_parse += " ";   // Adding space as an EOF charecter 
    println!("\n{expr_to_parse}");


    // Tokenization
    println!("\n\x1B[0;35mTHE  ENGINE IS SCANNING THE EXPRESSION...\x1B[0m\n");
    scanner::first_pass::first_pass(expr_to_parse)
    
}
