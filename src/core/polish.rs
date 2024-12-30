use std::str::FromStr;

enum Token {
    Literal(i32),
}
pub struct RPN {
    stack: Vec<Token>,
}
