use std::ops::Range;
use crate::lexer::Keyword;
use crate::source_code::SourcePosition;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier,
    Space,
    Comment,
    Keyword(Keyword),
    LiteralConstant,
    Punctuator(char),
    EndOfFile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'a> {
    pub token_kind: TokenKind,
    pub position_range: Range<SourcePosition>,
    pub lexeme: &'a str,
}
