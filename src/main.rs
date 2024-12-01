use std::{collections::VecDeque, fmt::Display, io};

#[derive(Default)]
struct MathString {
    lines: VecDeque<String>,
    expr_height: usize,
    expr_width: usize,
}

impl Display for MathString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.lines
            .iter()
            .try_for_each(|line| writeln!(f, "{}", line))
    }
}

struct BoxStyle {
    single_left: char,
    single_right: char,
    border_left: char,
    border_right: char,
    top_left: char,
    bottom_left: char,
    top_right: char,
    bottom_right: char,
}

impl MathString {
    fn align_lines(&mut self) {
        for line in &mut self.lines {
            let line_len = line.chars().count();
            line.extend(std::iter::repeat(' ').take(self.expr_width - line_len));
        }
    }
    pub fn single_line(str: String) -> Self {
        Self {
            expr_width: str.chars().count(),
            lines: VecDeque::from([str]),
            expr_height: 1,
        }
    }
    pub fn total_height(&self) -> usize {
        self.lines.len()
    }
    pub fn width(&self) -> usize {
        // println!("{}", self);
        self.lines.get(0).map_or(0, |l| l.chars().count())
    }
    pub fn push_right(&mut self, expr: &MathString) {
        // adjust all lines
        let blank_fill = std::iter::repeat(' ')
            .take(self.width())
            .collect::<String>();
        while self.total_height() < expr.total_height() {
            self.lines.push_front(blank_fill.clone());
            self.lines.push_back(blank_fill.clone());
        }

        let position = self.total_height() / 2 - expr.total_height() / 2;
        for (out, add) in self.lines.iter_mut().skip(position).zip(expr.lines.iter()) {
            out.push_str(add);
        }

        self.expr_width += expr.expr_width;
    }

    pub fn push_super(&mut self, expr: &String) {
        if self.expr_height == 1 {
            const NUMERIC_SUPERSCRIPT: [char; 10] =
                ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
            let superscript = expr
                .chars()
                .map_while(|c| c.to_digit(10).map(|n| NUMERIC_SUPERSCRIPT[n as usize]))
                .collect::<String>();
            if superscript.chars().count() == expr.len() {
                *self.lines.get_mut(0).unwrap() += &superscript;
                self.expr_width += expr.len();
            } else {
                let superscript_alternative = format!("^ {}", expr.as_str());
                *self.lines.get_mut(0).unwrap() += &superscript_alternative;
                self.expr_width += superscript_alternative.len();
            }
        } else {
            // i'am multiline expression
            let power = format!("^ {}", expr.as_str());
            *self.lines.get_mut(0).unwrap() += &power;
            self.expr_width += power.len();

            // let filler = std::iter::repeat(' ').take(power.len()).collect::<String>();
            // for line in self.lines.iter_mut().skip(1) {
            //     line.push_str(&filler);
            // }
        }
    }
    pub fn adjust_width(&mut self, new_width: usize) {
        // let pre_fill = std::iter::repeat(' ').take((new_width - self.width())/2).collect::<String>();
        // let post_fill = std::iter::repeat(' ').take(new_width - pre_fill.len()).collect::<String>();
        for line in &mut self.lines {
            *line = format!("{:^width$}", line.clone(), width = new_width);
            // line.insert_str(0, &pre_fill);
        }
    }
    pub fn add_brackets(&mut self) {
        for line in &mut self.lines {
            *line = format!("({})", line.clone());
        }
    }
    pub fn draw_box(&mut self, style: &'static BoxStyle) {
        self.align_lines();
        if self.total_height() == 1 {
            let line = self.lines.get_mut(0).unwrap();
            line.insert(0, style.single_left);
            line.push(style.single_right);
        } else if self.total_height() > 1 {
            // top row
            self.lines.front_mut().map(|top| {
                top.insert(0, style.top_left);
                top.push(style.top_right)
            });
            // middle rows
            self.lines
                .range_mut(1..self.total_height() - 1)
                .for_each(|mid| {
                    mid.insert(0, style.border_left);
                    mid.push(style.border_right);
                });
            // bottom row
            self.lines.back_mut().map(|top| {
                top.insert(0, style.bottom_left);
                top.push(style.bottom_right)
            });
        }
    }
}

