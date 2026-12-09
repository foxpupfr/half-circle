use crate::tokens::tokentypes;
use crate::tokens::token;

pub fn first_pass(expr_to_scan : String){

    let mut token_list : Vec<token::Token> = Vec::new();
    let mut i : u64 = 0; // "i" stands for index i think 
    
    while i < expr_to_scan.len().try_into().unwrap() {
        println!("hello");
        i += 1;
    }
}
