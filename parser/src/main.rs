
/*fn tokens_to_ast(tokens : Vec<Token>) {

    for token in tokens {
         match token {
            Token::Identifiers(state) => {

            },
            Token::Keywords(state) => {
                Ok(())
            },
            Token::Operators(state) => {
                Ok(())
            },
            Token::Separators(state) => {
                Ok(())
            },
            _ => {

            }
        };

    }
}*/



use crate::comment_remover::CommentRemover;
use std::fs;
use crate::tokenizer::Tokenizer;

mod comment_remover;
mod tokenizer;

/*enum Token {
    Keywords(String),
    Identifiers(String),
    Operators(String),
    Separators(String),
    Bite(String)
}

const AVAILABLE_OPERATORS: [&str; 11] = [
    "+", "-", "*",
    "^", "/", "//",
    "%", "&&", "||",
    "!", "="
];

const AVAILABLE_SEPARATORS: [&str; 11] = [
    ",",";","{"
    ,"}","(",")"
    ,"[","]", "\"",
    "'", ":"
];

const AVAILABLE_KEYWORDS: [&str; 16] = [
    "for", "while", "if",
    "class", "f", "var",
    "const", "static", "int",
    "bigint", "unt", "bigunt",
    "bool", "float", "double",
    "char"
];

fn contents_to_tokens(content: String) -> Vec<Token> {
    let mut tokens : Vec<Token> = Vec::new();
    let mut tmp = String::new();

    for char in content.split("") {

        if AVAILABLE_KEYWORDS.contains(&tmp.as_str()) {

            if tmp.as_str() != "f" || char == " " {
                tokens.push(Token::Keywords(tmp));
                tmp = String::new();
            }


        }


        if AVAILABLE_OPERATORS.contains(&char) {
            if tmp != "" {
                tokens.push(Token::Identifiers(tmp));
                tmp = String::new();
            }
            tokens.push(Token::Operators(String::from(char)));
        }
        else if AVAILABLE_SEPARATORS.contains(&char) {
            if tmp != "" {
                tokens.push(Token::Identifiers(tmp));
                tmp = String::new();
            }
            tokens.push(Token::Separators(String::from(char)));
        }
        else if char == " " && tmp != "" {
            tokens.push(Token::Identifiers(tmp));
            tmp = String::new();
        }
        else {
            tmp.push_str(char);
            tmp = String::from(tmp.trim());
        }



    }
    tokens
}
*/
fn get_file_content(file_name: &str) -> String {
    let content = fs::read_to_string(file_name).expect("File not read");
    content
}
fn main() {
    let remover : CommentRemover = CommentRemover::new();
    let content = get_file_content("./src/test.rc");
    let result = remover.remove_comments(content);
    let tokenizer = Tokenizer::new(result);
    let result = tokenizer.tokenize();
    println!("{:?}", result);
}

