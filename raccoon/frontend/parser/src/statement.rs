use crate::abstract_syntax_tree::{PositionWrapper, VariableType};
use crate::expression::Expression;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement<'a> {
    ReturnStatement {
        expression: PositionWrapper<Expression<'a>>,
    },
    ExpressionStatement {
        expression: PositionWrapper<Expression<'a>>,
    },
    VariableDeclarationStatement {
        identifier: PositionWrapper<String>,
        variable_type: PositionWrapper<VariableType>,
        expression: PositionWrapper<Expression<'a>>,
    },
    IfStatement {
        condition: PositionWrapper<Expression<'a>>,
        then_statement: Vec<PositionWrapper<Statement<'a>>>,
        else_statement: Option<Vec<PositionWrapper<Statement<'a>>>>,
    },
}
