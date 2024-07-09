//mod semantic_checker;
mod comment_remover;
mod tokenizer;

use crate::comment_remover::CommentRemover;
use crate::tokenizer::{Token, Tokenizer};
use std::fs;

fn get_file_content(file_name: &str) -> String {
    let content = fs::read_to_string(file_name).expect("File not read");
    content
}
fn main() {
    let content = get_file_content("./src/test.rc");
    let result = CommentRemover::new().remove_comments(content);
    let tokenizer = Tokenizer::new(result);
    let result = tokenizer.tokenize();

    println!("{:?}", result);
}
