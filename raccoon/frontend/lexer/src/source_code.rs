use std::ops::Range;

#[derive(Debug)]
pub struct SourceCode {
    pub source_code: String,
    pub source_name: String,
    pub new_line_ranges: Vec<Range<usize>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SourcePosition {
    pub line: usize,
    pub column: usize,
}
