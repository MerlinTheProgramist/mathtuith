use std::collections::VecDeque;
.unwrap()
use super::unicode_string::UnicodeString;

#[derive(Clone)]
pub enum SurroundType {
    RoundBrackets,  // ( )
    SquareBrackets, // [ ]
    CurlyBrackets,  // { }
    Pipes,          // | |
    DoublePipes,    // || ||
                    // AngleBrackets,
}
pub struct BoxStyle {
    pub single_left: char,
    pub single_right: char,
    pub border_left: char,
    pub border_right: char,
    pub top_left: char,
    pub bottom_left: char,
    pub top_right: char,
    pub bottom_right: char,
}

#[derive(Default, Clone)]
pub struct MathString {
    pub lines: VecDeque<UnicodeString>,
    pub expr_height: usize,
    // pub expr_width: usize,
}

// type MathExrpWrapper =

#[derive(Clone)]
pub enum MathExpr {
    Fraction(Box<MathExpr>, Box<MathExpr>),
    Literal(UnicodeString),
    Power {
        expr: Box<MathExpr>,
        power: UnicodeString,
    },
    Negation(Box<MathExpr>),
    Blank,
    Series {
        expressions: Vec<MathExpr>,
        separator: Option<MathString>,
    },
    Surround(Box<MathExpr>, SurroundType),
    Integral(Box<MathExpr>),
    Cursor(Box<MathExpr>),
}

#[macro_export]
macro_rules! combine_expr {
    ($($expr:expr),+) => {
        MathExpr::Series {
            expressions: vec![$($expr),+],
            separator: None,
        }
    };
}
