use std::fs;
use std::iter::Peekable;
use std::ops::Range;
use std::str::CharIndices;
use crate::lexer::Lexer;
use crate::source_code::{SourceCode, SourcePosition};
use crate::token::TokenKind;

mod lexer;
mod source_code;
mod token;
mod error;

fn get_file_content(file_name: &str) -> String {
    let content = fs::read_to_string(file_name).expect("File not read");
    content
}

fn main() {
    let filename = "./frontend/lexer/src/test.rc";
    let content = get_file_content(filename);
    let source_code = SourceCode {
        source_code: content.to_string(),
        source_name: filename.to_string(),
        new_line_ranges: Vec::new()
    };

    let source_position = SourcePosition {
        line: 1,
        column: 1
    };
    let mut lexer = Lexer {
        source_code: &source_code,
        chars: content.char_indices().peekable(),
        current_position: source_position
    };

    let mut ok = true;
    while ok {
        match lexer.lex() {
            Ok(Val) => {
                if Val.token_kind == TokenKind::EndOfFile {
                    ok = false;
                }
                println!("{:?}", Val)
            },
            Err(Val) => {
                ok = false;
                println!("{:?}", Val)
            }
        }
    }

}
