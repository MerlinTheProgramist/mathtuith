/* This file will contain the user input parser for
/ and generating live preview of the expression
/
/ maybe also Cursor for traversing the tree structure and editing it
*/
#[derive(Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub enum TokenType {
    // single character tokens:
    LeftParen, RightParen, LeftBrace, RightBrace, LeftCurlyBracket, RightCurlyBracket,
    Comma, Dot, Minus, Plus, Hat, Slash, Star, Equal,

    // one or two character tokens:
    Greater, GreaterEqual, Less, LessEqual,

    // literals:
    Identifier(String), Number(f32),

    // keywords
    Sin, Cos, Tan, Ctg, Integral,

    EOF
}

#[derive(Eq, PartialEq)]
pub struct LexerError {
    message: String,
    pos: usize,
}

impl std::fmt::Debug for LexerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "LexerError: \"{}\" at position {}.",
            self.message, self.pos
        )
    }
}

pub struct Lexer {
    source: String,
    characters: Vec<char>,
    tokens: Vec<TokenType>,
    start: usize,
    current: usize,
    line: usize,
}

impl Lexer {
    pub fn new(source: String) -> Self {
        Self {
            characters: source.chars().collect(),
            source,
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 0,
        }
    }
    fn is_at_end(&self) -> bool {
        self.current >= self.characters.len()
    }
    fn peek(&self) -> char {
        *self.characters.get(self.current).unwrap_or(&'\0')
    }
    fn peek_next(&self) -> char {
        *self.characters.get(self.current + 1).unwrap_or(&'\0')
    }
    fn advance(&mut self) -> Option<&char> {
        let ret = self.characters.get(self.current);
        self.current += 1;
        ret
    }
    fn next_eq(&mut self, c: char) -> bool {
        self.characters.get(self.current).is_some_and(|x| *x == c)
    }
    fn scan_token(&mut self, c: char) -> Result<(), LexerError> {
        use TokenType::*;
        let token = match c {
            '(' => LeftParen,
            ')' => RightParen,
            '[' => LeftBrace,
            ']' => RightBrace,
            '{' => LeftCurlyBracket,
            '}' => RightCurlyBracket,
            ',' => Comma,
            '.' => Dot,
            '-' => Minus,
            '+' => Plus,
            '^' => Hat,
            '/' => Slash,
            '*' => Star,
            '=' => Equal,

            '>' => {
                if self.next_eq('=') {
                    GreaterEqual
                } else {
                    Greater
                }
            }
            '<' => {
                if self.next_eq('=') {
                    LessEqual
                } else {
                    Less
                }
            }

            // ignore whitespace
            ' ' | '\r' | '\t' => return Ok(()),

            _ => {
                if c.is_digit(10) {
                    self.number()
                } else if c.is_alphabetic() {
                    self.identifier()
                } else {
                    return Err(LexerError {
                        message: "unexpected token".to_string(),
                        pos: self.current,
                    });
                }
            }
        };
        self.tokens.push(token);
        Ok(())
    }
    pub fn scan_tokens(mut self) -> Result<Vec<TokenType>, LexerError> {
        while let Some(&c) = self.advance() {
            self.scan_token(c)?;
            self.start = self.current;
        }
        self.tokens.push(TokenType::EOF);
        Ok(self.tokens)
    }

    fn number(&mut self) -> TokenType {
        while self.peek().is_digit(10) {
            self.advance();
        }
        if self.peek() == '.' && self.peek_next().is_digit(10) {
            self.advance();
            while self.peek().is_digit(10) {
                self.advance();
            }
        }

        TokenType::Number(self.source[self.start..self.current].parse().unwrap())
    }

    fn identifier(&mut self) -> TokenType {
        while self.peek() == '_' || self.peek().is_alphanumeric() {
            self.advance();
        }
        let ident = self.source[self.start..self.current].to_owned();
        Self::keywords(&ident).unwrap_or(TokenType::Identifier(ident))
    }
    fn keywords(s: &str) -> Option<TokenType> {
        use TokenType::*;
        Some(match s.to_lowercase().as_str() {
            "sin" => Sin,
            "cos" => Cos,
            "tan" => Tan,
            "int" => Integral,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct() {
        use TokenType::*;
        let lexer = Lexer::new("(a + b) / Cos c".to_owned());
        assert_eq!(
            lexer.scan_tokens(),
            Ok(vec![
                LeftParen,
                Identifier("a".to_owned()),
                Plus,
                Identifier("b".to_owned()),
                RightParen,
                Slash,
                Cos,
                Identifier("c".to_owned()),
                EOF
            ])
        );
    }
    #[test]
    fn error() {
        use TokenType::*;
        let lexer = Lexer::new("(a + b) / &".to_owned());
        assert!(lexer.scan_tokens().is_err());
    }
}
