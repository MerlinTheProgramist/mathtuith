use std::process::Output;

#[derive(Clone)]
pub struct UnicodeString {
    chars_len: usize,
    str: String,
}

impl std::fmt::Display for UnicodeString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.str.fmt(f) // this works with fill, and other formatting options
    }
}
impl std::fmt::Debug for UnicodeString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.str.fmt(f)
    }
}

impl From<&str> for UnicodeString {
    fn from(value: &str) -> Self {
        Self {
            chars_len: value.chars().count(),
            str: value.to_owned(),
        }
    }
}
impl From<String> for UnicodeString {
    fn from(value: String) -> Self {
        Self {
            chars_len: value.chars().count(),
            str: value,
        }
    }
}

impl UnicodeString {
    pub fn repeat(c: char, times: usize) -> Self {
        Self {
            chars_len: times,
            str: std::iter::repeat(c).take(times).collect(),
        }
    }
    pub fn back_padd_to(&mut self, new_len: usize) -> &mut Self {
        self.extend(std::iter::repeat(' ').take(new_len - self.len()));
        self
    }
    pub fn push_str(&mut self, str: &Self) {
        self.chars_len += str.chars_len;
        self.str.push_str(&str.str)
    }
    pub fn insert(&mut self, pos: usize, c: char) {
        self.chars_len += 1;
        self.str.insert(pos, c);
    }
    pub fn push(&mut self, c: char) {
        self.chars_len += 1;
        self.str.push(c);
    }
}

impl FromIterator<char> for UnicodeString {
    fn from_iter<T: IntoIterator<Item = char>>(iter: T) -> Self {
        let mut chars_len = 0;
        let str = iter.into_iter().inspect(|_| chars_len += 1).collect();
        Self { str, chars_len }
    }
}

impl UnicodeString {
    pub fn as_str(&self) -> &str {
        self.str.as_str()
    }
    pub fn chars(&self) -> std::str::Chars {
        self.str.chars()
    }
    pub fn extend<I: Iterator<Item = char>>(&mut self, iter: I) {
        self.str.extend(iter.inspect(|_| self.chars_len += 1));
    }
    pub fn len(&self) -> usize {
        self.chars_len
    }
}

impl std::ops::Add<String> for UnicodeString {
    type Output = Self;

    fn add(self, rhs: String) -> Self::Output {
        Self {
            chars_len: self.chars_len + rhs.chars().count(),
            str: self.str + &rhs,
        }
    }
}
