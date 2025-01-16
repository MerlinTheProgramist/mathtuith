use std::{
    collections::VecDeque,
    fmt::{Debug, Display},
};

use super::{
    math_expr::{BoxStyle, MathExpr, Operator, UnaryOpeartor},
    unicode_string::UnicodeString,
    MathExprNode, MathString, SurroundType,
};

impl Display for MathString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.lines.iter().try_for_each(|line| {
            Display::fmt(&line, f)?;
            write!(f, "\n\r")
        })
    }
}
impl Debug for MathString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\"\n")?;
        Display::fmt(&self, f)?;
        write!(f, "\"\n")?;
        writeln!(f, "height={}, width={}", self.height(), self.max_width())
    }
}

impl Into<MathString> for &'static str {
    fn into(self) -> MathString {
        MathString::single_line(self.into())
    }
}

trait MultiLineString {
    fn height(&self) -> usize;
    fn max_width(&self) -> usize;
    fn iter_lines(self) -> impl Iterator<Item = UnicodeString>;
}

impl MultiLineString for MathString {
    fn height(&self) -> usize {
        self.lines.len()
    }
    fn max_width(&self) -> usize {
        // WARNING: this could have broken things, return to the latter if so
        self.lines.iter().map(|l| l.len()).max().unwrap_or(0)
        // self.lines.get(0).map_or(0, |l| l.chars().count())
    }
    fn iter_lines(self) -> impl Iterator<Item = UnicodeString> {
        self.lines.into_iter()
    }
}

impl MultiLineString for &'static str {
    fn height(&self) -> usize {
        1
    }
    fn max_width(&self) -> usize {
        self.chars().count()
    }

    fn iter_lines(self) -> impl Iterator<Item = UnicodeString> {
        std::iter::once(UnicodeString::from(self))
    }
}

impl MathString {
    fn align_lines(&mut self) {
        let max_width = self.max_width();
        for line in &mut self.lines {
            let line_len = line.chars().count();
            line.extend(std::iter::repeat(' ').take(max_width - line_len));
        }
    }
    pub fn single_line(str: UnicodeString) -> Self {
        Self {
            // expr_width: str.len(),
            lines: VecDeque::from([str.into()]),
            expr_height: 1,
        }
    }
    fn push_right(&mut self, extension: impl MultiLineString) -> &mut Self {
        // adjust height to match with extension
        let blank_fill = UnicodeString::repeat(' ', self.max_width());
        while self.height() < extension.height() {
            self.lines.push_front(blank_fill.clone());
            self.lines.push_back(blank_fill.clone());
        }

        // calculate center of self where to insert the new string
        let position = self.height() / 2 - extension.height() / 2;

        // calculate max width of the lines in front of the new extension
        let max_width_before = self
            .lines
            .iter()
            .skip(position)
            .take(extension.height())
            .map(|l| l.len())
            .max()
            .unwrap_or(0);
        // insert the following lines starting from `position`
        self.lines
            .iter_mut()
            .skip(position)
            .zip(extension.iter_lines())
            .for_each(|(rhs, ext)| rhs.back_padd_to(max_width_before).push_str(&ext));

        // adjust width
        // self.expr_width += extension.max_width();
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
                self.lines.get_mut(0).unwrap().push_str(&superscript);
                // self.expr_width += expr.len();
            } else {
                let superscript_alternative = Into::<UnicodeString>::into(format!("^ {}", expr));
                self.lines
                    .get_mut(0)
                    .unwrap()
                    .push_str(&superscript_alternative);
                // self.expr_width += superscript_alternative.len();
            }
        } else {
            // i'am multiline expression
            let power = Into::<UnicodeString>::into(format!("^ {}", expr));
            self.lines.get_mut(0).unwrap().push_str(&power);
            // self.expr_width += power.len();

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
            *line = format!("{:^width$}", line, width = new_width).into();
            // line.insert_str(0, &pre_fill);
        }
        // self.expr_width = new_width;
    }
    pub fn add_brackets(&mut self) {
        for line in &mut self.lines {
            *line = format!("({})", line).into();
        }
        // self.expr_width += 2;
    }
    pub fn draw_box(&mut self, style: &'static BoxStyle) {
        self.align_lines();
        if self.height() == 1 {
            let line = self.lines.get_mut(0).unwrap();
            line.insert(0, style.single_left);
            line.push(style.single_right);
        } else if self.height() > 1 {
            // top row
            self.lines.front_mut().map(|top| {
                top.insert(0, style.top_left);
                top.push(style.top_right)
            });
            // middle rows
            self.lines.range_mut(1..self.height() - 1).for_each(|mid| {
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

impl MathExprNode {
    pub fn serialize(&self) -> MathString {
        self.expr_type.serialize()
    }
}

impl MathExpr {
    pub fn serialize(&self) -> MathString {
        let str = match &self {
            MathExpr::Binary(nominator, Operator::Fraction, denominator) => {
                let mut nominator_str = nominator.serialize();
                let mut denominator_str = denominator.serialize();
                if nominator_str.max_width() < denominator_str.max_width() {
                    nominator_str.adjust_width(denominator_str.max_width());
                } else {
                    denominator_str.adjust_width(nominator_str.max_width());
                }
                debug_assert_eq!(nominator_str.max_width(), denominator_str.max_width());
                nominator_str.lines.push_back(
                    std::iter::repeat('-')
                        .take(nominator_str.max_width())
                        .collect(),
                );
                nominator_str.lines.extend(denominator_str.lines);
                nominator_str
            }
            MathExpr::Binary(expr, Operator::Integral, respect_to) => {
                let mut expr_str = expr.serialize();
                const ITEGRAL_STYLE: BoxStyle = BoxStyle {
                    single_left: '∫',
                    single_right: ' ',
                    border_left: '⎮',
                    border_right: ' ',
                    top_left: '⌠',
                    bottom_left: '⌡',
                    top_right: ' ',
                    bottom_right: ' ',
                };
                expr_str.draw_box(&ITEGRAL_STYLE);
                expr_str.push_right("d");
                expr_str.push_right(respect_to.serialize());
                expr_str
            }
            MathExpr::Literal(literal) => MathString::single_line(literal.clone()),
            MathExpr::Binary(expr, Operator::Power, power) => {
                let mut expr_str = expr.serialize();
                if !matches!(expr.expr_type, MathExpr::Literal(_)) {
                    expr_str.add_brackets();
                }
                expr_str.push_super(&power.serialize());
                return expr_str;
            }
            MathExpr::Unary(UnaryOpeartor::Negation, expr) => {
                let mut serialized = MathString::single_line("-".into());
                serialized.push_right(expr.serialize());
                serialized
            }
            MathExpr::Blank => MathString::single_line("_".into()),
            MathExpr::Binary(left, operator, right) => {
                let mut left_str = left.serialize();
                let right_str = right.serialize();
                match operator {
                    Operator::Plus => left_str.push_right("+"),
                    Operator::Minus => left_str.push_right("-"),
                    Operator::Division => left_str.push_right("/"),
                    Operator::Mult => left_str.push_right("*"),
                    _ => panic!(""),
                };
                left_str.push_right(right_str);
                left_str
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
            }
            MathExpr::Unary(UnaryOpeartor::Surround(surround), expr) => match surround {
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
        };
        // println!("{:?}", str);
        str
    }
}
