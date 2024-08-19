use lexer::token::LiteralConstantType;
use crate::abstract_syntax_tree::{BinaryOperator, PositionWrapper, UnaryOperator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression<'a> {
    BinaryExpression {
        left: Box<PositionWrapper<Expression<'a>>>,
        operator: PositionWrapper<BinaryOperator>,
        right: Box<PositionWrapper<Expression<'a>>>
    },

    UnaryExpression {
        operator: PositionWrapper<UnaryOperator>,
        operand: Box<PositionWrapper<Expression<'a>>>
    },

    LiteralExpression(LiteralConstantType<'a>),

    IdentifiedExpression {
        identifier: PositionWrapper<String>,
    },

    FunctionCallExpression {
        function_name: PositionWrapper<String>,
        arguments: Vec<PositionWrapper<Expression<'a>>>
    }
}
