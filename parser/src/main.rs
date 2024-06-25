use crate::comment_remover::CommentRemover;
use std::fs;
use crate::tokenizer::Tokenizer;
mod comment_remover;
mod tokenizer;
mod AST;

fn get_file_content(file_name: &str) -> String {
    let content = fs::read_to_string(file_name).expect("File not read");
    content
}
fn main() {
    let content = get_file_content("./src/test.rc");
    let result = CommentRemover::new().remove_comments(content);
    let result = Tokenizer::new(result).tokenize();
    let result = AST::AST::new(result).convert_to_ast();
    println!("{:?}", result);
}
