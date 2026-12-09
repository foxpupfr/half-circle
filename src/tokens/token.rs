// The token class which is used in 'third_pass.py' for object conversion

use crate::tokens::tokentypes;

pub struct Token{
    value : String,
    type_ : tokentypes::tokentype,
    binding_val : u32,
}
