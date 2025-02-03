use super::unicode_string::UnicodeString;
use std::ops::Range;
use strum::IntoStaticStr;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SurroundType {
    RoundBrackets,  // ( )
    SquareBrackets, // [ ]
    CurlyBrackets,  // { }
    Pipes,          // | |
    DoublePipes,    // || ||
    // AngleBrackets, // <>
    SquareRoot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operator {
    // Empty,
    // Plus,
    // Minus,
    Fraction,
    // Mult,
    Power,
    Integral, // with respect to
    NthRoot,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnaryOperator {
    // Negation,
    Surround(SurroundType),
    Cursor(usize),
}

// type MathExrpWrapper =

// type RExpr = Rc<MathExprNode>;
#[derive(Clone, Debug, IntoStaticStr, PartialEq, Eq)]
pub enum MathExpr {
    Literal(UnicodeString),
    Blank,
    Binary(Box<Self>, Operator, Box<Self>),
    Unary(UnaryOperator, Box<Self>),
    List(Vec<Box<MathExpr>>),
}

// impl Eq for MathExpr {}
// impl PartialEq for MathExpr {
//     fn eq(&self, other: &Self) -> bool {
//         match self {
//             MathExpr::Literal(..) => matches!(other, MathExpr::Literal(..)),
//             MathExpr::Blank => matches!(other, MathExpr::Blank),
//             MathExpr::Binary(..) => matches!(other, MathExpr::Binary(..)),
//             MathExpr::Unary(..) => matches!(other, MathExpr::Unary(..)),
//             MathExpr::List(..) => matches!(other, MathExpr::List(..)),
//         }
//     }
// }

impl MathExpr {
    pub fn wrap_in_unary(&mut self, op: UnaryOperator) {
        let wrapped = MathExpr::Unary(op, Box::new(std::mem::replace(self, MathExpr::Blank)));
        *self = wrapped;
    }
    pub fn wrap_in_right_binary(&mut self, op: Operator) {
        let wrapped = MathExpr::Binary(
            Box::new(std::mem::replace(self, MathExpr::Blank)),
            op,
            Box::new(MathExpr::Blank),
        );
        *self = wrapped;
    }
    pub fn unwrap_unary(&mut self) {
        if matches!(self, MathExpr::Unary(..)) {
            let wrapped = std::mem::replace(self, MathExpr::Blank);
            if let MathExpr::Unary(_, inner) = wrapped {
                *self = *inner;
            }
        }
    }
    pub fn len(&self) -> usize {
        match self {
            MathExpr::Literal(str) => str.len(),
            MathExpr::Blank => 0,
            MathExpr::Binary(..) => 2,
            MathExpr::Unary(..) => 1,
            MathExpr::List(vec) => vec.len(),
        }
    }

    fn new_blank_binary(op: Operator) -> Self {
        Self::Binary(Box::new(Self::Blank), op, Box::new(Self::Blank))
    }
    fn new_blank_unary(op: UnaryOperator) -> Self {
        Self::Unary(op, Box::new(Self::Blank))
    }

    pub fn rparse_into_list(str: String) -> Option<(MathExpr, Range<usize>)> {
        let identifiers = [
            ("int", MathExpr::new_blank_binary(Operator::Integral)),
            (
                "sqrt",
                MathExpr::new_blank_unary(UnaryOperator::Surround(SurroundType::SquareRoot)),
            ),
            ("nthroot", MathExpr::new_blank_binary(Operator::NthRoot)),
        ];
        for (identifier, expr) in identifiers {
            if let Some((before, after)) = str.rsplit_once(identifier) {
                let removed_range = before.len()..(before.len() + identifier.len());
                return Some((
                    MathExpr::List(
                        [
                            (!before.is_empty()).then_some(MathExpr::Literal(before.into())),
                            Some(expr),
                            (!after.is_empty()).then_some(MathExpr::Literal(after.into())),
                        ]
                        .into_iter()
                        .flatten()
                        .map(Box::new)
                        .collect(),
                    ),
                    removed_range,
                ));
            }
        }
        None
    }
}

// #[derive(Clone)]
// pub struct MathExprNode {
//     pub parent: Weak<MathExprNode>,
//     pub expr_type: MathExpr,
// }

// impl std::fmt::Debug for MathExprNode {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(
//             f,
//             "{{ parent_type: {}, expr: {:?}}}",
//             self.parent.upgrade().map(|p| p.into()).unwrap_or("None"),
//             self.expr_type
//         )
//     }
// }

// impl MathExprNode {
//     pub fn new(expr_type: MathExpr, parent: Option<Weak<MathExprNode>>) -> Self {
//         if let Some(p) = parent {
//             Self {
//                 parent: p,
//                 expr_type,
//             }
//         } else {
//             Self {
//                 parent: Weak::new(),
//                 expr_type,
//             }
//         }
//     }
//     pub fn new_binary(mut left: Rc<MathExprNode>, mut right: Rc<MathExprNode>) -> Rc<Self> {
//         Rc::new_cyclic(|me| {
//             Rc::make_mut(&mut left).parent = me.clone();
//             Rc::make_mut(&mut right).parent = me.clone();

//             MathExprNode::new(MathExpr::Binary(left, Operator::Integral, right), None)
//         })
//     }
//     pub fn get_inner(&self) -> impl Iterator<Item = &Rc<MathExprNode>> {
//         match &self.expr_type {
//             MathExpr::Literal(_) | MathExpr::Blank => vec![].into_iter(),
//             MathExpr::Binary(left, _, right) => vec![left, right].into_iter(),
//             MathExpr::Unary(_, expr) => vec![expr].into_iter(),
//         }
//     }
// }
// impl From<MathExpr> for Rc<MathExprNode> {
//     fn from(value: MathExpr) -> Self {
//         Rc::new(MathExprNode::new(value, None))
//     }
// }

// #[macro_export]
// macro_rules! combine_expr {
//     ($($expr:expr),+) => {
//         ExprType::Series {
//             expressions: vec![$($expr),+],
//             separator: None,
//         }
//     };
// }
