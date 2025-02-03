#![feature(box_into_inner, let_chains, assert_matches, box_patterns, random)]
mod core;
use core::{to_polish, Lexer, Parser};

mod editor;
use editor::Editor;

use std::io::Write;

use termion;
use termion::input::TermRead;
use termion::raw::IntoRawMode;

use env_logger;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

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
    let mut editor = Editor::open(expr);

    let mut stdout = std::io::stdout().into_raw_mode().unwrap();
    let stdin = std::io::stdin();

    write!(stdout, "\r{}\n\r", editor)?;

    for input in stdin.keys() {
        // write!(stdout, "{}", termion::clear::All)?;
        if let Ok(key) = input {
            match key {
                termion::event::Key::Char('q') => break,
                _ => {
                    editor.handle_input(key);
                }
            }
        }

        write!(stdout, "\n\r\n\r")?;
        write!(stdout, "{:?}\n\r", editor.ast)?;

        // writeln!(stdout)?;
        // let str = expr.serialize();

        write!(stdout, "{}\n\r", editor)?;
        // editor.replace_range(cursor_pos..cursor_pos + 1, "");
    }

    Ok(())
}
