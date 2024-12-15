#![feature(box_into_inner)]
mod core;
use core::{MathExpr, MathString, SurroundType, UnicodeString};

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

    let mut expr = MathExpr::Fraction(
        Box::new(MathExpr::Surround(
            Box::new(MathExpr::Series {
                expressions: vec![
                    combine_expr!(
                        MathExpr::Literal("arctan".into()),
                        MathExpr::Power {
                            expr: Box::new(MathExpr::Fraction(
                                Box::new(MathExpr::Literal(format!("d {}", 11).into())),
                                Box::new(MathExpr::Literal("dx x^2".into())),
                            )),
                            power: "x^2".into(),
                        }
                    ),
                    MathExpr::Power {
                        expr: Box::new(MathExpr::Literal("x".into())),
                        power: "12".into(),
                    },
                ],
                separator: Some(MathString::single_line(" + ".into())),
            }),
            SurroundType::RoundBrackets,
        )),
        Box::new(MathExpr::Literal("sin x".into())),
    );

    let mut editor = Editor::open(expr);

    let mut stdout = std::io::stdout().into_raw_mode().unwrap();
    let stdin = std::io::stdin();

    for input in stdin.keys() {
        if let Ok(key) = input {
            match key {
                termion::event::Key::Char('q') => break,
                termion::event::Key::Backspace => {
                    editor.remove_back();
                }
                termion::event::Key::Char('/') => {
                    editor.divide();
                }
                termion::event::Key::Char(c) => {}
                _ => continue,
            }
        }
        writeln!(stdout, "{}", editor).unwrap();
        stdout.flush().unwrap();
    }

    Ok(())
}
