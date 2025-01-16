use super::unicode_string::UnicodeString;
use std::{
    collections::VecDeque,
    rc::{Rc, Weak},
};
use strum::IntoStaticStr;

#[derive(Clone, Debug)]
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

#[derive(Clone, Debug)]
pub enum Operator {
    Plus,
    Minus,
    Fraction,
    Division,
    Mult,
    Power,
    Integral, // with respect to
}
#[derive(Clone, Debug)]
pub enum UnaryOpeartor {
    Negation,
    Surround(SurroundType),
}

// type MathExrpWrapper =

type RExpr = Rc<MathExprNode>;
#[derive(Clone, Debug, IntoStaticStr)]
pub enum MathExpr {
    Literal(UnicodeString),
    Blank,
    Binary(RExpr, Operator, RExpr),
    Unary(UnaryOpeartor, RExpr),
}

#[derive(Clone)]
pub struct MathExprNode {
    pub parent: Weak<MathExprNode>,
    pub expr_type: MathExpr,
}

impl std::fmt::Debug for MathExprNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{{ parent_type: {}, expr: {:?}}}",
            self.parent.upgrade().map(|p| p.into()).unwrap_or("None"),
            self.expr_type
        )
    }
}

impl MathExprNode {
    pub fn new(expr_type: MathExpr, parent: Option<Weak<MathExprNode>>) -> Self {
        if let Some(p) = parent {
            Self {
                parent: p,
                expr_type,
            }
        } else {
            Self {
                parent: Weak::new(),
                expr_type,
            }
        }
    }
    pub fn new_binary(mut left: Rc<MathExprNode>, mut right: Rc<MathExprNode>) -> Rc<Self> {
        Rc::new_cyclic(|me| {
            Rc::make_mut(&mut left).parent = me.clone();
            Rc::make_mut(&mut right).parent = me.clone();

            MathExprNode::new(MathExpr::Binary(left, Operator::Integral, right), None)
        })
    }
    pub fn get_inner(&self) -> impl Iterator<Item = &Rc<MathExprNode>> {
        match &self.expr_type {
            MathExpr::Literal(_) | MathExpr::Blank => vec![].into_iter(),
            MathExpr::Binary(left, _, right) => vec![left, right].into_iter(),
            MathExpr::Unary(_, expr) => vec![expr].into_iter(),
        }
    }
}
impl From<MathExpr> for Rc<MathExprNode> {
    fn from(value: MathExpr) -> Self {
        Rc::new(MathExprNode::new(value, None))
    }
}

// #[macro_export]
// macro_rules! combine_expr {
//     ($($expr:expr),+) => {
//         ExprType::Series {
//             expressions: vec![$($expr),+],
//             separator: None,
//         }
//     };
// }
