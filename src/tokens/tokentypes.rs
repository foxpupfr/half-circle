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
    Factorial,
    NotEqualTo,
    GreaterThan,
    LessThan,
    GreaterThanOrEqualTo,
    LessThanOrEqualTo,

    // Variable
    Variable(char),

    // Constant
    Constant(char),

    // Numbers
    Float(f64),
    Integer(i64),
}

impl TokenType {
    pub fn return_precedence(self) -> u8 {
        match self {
            TokenType::EqualTo => 7,
            TokenType::GreaterThanOrEqualTo => 7,
            TokenType::LessThanOrEqualTo => 7,
            TokenType::GreaterThan => 7,
            TokenType::LessThan => 7,
            TokenType::NotEqualTo => 7,
            TokenType::Minus => 6,
            TokenType::Plus => 5,
            TokenType::Multiply => 4,
            TokenType::Divide => 3,
            TokenType::Exponentiation => 2,
            TokenType::Factorial => 2,
            TokenType::LeftBracket => 1,
            TokenType::RightBracket => 1,
            TokenType::Variable(_) => 0,
            TokenType::Constant(_) => 0,
            TokenType::Float(_) => 0,
            TokenType::Integer(_) => 0,
        }
    }
}
