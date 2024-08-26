use crate::abstract_syntax_tree::{PositionWrapper, Type};
use crate::statement::Statement;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration<'a> {
    FunctionDeclaration {
        function_name: PositionWrapper<String>,
        parameters: Vec<PositionWrapper<String>>,
        return_type: PositionWrapper<Type>,
        body: Vec<PositionWrapper<Statement<'a>>>,
    },
}
