use std::{
    collections::VecDeque,
    fmt::{Debug, Display},
};

use super::{
    math_expr::{MathExpr, Operator, UnaryOperator},
    style,
    unicode_string::UnicodeString,
    BoxStyle, SurroundType,
};

#[derive(Clone, Default)]
pub struct MathString {
    pub lines: VecDeque<UnicodeString>,
    pub expr_height: usize,
    pub expr_width: usize,
}

impl Display for MathString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.lines
            .iter()
            .try_for_each(|line| write!(f, "{}\n\r", line))
    }
}
impl Debug for MathString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "\"{}\" height={}, width={}",
            self,
            self.height(),
            self.expr_width
        )
    }
}

impl Into<MathString> for &'static str {
    fn into(self) -> MathString {
        MathString::single_line(self.into())
    }
}

trait MultiLineString {
    fn height(&self) -> usize;
    fn width(&self) -> usize;
    fn iter_lines(self) -> impl Iterator<Item = UnicodeString>;
}

impl FromIterator<MathString> for MathString {
    fn from_iter<T: IntoIterator<Item = MathString>>(iter: T) -> Self {
        iter.into_iter()
            .reduce(|acc, e| acc.push_right(e))
            .unwrap_or_default()
    }
}

impl MultiLineString for MathString {
    fn height(&self) -> usize {
        self.lines.len()
    }
    // fn max_width(&self) -> usize {
    // WARNING: this could have broken things, return to the latter if so
    // self.lines.iter().map(|l| l.len()).max().unwrap_or(0)
    // self.lines.get(0).map_or(0, |l| l.chars().count())
    // self.expr_width
    // }
    fn width(&self) -> usize {
        self.expr_width
    }
    fn iter_lines(self) -> impl Iterator<Item = UnicodeString> {
        self.lines.into_iter()
    }
}

impl MultiLineString for &'static str {
    fn height(&self) -> usize {
        1
    }
    fn width(&self) -> usize {
        self.chars().count()
    }

    fn iter_lines(self) -> impl Iterator<Item = UnicodeString> {
        std::iter::once(UnicodeString::from(self))
    }
}

impl MathString {
    // fn align_lines(&mut self) {
    //     let max_width = self.max_width();
    //     for line in &mut self.lines {
    //         let line_len = line.chars().count();
    //         line.extend(std::iter::repeat(' ').take(max_width - line_len));
    //     }
    // }
    pub fn single_line(str: UnicodeString) -> Self {
        Self {
            expr_width: str.len(),
            lines: VecDeque::from([str.into()]),
            expr_height: 1,
        }
    }
    fn push_right(mut self, extension: impl MultiLineString) -> Self {
        // adjust height to match with extension
        let blank_fill = UnicodeString::repeat(' ', self.expr_width);
        while self.height() < extension.height() {
            self.lines.push_front(blank_fill.clone());
            self.lines.push_back(blank_fill.clone());
        }

        // calculate center of self where to insert the new string
        let position = self.height() / 2 - extension.height() / 2;

        // calculate max width of the lines in front of the new extension
        // let max_width_before = self
        //     .lines
        //     .iter()
        //     .skip(position)
        //     .take(extension.height())
        //     .map(|l| l.len())
        //     .max()
        //     .unwrap_or(0);
        // insert the following lines starting from `position`
        self.expr_width += extension.width();

        self.lines
            .iter_mut()
            .skip(position)
            .zip(extension.iter_lines())
            .for_each(|(rhs, ext)| {
                rhs /* .back_padd_to(max_width_before) */
                    .push_ustr(&ext)
            });

        // adjust width
        return self;
    }

