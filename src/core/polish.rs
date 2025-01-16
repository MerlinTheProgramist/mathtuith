use std::{ops::Index, str::FromStr};

use super::{lexer::TokenType, MathExpr, MathExprNode};

use TokenType::*;
pub fn to_polish(tokens: Vec<TokenType>) -> Vec<TokenType> {
    let mut output = Vec::<TokenType>::new();
    let mut operator_stack = Vec::<TokenType>::new();

    for token in tokens {
        match token {
            num @ (Identifier(_) | Number(_)) => output.push(num),

            // Dot => todo!(),
            operator @ (Minus | Plus | Hat | Slash | Star) => {
                while operator_stack.last().is_some_and(|o| {
                    !o.is_any_left_parenthesis()
                        && (matches!(operator, Minus | Plus | Hat) && matches!(o, Slash | Star))
                }) {
                    output.push(operator_stack.pop().unwrap());
                }
                operator_stack.push(operator);
            }
            Comma => {
                while operator_stack
                    .last()
                    .is_some_and(|o| !o.is_any_left_parenthesis())
                {
                    output.push(operator_stack.pop().unwrap());
                }
            }
            // parentesis
            opening @ (LeftParen | LeftBrace | LeftCurlyBracket) => {
                operator_stack.push(opening);
            }
            closing @ (RightParen | RightBrace | RightCurlyBracket) => {
                while let Some(op) = operator_stack.pop() {
                    if closing.is_matching_paren(&op) {
                        break;
                    }
                    output.push(op);
                }
                // output.push(closing.get_maching_paren().unwrap());
                if let Some(function @ TokenType::Identifier(_)) = operator_stack.pop() {
                    output.push(function);
                }
                // output.push(closing);
            }
            other => {
                output.push(other);
            }
        }
    }
    // dbg!(&operator_stack);
    while let Some(op) = operator_stack.pop() {
        assert!(!op.is_any_left_parenthesis());
        output.push(op);
    }

    output
}
