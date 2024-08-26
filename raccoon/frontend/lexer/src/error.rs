use crate::source_code::{SourceCode, SourcePosition};

#[derive(Debug, Clone)]
pub enum Error<'a> {
    InvalidCharacter {
        position: SourcePosition,
        character: char,
        source_reference: &'a SourceCode,
    },
    UnterminatedMultilineComment {
        multiline_comment_position: SourcePosition,
        source_reference: &'a SourceCode,
    },
}

impl<'a> Error<'a> {
    pub fn print_error(&self) {

    }
}
