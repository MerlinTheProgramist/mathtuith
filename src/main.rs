#![feature(box_into_inner)]
mod core;
use core::{to_polish, Lexer, Parser};
use core::{MathExprNode, MathString, SurroundType, UnicodeString};

mod editor;
use editor::Editor;

use std::io;
use std::io::Write;
use std::thread;
use std::time;

use termion;
use termion::input::TermRead;
use termion::raw::IntoRawMode;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // let expression = MathExpr::None;
    // for line in io::stdin().lines() {
    //     match line? {
    //         _ => panic!("unknonw symbol"),
    //     }
    // }

    // let mut expr = MathExpr::Fraction(
    //     Box::new(MathExpr::new(ExprType::Surround(
    //         Box::new(MathExpr::Series {
    //             expressions: vec![
    //                 combine_expr!(
    //                     MathExpr::Literal("arctan".into()),
    //                     MathExpr::Power {
    //                         expr: Box::new(MathExpr::Fraction(
    //                             Box::new(MathExpr::Literal(format!("d {}", 11).into())),
    //                             Box::new(MathExpr::Literal("dx x^2".into())),
    //                         )),
    //                         power: "x^2".into(),
    //                     }
    //                 ),
    //                 MathExpr::Power {
    //                     expr: Box::new(MathExpr::Literal("x".into())),
    //                     power: "12".into(),
    //                 },
    //             ],
    //             separator: Some(MathString::single_line(" + ".into())),
    //         }),
    //         SurroundType::RoundBrackets,
    //     )),
    //     Box::new(MathExpr::Literal("sin x".into())),
    // );

    // initialize initial tokens
    let tokens = Lexer::new("(a + b)/2".to_owned()).scan_tokens()?;
    // dbg!(&tokens);
    let polish_tokens = to_polish(tokens);
    // writeln!(stdout, "{:?}\n\r", &polish_tokens)?;
    let expr = Parser::new(polish_tokens).parse()?;
    let mut editor = Editor::open(expr.clone());

    let mut stdout = std::io::stdout().into_raw_mode().unwrap();
    let stdin = std::io::stdin();

    for input in stdin.keys() {
        if let Ok(key) = input {
            match key {
                termion::event::Key::Char('q') => break,
                termion::event::Key::Backspace => {
                    editor.remove_back();
                }
                termion::event::Key::Char(c) => {
                    let mut buf: [u8; 4] = [0; 4];
                    editor.insert(c.encode_utf8(&mut buf));
                }
                termion::event::Key::Left => {
                    editor.move_cursor(editor::CursorDirection::Left);
                }
                termion::event::Key::Right => {
                    editor.move_cursor(editor::CursorDirection::Right);
                }
                termion::event::Key::Up => {
                    editor.move_cursor(editor::CursorDirection::Up);
                }
                termion::event::Key::Down => {
                    editor.move_cursor(editor::CursorDirection::Down);
                }

                _ => continue,
            }
        }

        write!(stdout, "{:?}\n\r", expr)?;
        stdout.flush()?;

        writeln!(stdout)?;
        let str = expr.serialize();

        write!(stdout, "{}\n\r", editor)?;
        stdout.flush()?;
        // editor.replace_range(cursor_pos..cursor_pos + 1, "");
    }

    Ok(())
}
