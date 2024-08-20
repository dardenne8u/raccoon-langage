use std::ops::Range;
use crate::error::Error;
use crate::lexer::Keyword;
use crate::source_code::SourcePosition;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiteralConstantType<'a> {
    Integer {
        value: &'a str,
        literal_suffix: Option<&'a str>
    },
    Float {
        value: &'a str,
        literal_suffix: Option<&'a str>
    },
    Boolean(bool)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind<'a> {
    Identifier,
    Space,
    Comment,
    Keyword(Keyword),
    LiteralConstant(LiteralConstantType<'a>),
    Punctuator(char),
    EndOfFile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'a> {
    pub token_kind: TokenKind<'a>,
    pub position_range: Range<SourcePosition>,
    pub lexeme: &'a str,
}

impl<'a> Token<'a> {
    pub fn is_significant_token(&self) -> bool {
        match self.token_kind {
            TokenKind::Space | TokenKind::Comment => false,
            _ => true,
        }
    }

}
