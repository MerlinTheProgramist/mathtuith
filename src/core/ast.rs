use std::assert_matches::debug_assert_matches;

use super::{serialization::MathString, MathExpr, Operator, UnaryOperator};
use log::debug;

// pub struct AstNode {
//     parent: *mut Self,
//     pub expr: MathExpr<Box<Self>>,
// }

// impl AstNode {
//     fn new(parent: &mut Self, expr: MathExpr<Box<Self>>) -> Self {
//         Self {
//             parent: &mut *parent,
//             expr,
//         }
//     }
// }

pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

struct CursorNodeIterator<'a, I: Iterator<Item = usize>> {
    positions: I,
    current_node: Option<&'a Box<MathExpr>>,
}
impl<'a, I: Iterator<Item = usize>> Iterator for CursorNodeIterator<'a, I> {
    type Item = &'a Box<MathExpr>;

    fn next(&mut self) -> Option<Self::Item> {
        let prev = self.current_node;
        self.current_node = self
            .positions
            .next()
            .map(|i| {
                self.current_node.map(|n| match &**n {
                    MathExpr::Binary(left, _, right) => match i {
                        0 => left,
                        1 => right,
                        _ => panic!("Invalid index for BinaryExpr"),
                    },
                    MathExpr::Unary(_, expr) => expr,
                    MathExpr::List(vec) => vec.get(i).expect("Invalid index for ListExpr"),
                    _ => panic!("too many index parameters in cursor"),
                })
            })
            .flatten();

        prev
    }
}

#[derive(Clone)]
pub struct Cursor {
    previous_pos: Vec<usize>,
    current_pos: usize,
}
impl MathExpr {
    fn index_child(&mut self, i: usize) -> Option<&mut Box<Self>> {
        match self {
            MathExpr::Literal(..) => None, //panic!("Can't index into Literal"),
            MathExpr::Blank => None,       //panic!("Can't index into Blank"),
            MathExpr::Binary(left, _, right) => match i {
                0 => Some(left),
                1 => Some(right),
                _ => None, //panic!("Invalid index for BinaryExpr"),
            },
            MathExpr::Unary(_, expr) => Some(expr),
            MathExpr::List(vec) => vec.get_mut(i), //.expect("Invalid index for ListExpr"),
        }
    }
}
impl Cursor {
    pub fn new() -> Self {
        Self {
            previous_pos: Vec::new(),
            current_pos: 0,
        }
    }

    // pub fn get_node(&self) -> &mut AstNode {
    //     unsafe { &mut *self.node }
    // }
    // pub fn get_parent(&self) -> &AstNode {
    //     unsafe { &mut *(*self.node).parent }
    // }
    pub fn goto_parent(&mut self) -> bool {
        self.previous_pos
            .pop()
            .map(|pos| self.current_pos = pos)
            .is_some()
    }
    pub fn goto_child(&mut self, child_pos: usize) {
        self.previous_pos.push(self.current_pos);
        self.current_pos = child_pos;
        // let dest = match &**node {
        //     MathExpr::Literal(unicode_string) => panic!("Literal has no children"),
        //     MathExpr::Blank => panic!("Blank has no children"),
        //     MathExpr::Binary(left, _, right) => match self.current_pos {
        //         0 => left,
        //         1 => right,
        //         _ => panic!("Invalid index for Binary Expr"),
        //     },
        //     MathExpr::Unary(_, child) => child,
        // };
    }

