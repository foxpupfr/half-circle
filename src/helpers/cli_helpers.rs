use std::io;
use std::io::Write;

pub fn input(input_message : &str) -> String {
    let mut captured_input : String = String::new();
    print!("{input_message}");
    io::stdout()
        .flush()
        .expect("IO_Error : Failed to flush stdout !");
    io::stdin()
        .read_line(&mut captured_input)
        .expect("IO_Error : Failed to read input !");
    captured_input
}
