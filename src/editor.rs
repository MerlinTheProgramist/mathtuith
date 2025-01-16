use std::{
    borrow::{Borrow, BorrowMut},
    cell::{Ref, RefCell, RefMut},
    ops::Deref,
    pin::Pin,
    rc::{Rc, Weak},
};

use crate::core::{MathExpr, MathExprNode, Operator, UnicodeString};

pub struct Editor {
    expression: Rc<MathExprNode>,
    cursor: Weak<MathExprNode>,
}

pub enum CursorDirection {
    Right,
    Left,
    Up,
    Down,
}

impl std::fmt::Display for Editor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.expression.clone().serialize().fmt(f)
    }
}

impl Editor {
    // pub fn new() -> Self {}
    pub fn open(expr: Rc<MathExprNode>) -> Self {
        Self {
            cursor: Rc::downgrade(&expr),
            expression: expr,
        }
    }
    pub fn remove_back(&mut self) {
        let new = match self.cursor.upgrade().unwrap().expr_type.clone() {
            MathExpr::Literal(_) => MathExpr::Blank,
            MathExpr::Blank => MathExpr::Blank,
            MathExpr::Binary(ref_cell, operator, ref_cell1) => todo!(),
            MathExpr::Unary(unary_opeartor, ref_cell) => todo!(),
        };
        let parent = self.cursor.upgrade().unwrap().parent.clone();
        *self.cursor.upgrade().as_mut().unwrap() = Rc::new(MathExprNode::new(new, Some(parent)));
    }
    pub fn insert(&mut self, input: &str) {
        let replace = match &mut Rc::make_mut(&mut self.cursor.upgrade().unwrap()).expr_type {
            MathExpr::Literal(unicode_string) => unicode_string.push_str(&input.into()),
            MathExpr::Blank => {
                Rc::make_mut(&mut self.cursor.upgrade().unwrap()).expr_type =
                    MathExpr::Literal(input.into())
            }
            _ => (),
        };
    }
    pub fn divide(&mut self) {}

    pub fn move_cursor(&mut self, dir: CursorDirection) {
        // match self.cursor.upgrade().unwrap().expr_type {
        //     MathExpr::Binary(top, _, bottom) => match dir {
        //         CursorDirection::Right | CursorDirection::Left => {
        //             *Rc::make_mut(&mut self.cursor.upgrade().unwrap()) =
        //                 *self.cursor.upgrade().unwrap().parent.upgrade().unwrap();
        //         }
        //         CursorDirection::Up => {
        //             *Rc::make_mut(&mut self.cursor.upgrade().unwrap()) = *top;
        //         }
        //         CursorDirection::Down => {
        //             *Rc::make_mut(&mut self.cursor.upgrade().unwrap()) = *bottom;
        //         }
        //     },
        //     MathExpr::Literal(_) => todo!(),
        //     MathExpr::Blank => todo!(),
    }
}