    fn iter_nodes<'a>(
        &self,
        root: &'a mut Box<MathExpr>,
    ) -> CursorNodeIterator<'a, impl Iterator<Item = usize>> {
        CursorNodeIterator {
            positions: self.previous_pos.clone().into_iter(),
            current_node: Some(root),
        }
    }

    fn current_node<'a>(&self, mut node: &'a mut Box<MathExpr>) -> &'a mut Box<MathExpr> {
        for i in self.previous_pos.iter() {
            node = match &mut **node {
                MathExpr::Binary(left, _, right) => match i {
                    0 => left,
                    1 => right,
                    _ => panic!("Invalid index for BinaryExpr"),
                },
                MathExpr::Unary(_, expr) => expr,
                MathExpr::List(exprs) => exprs.get_mut(*i).expect("Invalid index for ListExpr"),
                _ => panic!("too many index parameters in cursor"),
            };
        }
        node
    }
    fn current_nth_parent<'a>(
        &self,
        mut node: &'a mut Box<MathExpr>,
        nth: usize,
    ) -> (&'a mut Box<MathExpr>, usize) {
        for i in self.previous_pos[..self.previous_pos.len() - nth].iter() {
            node = node.index_child(*i).expect("invalid positions in cursor")
        }
        let current_pos = *self
            .previous_pos
            .iter()
            .skip(self.previous_pos.len() - nth)
            .next()
            .unwrap_or(&self.current_pos);
        (node, current_pos)
    }
    pub fn pop_back(&mut self, root: &mut Box<MathExpr>) {
        let node = self.current_node(root);
        loop {
            match &mut **node {
                MathExpr::Literal(ref mut literal) => {
                    if literal.len() == 1 {
                        **node = MathExpr::Blank;
                    } else {
                        let internal_pos = self.current_pos/* .index_into(&self.get_node().expr) */;
                        literal.replace_range(internal_pos - 1..internal_pos, "".into());
                    }
                    self.current_pos -= 1;
                    return;
                }
                MathExpr::Blank => {
                    if !self.goto_parent() {
                        return;
                    }
                }
                MathExpr::Binary(_, Operator::Fraction, _) => {
                    self.goto_child(1);
                }
                MathExpr::Binary(ref mut left, _, right) => {
                    // let index = self.current_pos.index_into(&self.get_node().expr);
                    match self.current_pos {
                        0 => {
                            if matches!(&**left, MathExpr::Blank) {
                                todo!()
                                // return;
                            } else {
                                self.goto_child(left.len());
                                **node = std::mem::replace::<MathExpr>(&mut *left, MathExpr::Blank);
                            }
                        }
                        _ => {
                            if matches!(**right, MathExpr::Blank) {
                                // remove the Binary node and replace with left
                                todo!()
                            } else {
                                //
                                return;
                            }
                        } // _ => panic!("Invalid cursor pos index for Binary MathExpr"),
                    }
                }
                MathExpr::Unary(_, ref mut inner) => match self.current_pos {
                    0 => {
                        **node = std::mem::replace(&mut *inner, MathExpr::Blank);
                        return;
                    }
                    1 => {
                        self.goto_child(inner.len());
                        **node = std::mem::replace(&mut *inner, MathExpr::Blank);
                    }
                    _ => panic!("Invalid cursor pos for Unary MathExpr"),
                },
                MathExpr::List(exprs) => {
                    if let Some(new) = self.current_pos.checked_sub(1) {
                        self.current_pos = new;
                        self.goto_child(exprs[new].len());
                    } else {
                        if !self.goto_parent() {
                            return;
                        }
                    }
                }
            }
        }
    }
    pub fn serialize_with_cursor(&mut self, root: &mut Box<MathExpr>) -> MathString {
        // self.goto_child(0);
        self.current_node(root)
            .wrap_in_unary(UnaryOperator::Cursor(self.current_pos));
        let result = root.serialize();
        debug!(
            "\r{:?}:{} {:?}\r\n",
            self.previous_pos, self.current_pos, root
        );
        self.current_node(root).unwrap_unary();
        // self.goto_parent();
        // if let MathExpr::Unary(UnaryOperator::Cursor(..), wrapped) = **self.current_node(root) {

        // } else {
        //     panic!("impossible");
        // }
        result
    }
    pub fn insert_into(&mut self, node: &mut Box<MathExpr>, input: char) {
        loop {
            match &mut **node {
                MathExpr::Literal(literal) => {
                    if input == '/' {
                        node.wrap_in_right_binary(Operator::Fraction);
                        self.current_pos = 1;
                        self.goto_child(0);
                    } else {
                        literal.insert(self.current_pos, input);
                        if let Some((list_expr, range)) =
                            MathExpr::rparse_into_list(Into::<String>::into(literal.clone()))
                        {
                            if self.current_pos < range.start {
                                self.previous_pos.push(0); // first element must exist in List
                            } else if range.end <= self.current_pos {
                                self.previous_pos.push(if range.start == 0 { 1 } else { 2 });
                            // first element might not exist
                            } else
                            /* in range*/
                            {
                                self.previous_pos.push(if range.start == 0 { 0 } else { 1 });
                                // first element might not exist
                            }
                            self.previous_pos.push(0);
                            self.current_pos = 0;
                            **node = list_expr;
                        } else {
                            self.current_pos += 1;
                        }
                    }
                    break;
                }
                MathExpr::Binary(..) | MathExpr::Unary(..) | MathExpr::List(..) => {
                    self.goto_child(0);
                }
                MathExpr::Blank => {
                    **node = MathExpr::Literal(input.to_string().into());
                    self.current_pos += 1;
                    break;
                }
            }
        }
    }
    pub fn insert(&mut self, root: &mut Box<MathExpr>, input: char) {
        self.insert_into(self.current_node(root), input);
    }
    // return bool whether succeded to move or failed
    #[inline]
    fn move_vertical(&mut self, root: &mut Box<MathExpr>, up: bool) -> bool {
        let v_pos = if up { 0 } else { 1 };
        debug!("{:?}\r\n", self.current_node(root));
        // if matches!(
        //     self.current_node(root),
        //     box MathExpr::Binary(_, Operator::Fraction, _)
        // ) {
        //     // fraction is under the cursor
        //     self.goto_parent();
        //     self.goto_child(v_pos);
        //     return true;
        // }
        let mut fraction_indices: Vec<usize> = self
            .iter_nodes(root)
            .enumerate()
            .inspect(|(i, e)| debug!("node:{}:{:?}\r\n", i, e))
            .filter_map(|(i, e)| {
                matches!(&**e, MathExpr::Binary(_, Operator::Fraction, _)).then_some(i)
            })
            .collect();

        while let Some(frac_index) = fraction_indices.pop() {
            debug!(
                "\rfrac index:{}, out of:{}\r\n",
                frac_index,
                self.previous_pos.len()
            );
            let last_pos = self.previous_pos[frac_index];
            self.previous_pos.truncate(frac_index);
            debug_assert_matches!(
                &**self.current_node(root),
                MathExpr::Binary(_, Operator::Fraction, _)
            );
            if last_pos != v_pos {
                self.previous_pos.push(v_pos);
                // self.current_pos = v_pos;

                // self.goto_child(0);
                return true;
            }
        }
        return false;
    }

    pub fn move_dir(&mut self, root: &mut Box<MathExpr>, dir: Direction) {
        match dir {
            Direction::Up => {
                self.move_vertical(root, true);
                return;
            }
            Direction::Down => {
                self.move_vertical(root, false);
                return;
            }
            _ => (),
        }
        let mut prev_depth = self.previous_pos.len();
        loop {
            let node = &mut **self.current_node(root);
            let going_out = prev_depth > self.previous_pos.len();
            prev_depth = self.previous_pos.len();
            match node {
                MathExpr::Literal(literal) => match dir {
                    Direction::Left => {
                        if let Some(new) = self.current_pos.checked_sub(1) {
                            self.current_pos = new;
                            break;
                        } else {
                            if !self.goto_parent() {
                                return;
                            }
                        }
                    }
                    Direction::Right => {
                        self.current_pos += 1;
                        if self.current_pos > literal.len() {
                            if !self.goto_parent() {
                                return;
                            }
                        } else {
                            return;
                        }
                    }
                    _ => unreachable!(""),
                },
                MathExpr::Blank => {
                    if !self.goto_parent() {
                        return;
                    }
                }
                MathExpr::Binary(_, Operator::Fraction, _) => match dir {
                    Direction::Left => {
                        if !self.goto_parent() {
                            return;
                        }
                    }
                    Direction::Right => match self.current_pos {
                        0 => {
                            if going_out {
                                if !self.goto_parent() {
                                    return;
                                }
                            } else {
                                self.goto_child(0);
                            }
                        }
                        1 => {
                            if going_out {
                                if !self.goto_parent() {
                                    return;
                                }
                            } else {
                                self.current_pos = 1;
                                self.goto_child(0);
                                return;
                            }
                        }
                        _ => unimplemented!(),
                    },
                    _ => unreachable!(""),
                },
                MathExpr::Unary(..) => todo!(),
                MathExpr::List(exprs) => match dir {
                    Direction::Left => {
                        if let Some(new) = self.current_pos.checked_sub(1) {
                            self.current_pos = new;
                            self.goto_child(exprs[new].len());
                        } else {
                            if !self.goto_parent() {
                                return;
                            }
                        }
                    }
                    Direction::Right => {
                        if going_out {
                            if self.current_pos + 1 < exprs.len() {
                                self.current_pos += 1;
                                self.goto_child(0);
                            } else {
                                if !self.goto_parent() {
                                    if !matches!(&**exprs.last().unwrap(), MathExpr::Blank) {
                                        exprs.push(Box::new(MathExpr::Blank));
                                        self.current_pos += 1;
                                        self.goto_child(0);
                                    }
                                    return;
                                }
                            }
                        } else {
                            self.goto_child(0);
                        }
                        // self.current_pos += 1;
                        // if self.current_pos < exprs.len() {
                        //     break;
                        // } else {
                        //     if !self.goto_parent() {
                        //         break;
                        //     }
                        // }
                    }
                    _ => unreachable!(""),
                },
                // MathExpr::List(vec) => todo!(),
                MathExpr::Binary(..) => match dir {
                    Direction::Left => match self.current_pos {
                        0 => {
                            if !self.goto_parent() {
                                return;
                            }
                        }
                        1 => self.current_pos = 0,
                        _ => unimplemented!(),
                    },
                    Direction::Right => match self.current_pos {
                        0 => {
                            if going_out {
                                self.goto_child(1);
                            } else {
                                self.goto_child(0);
                            }
                        }
                        1 => {
                            if going_out {
                                if !self.goto_parent() {
                                    return;
                                }
                            } else {
                                self.goto_child(0);
                            }
                        }
                        _ => unimplemented!(),
                    },
                    _ => unreachable!(""),
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn insert_literal() {
        let mut ast = Box::new(MathExpr::Literal(String::new().into()));
        let mut cursor = Cursor::new();
        cursor.insert(&mut ast, 'c');
        assert_eq!(*ast, MathExpr::Literal("c".into()));
    }
}
