use crate::core::{Cursor, Direction, MathExpr};

pub struct Editor {
    pub ast: Box<MathExpr>,
    cursor: Cursor,
}

impl std::fmt::Display for Editor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.cursor
            .clone()
            .serialize_with_cursor(&mut self.ast.clone())
            .fmt(f)
    }
}

// trait Insertable {}

// impl Insertable for &str {}

impl Editor {
    // pub fn new() -> Self {}
    pub fn open(ast: Box<MathExpr>) -> Self {
        Self {
            cursor: Cursor::new(),
            ast: Box::new(MathExpr::List(vec![ast])),
        }
    }
    // pub fn divide(&mut self) {}

    pub fn handle_input(&mut self, key: termion::event::Key) -> bool {
        match key {
            termion::event::Key::Backspace => {
                self.cursor.pop_back(&mut self.ast);
            }
            termion::event::Key::Char(c) => {
                self.cursor.insert(&mut self.ast, c);
            }
            termion::event::Key::Left => {
                self.cursor.move_dir(&mut self.ast, Direction::Left);
            }
            termion::event::Key::Right => {
                self.cursor.move_dir(&mut self.ast, Direction::Right);
            }
            termion::event::Key::Up => {
                self.cursor.move_dir(&mut self.ast, Direction::Up);
            }
            termion::event::Key::Down => {
                self.cursor.move_dir(&mut self.ast, Direction::Down);
            }
            _ => return false,
        }
        return true;
    }
    // pub fn move_cursor(&mut self, dir: CursorDirection) {
    // }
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
