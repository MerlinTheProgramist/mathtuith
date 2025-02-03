pub struct BoxStyle {
    pub single_left: Option<char>,
    pub single_right: Option<char>,
    pub border_left: Option<char>,
    pub border_right: Option<char>,
    pub top_left: Option<char>,
    pub bottom_left: Option<char>,
    pub top_right: Option<char>,
    pub bottom_right: Option<char>,
    pub above: Option<char>,
    pub below: Option<char>,
}
impl BoxStyle {
    pub const fn width(&self) -> usize {
        (self.single_left.is_some()
            || self.border_left.is_some()
            || self.top_left.is_some()
            || self.bottom_left.is_some()) as usize
            + (self.single_right.is_some()
                || self.border_right.is_some()
                || self.top_right.is_some()
                || self.bottom_right.is_some()) as usize
    }
}
pub const ROUND_BRACKETS: BoxStyle = BoxStyle {
    single_left: Some('('),
    single_right: Some(')'),
    border_left: Some('('),
    border_right: Some(')'),
    top_left: Some('('),
    bottom_left: Some('('),
    top_right: Some(')'),
    bottom_right: Some(')'),
    above: None,
    below: None,
};
pub const INTEGRAL: BoxStyle = BoxStyle {
    single_left: Some('∫'),
    single_right: Some(' '),
    border_left: Some('⎮'),
    border_right: Some(' '),
    top_left: Some('⌠'),
    bottom_left: Some('⌡'),
    top_right: Some(' '),
    bottom_right: Some(' '),
    above: None,
    below: None,
};