    pub fn push_super(&mut self, expr: &MathString) {
        if expr.height() > 1 {
            unimplemented!("power can't be a multiline mathstring yet")
        }
        if self.expr_height == 1 {
            const NUMERIC_SUPERSCRIPT: [char; 10] =
                ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
            let try_superscript = expr.lines[0]
                .chars()
                .map(|c| c.to_digit(10).map(|n| NUMERIC_SUPERSCRIPT[n as usize]))
                .collect::<Option<UnicodeString>>();
            if let Some(superscript) = try_superscript {
                self.lines.get_mut(0).unwrap().push_ustr(&superscript);
                // self.expr_width += expr.len();
            } else {
                let superscript_alternative = Into::<UnicodeString>::into(format!("^ {}", expr));
                self.lines
                    .get_mut(0)
                    .unwrap()
                    .push_ustr(&superscript_alternative);
                // self.expr_width += superscript_alternative.len();
            }
        } else {
            // i'am multiline expression
            let power = Into::<UnicodeString>::into(format!("^ {}", expr));
            self.lines.get_mut(0).unwrap().push_ustr(&power);
            // self.expr_width += power.len();

            // let filler = std::iter::repeat(' ').take(power.len()).collect::<String>();
            // for line in self.lines.iter_mut().skip(1) {
            //     line.push_str(&filler);
            // }
        }
    }
    pub fn adjust_width(&mut self, new_width: usize) {
        let padd_before = (new_width - self.expr_width + 1) / 2;
        let padd_after = (new_width - self.expr_width) / 2;
        for line in &mut self.lines {
            line.insert_str(0, &" ".repeat(padd_before));
            line.push_str(&" ".repeat(padd_after));
            // format!("{:^width$}", line, width = new_width).into();
        }
        self.expr_width = new_width;
    }
    pub fn add_brackets(&mut self) {
        for line in &mut self.lines {
            *line = format!("({})", line).into();
        }
        // self.expr_width += 2;
    }
    pub fn draw_box(&mut self, style: &'static BoxStyle) {
        self.expr_width += style.width();
        // self.align_lines();
        if self.height() == 1 {
            let line = self.lines.get_mut(0).unwrap();
            style.single_left.map(|c| line.insert(0, c));
            style.single_right.map(|c| line.push(c));
        } else if self.height() > 1 {
            // top row
            self.lines.front_mut().map(|top| {
                style.top_left.map(|c| top.insert(0, c));
                style.top_right.map(|c| top.push(c));
            });
            // middle rows
            self.lines.range_mut(1..self.height() - 1).for_each(|mid| {
                style.border_left.map(|c| mid.insert(0, c));
                style.bottom_right.map(|c| mid.push(c));
            });
            // bottom row
            self.lines.back_mut().map(|top| {
                style.bottom_left.map(|c| top.insert(0, c));
                style.bottom_right.map(|c| top.push(c));
            });
        }
        // THERE WILL BE PROBABLY A PROBLE IN RENDERING SQRT
        // above
        style.above.map(|c| {
            self.lines
                .push_front(UnicodeString::repeat(c, self.expr_width))
        });
        // below
        style.below.map(|c| {
            self.lines
                .push_back(UnicodeString::repeat(c, self.expr_width))
        });
    }
    pub fn new_fraction(mut nominator: Self, mut denominator: Self) -> Self {
        if nominator.expr_width < denominator.expr_width {
            nominator.adjust_width(denominator.expr_width);
        } else {
            denominator.adjust_width(nominator.expr_width);
        }
        debug_assert_eq!(nominator.expr_width, denominator.expr_width);
        nominator
            .lines
            .push_back("-".repeat(nominator.expr_width).into());
        nominator.lines.extend(denominator.lines);
        nominator
    }
}

impl MathExpr {
    pub fn serialize(&self) -> MathString {
        let str = match &self {
            MathExpr::Binary(nominator, Operator::Fraction, denominator) => {
                MathString::new_fraction(nominator.serialize(), denominator.serialize())
            }
            MathExpr::Binary(expr, Operator::Integral, respect_to) => {
                let mut expr_str = expr.serialize();
                expr_str.draw_box(&style::INTEGRAL);
                expr_str.push_right("d").push_right(respect_to.serialize())
            }
            MathExpr::Literal(literal) => MathString::single_line(literal.clone()),
            MathExpr::Binary(expr, Operator::Power, power) => {
                let mut expr_str = expr.serialize();
                if !matches!(**expr, MathExpr::Literal(_)) {
                    expr_str.add_brackets();
                }
                expr_str.push_super(&power.serialize());
                return expr_str;
            }
            // MathExpr::Unary(UnaryOperator::Negation, expr) => {
            //     let serialized = MathString::single_line("-".into());
            //     serialized.push_right(expr.serialize())
            // }
            MathExpr::Blank => MathString::single_line("_".into()),
            // MathExpr::Binary(left, operator, right) => {
            //     let left_str = left.serialize();
            //     let right_str = right.serialize();
            //     match operator {
            //         // Operator::Plus => left_str.push_right("+"),
            //         // Operator::Minus => left_str.push_right("-"),
            //         // Operator::Division => left_str.push_right("/"),
            //         // Operator::Mult => left_str.push_right("*"),
            //         _ => panic!(""),
            //     }
            //     .push_right(right_str)
            // if let Some(&ref first) = exprs_iter.next() {
            //     exprs_iter.fold(first.serialize(), |mut acc, expr| {
            //         if let Some(sep) = separator {
            //             acc.push_right(&sep);
            //         }
            //         acc.push_right(&expr.serialize());
            //         acc
            //     })
            // } else {
            //     MathString::default()
            // }
            // }
            MathExpr::Unary(UnaryOperator::Surround(surround), expr) => match surround {
                SurroundType::RoundBrackets => {
                    let mut serialized = expr.serialize();
                    serialized.draw_box(&style::ROUND_BRACKETS);
                    serialized
                }

                SurroundType::SquareBrackets => todo!(),
                SurroundType::CurlyBrackets => todo!(),
                SurroundType::Pipes => todo!(),
                SurroundType::DoublePipes => todo!(),
                SurroundType::SquareRoot => todo!(),
            },
            MathExpr::Unary(UnaryOperator::Cursor(pos), expr) => match &**expr {
                MathExpr::Literal(literal) => {
                    let mut literal = literal.clone();
                    literal.insert_ustr(*pos, UnicodeString::make_cursor());
                    MathString::single_line(literal)
                }
                expr => {
                    let cursor = MathString::single_line(UnicodeString::make_cursor());
                    cursor.push_right(expr.serialize())
                }
            },
            MathExpr::List(exprs) => exprs.iter().map(|e| e.serialize()).collect(),
            _ => unimplemented!(),
        };
        str
        // MathString::single_line(UnicodeString::new_formatting(
        //     termion::color::AnsiValue(std::random::random()).fg_string(),
        // ))
        // .push_right(str)
        // .push_right(MathString::single_line(UnicodeString::new_formatting(
        //     termion::color::Reset.fg_str(),
        // )))
    }
}
