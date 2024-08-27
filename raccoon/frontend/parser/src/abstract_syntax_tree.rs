use std::ops::Range;

use lexer::source_code::SourcePosition;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionWrapper<T: Clone> {
    pub position: Range<SourcePosition>,
    pub value: T,
}

impl<T: Clone> PositionWrapper<T> {
    pub fn unwrap(&self) -> T {
        self.value.clone()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Asterisk,
    Slash,
    Percent,
    LessThan,
    GreaterThan,
    LessThanEqual,
    GreaterThanEqual,
    Equal,
    NotEqual,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Plus,
    Minus,
    LogicalNot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Identifier(String),
    Array {
        element_type: Box<Type>,
        size: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum VariableType {
    #[default]
    Void,
    Integer,
    Float,
    Double,
}
