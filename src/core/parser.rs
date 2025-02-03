use std::error::Error;

use crate::core::Operator;

use super::{lexer::TokenType, math_expr::MathExpr};

pub struct Parser {
    tokens: Vec<TokenType>,
    current: usize,
    stack: Vec<Box<MathExpr>>,
}
impl Parser {
    pub fn new(tokens: Vec<TokenType>) -> Parser {
        Parser {
            tokens,
            current: 0,
            stack: Vec::new(),
        }
    }
    fn next_eqs<const S: usize>(&mut self, types: [TokenType; S]) -> bool {
        for t in types {
            if self.check(t) {
                self.advance();
                return true;
            }
        }
        return false;
    }

    pub fn parse(&mut self) -> Result<Box<MathExpr>, Box<dyn Error>> {
        while let Some(token) = self.advance() {
            let new = match token {
                TokenType::Identifier(ident) => match ident.as_ref() {
                    "int" => {
                        MathExpr::Binary(self.pop_stack(), Operator::Integral, self.pop_stack())
                    }
                    _ => MathExpr::Literal(ident.clone().into()).into(),
                },
                TokenType::Number(num) => MathExpr::Literal(num.to_string().into()).into(),
                TokenType::Comma => todo!(),
                TokenType::Dot => todo!(),
                TokenType::Minus => {
                    let second = self.pop_stack();
                    MathExpr::List(vec![
                        self.pop_stack(),
                        Box::new(MathExpr::Literal("-".into())),
                        second,
                    ])
                    .into()
                }

                TokenType::Plus => {
                    let second = self.pop_stack();
                    MathExpr::List(vec![
                        self.pop_stack(),
                        Box::new(MathExpr::Literal("+".into())),
                        second,
                    ])
                    .into()
                }

                TokenType::Hat => {
                    let second = self.pop_stack();
                    MathExpr::Binary(self.pop_stack(), Operator::Power, second).into()
                }
                TokenType::Slash => {
                    let second = self.pop_stack();
                    MathExpr::Binary(self.pop_stack(), Operator::Fraction, second).into()
                }
                TokenType::Cursor => MathExpr::Literal("|".into()).into(),
                TokenType::Star => {
                    let second = self.pop_stack();
                    MathExpr::List(vec![
                        self.pop_stack(),
                        Box::new(MathExpr::Literal("*".into())),
                        second,
                    ])
                    .into()
                }
                TokenType::Equal => todo!(),
                TokenType::Greater => todo!(),
                TokenType::GreaterEqual => todo!(),
                TokenType::Less => todo!(),
                TokenType::LessEqual => todo!(),
                TokenType::Integral => {
                    MathExpr::Binary(self.pop_stack(), Operator::Integral, self.pop_stack()).into()
                }
                _ => panic!(),
            };
            self.stack.push(Box::new(new));
        }
        // dbg!(&stack);
        Ok(self.stack.pop().unwrap())
    }

    fn check(&self, t: TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }
        self.peek() == Some(&t)
    }

    fn previous(&self) -> Option<&TokenType> {
        self.tokens.get(self.current - 1)
    }
    fn advance(&mut self) -> Option<&TokenType> {
        if self.is_at_end() {
            return None;
        }
        self.current += 1;
        self.previous()
    }

    fn is_at_end(&self) -> bool {
        self.tokens.get(self.current).is_none()
    }

    fn peek(&self) -> Option<&TokenType> {
        self.tokens.get(self.current)
    }

    fn pop_stack(&mut self) -> Box<MathExpr> {
        self.stack.pop().unwrap_or(MathExpr::Blank.into())
    }

    // fn term(&self) ->
}
