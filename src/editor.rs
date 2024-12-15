use std::{
    borrow::BorrowMut,
    cell::{Ref, RefCell, RefMut},
    ops::Deref,
    pin::Pin,
};

use crate::core::MathExpr;

pub struct Editor {
    expression: Option<MathExpr>,
    // cursor_pos_chain: Vec<RefMut<'a, MathExpr>>,
}

pub enum CursorDirection {
    Right,
    Left,
    Up,
    Down,
}

impl std::fmt::Display for Editor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.expression.as_ref().unwrap().serialize().fmt(f)
    }
}

impl Editor {
    // pub fn new() -> Self {}
    pub fn open(expr: MathExpr) -> Self {
        let editor = Self {
            expression: Some(expr),
            // cursor_pos_chain: vec![],
        };
        // editor.cursor_pos_chain.push(editor.expression.borrow_mut());
        editor
    }
    pub fn remove_back(&mut self) {
        self.expression = Some(match self.expression.take().unwrap() {
            MathExpr::Fraction(top, _) => *top,
            MathExpr::Literal(_) => MathExpr::Blank,
            MathExpr::Power { expr, .. } => *expr,
            MathExpr::Negation(expr) => *expr,
            MathExpr::Blank => MathExpr::Blank,
            MathExpr::Series {
                mut expressions,
                separator,
            } => match expressions.len() {
                0 => MathExpr::Blank,
                1 | 2 => expressions.remove(0),
                _ => {
                    expressions.pop();
                    MathExpr::Series {
                        expressions,
                        separator,
                    }
                }
            },
            MathExpr::Surround(expr, _) => *expr,
            MathExpr::Integral(expr) => *expr,
            MathExpr::Cursor(expr) => *expr,
        });
    }
    pub fn divide(&mut self) {
        self.expression = Some(MathExpr::Fraction(
            Box::new(self.expression.take().unwrap()),
            Box::new(MathExpr::Blank),
        ));
    }
    // pub fn move_cursor(&mut self, dir: CursorDirection) {
    //     self.cursor_pos_chain.pop();
    //     if let Some(&mut last) = self.cursor_pos_chain.last_mut() {
    //         match last {
    //             MathExpr::Fraction(top, _) => match dir {
    //                 CursorDirection::Right => todo!(),
    //                 CursorDirection::Left => todo!(),
    //                 CursorDirection::Up => todo!(),
    //                 CursorDirection::Down => todo!(),
    //             },
    //             MathExpr::Literal(_) => todo!(),
    //             MathExpr::Power { expr, power } => todo!(),
    //             MathExpr::Negation(_) => todo!(),
    //             MathExpr::Blank => todo!(),
    //             MathExpr::Series {
    //                 expressions,
    //                 separator,
    //             } => todo!(),
    //             MathExpr::Surround(_, _) => todo!(),
    //             MathExpr::Integral(_) => todo!(),
    //             MathExpr::Cursor(_) => todo!(),
    //         }
    //         *last = MathExpr::Cursor(Box::new(*last))
    //     }
    // }
}
