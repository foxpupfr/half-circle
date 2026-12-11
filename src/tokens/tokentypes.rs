#[derive(Debug, Clone, Copy)]
pub enum TokenType {
    // Main operators
    Plus,
    Minus,
    Multiply,
    Divide,
    Exponentiation,
    LeftBracket,
    RightBracket,

    // Comparsional, Relational and Other operators
    EqualTo,
    Not,
    NotEqualTo,
    GreaterThan,
    LessThan,
    GreaterThanOrEqualTo,
    LessThanOrEqualTo,

    // Whitespace
    Whitespace,

    // Variable
    Variable,

    // Number
    Number,
}

impl TokenType {
    pub fn return_precedence(self) -> u8 {
        match self {
            TokenType::EqualTo => 7,
            TokenType::Minus => 6,
            TokenType::Plus => 5,
            TokenType::Multiply => 4,
            TokenType::Divide => 3,
            TokenType::Exponentiation => 2,
            TokenType::RightBracket => 1,
            TokenType::LeftBracket => 1,
            TokenType::Variable => 0,
            TokenType::Number => 0,
            _ => 0,
        }
    }
}