enum SurroundType {
    RoundBrackets,  // ( )
    SquareBrackets, // [ ]
    CurlyBrackets,  // { }
    Pipes,          // | |
    DoublePipes,    // || ||
                    // AngleBrackets,
}

enum MathExpr {
    Fraction(Box<MathExpr>, Box<MathExpr>),
    Literal(String),
    Power {
        expr: Box<MathExpr>,
        power: String,
    },
    Negation(Box<MathExpr>),
    Blank,
    Series {
        expressions: Vec<MathExpr>,
        separator: Option<MathString>,
    },
    Surround(Box<MathExpr>, SurroundType),
    Integral(Box<MathExpr>),
}

macro_rules! combine_expr {
    ($($expr:expr),+) => {
        MathExpr::Series {
            expressions: vec![$($expr),+],
            separator: None,
        }
    };
}

impl MathExpr {
    fn serialize(&self) -> MathString {
        match self {
            MathExpr::Fraction(nominator, denominator) => {
                let mut nominator_str = nominator.serialize();
                let mut denominator_str = denominator.serialize();
                if nominator_str.width() < denominator_str.width() {
                    nominator_str.adjust_width(denominator_str.width());
                } else {
                    denominator_str.adjust_width(nominator_str.width());
                }
                nominator_str.lines.push_back(
                    std::iter::repeat('-')
                        .take(nominator_str.width())
                        .collect::<String>(),
                );
                nominator_str.lines.extend(denominator_str.lines);
                nominator_str
            }
            MathExpr::Literal(literal) => MathString::single_line(literal.clone()),
            MathExpr::Power { expr, power } => {
                let mut expr_str = expr.serialize();
                if !matches!(**expr, MathExpr::Literal(_)) {
                    expr_str.add_brackets();
                }
                expr_str.push_super(power);
                return expr_str;
            }
            MathExpr::Negation(expr) => {
                let mut serialized = MathString::single_line("-".to_owned());
                serialized.push_right(&expr.serialize());
                serialized
            }
            MathExpr::Blank => MathString::single_line("_".to_owned()),
            MathExpr::Series {
                expressions,
                separator,
            } => {
                let mut exprs_iter = expressions.iter();
                if let Some(&ref first) = exprs_iter.next() {
                    exprs_iter.fold(first.serialize(), move |mut acc, expr| {
                        if let Some(sep) = separator {
                            acc.push_right(sep);
                        }
                        acc.push_right(&expr.serialize());
                        acc
                    })
                } else {
                    MathString::default()
                }
            }
            MathExpr::Integral(_) => todo!(),
            MathExpr::Surround(expr, surround) => match surround {
                SurroundType::RoundBrackets => {
                    const STYLE: BoxStyle = BoxStyle {
                        single_left: '(',
                        single_right: ')',
                        border_left: '(',
                        border_right: ')',
                        top_left: '(',
                        bottom_left: '(',
                        top_right: ')',
                        bottom_right: ')',
                    };
                    let mut serialized = expr.serialize();
                    serialized.draw_box(&STYLE);
                    serialized
                }

                SurroundType::SquareBrackets => todo!(),
                SurroundType::CurlyBrackets => todo!(),
                SurroundType::Pipes => todo!(),
                SurroundType::DoublePipes => todo!(),
            },
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // let expression = MathExpr::None;
    // for line in io::stdin().lines() {
    //     match line? {
    //         _ => panic!("unknonw symbol"),
    //     }
    // }

    let expr = MathExpr::Fraction(
        Box::new(MathExpr::Surround(
            Box::new(MathExpr::Series {
                expressions: vec![
                    combine_expr!(
                        MathExpr::Literal("arctan".to_owned()),
                        MathExpr::Power {
                            expr: Box::new(MathExpr::Fraction(
                                Box::new(MathExpr::Literal("d ".to_owned() + &11.to_string())),
                                Box::new(MathExpr::Literal("dx x^2".to_owned())),
                            )),
                            power: "x^2".to_owned(),
                        }
                    ),
                    MathExpr::Power {
                        expr: Box::new(MathExpr::Literal("x".to_owned())),
                        power: "12".to_owned(),
                    },
                ],
                separator: Some(MathString::single_line(" + ".to_owned())),
            }),
            SurroundType::RoundBrackets,
        )),
        Box::new(MathExpr::Literal("sin x".to_owned())),
    );
    let math_str = expr.serialize();
    println!("{}", math_str);

    Ok(())
}
