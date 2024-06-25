use crate::tokenizer::Token;
pub struct AST {
    tokens : Vec<Token>
}

impl AST {
    pub fn new(tokens: Vec<Token>) -> AST {
        AST {
            tokens
        }
    }

    pub fn convert_to_ast(mut self) -> i32 {
        todo!("Convert tokens to AST")
    }


}
