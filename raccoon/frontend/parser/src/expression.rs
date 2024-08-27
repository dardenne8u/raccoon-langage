use crate::abstract_syntax_tree::{BinaryOperator, PositionWrapper, UnaryOperator};
use lexer::token::LiteralConstantType;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Expression<'a> {
    #[default]
    NoneExpression,
    BinaryExpression {
        left: Box<PositionWrapper<Expression<'a>>>,
        operator: PositionWrapper<BinaryOperator>,
        right: Box<PositionWrapper<Expression<'a>>>,
    },

    UnaryExpression {
        operator: PositionWrapper<UnaryOperator>,
        operand: Box<PositionWrapper<Expression<'a>>>,
    },

    LiteralExpression(LiteralConstantType<'a>),

    IdentifiedExpression {
        identifier: PositionWrapper<String>,
    },

    FunctionCallExpression {
        function_name: PositionWrapper<String>,
        arguments: Vec<PositionWrapper<Expression<'a>>>,
    },
}
