use std::fs;
use trees::{tr, Tree};

#[derive(Debug)]
enum Token {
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


fn get_file_content(file_name: &str) -> String {
    let content = fs::read_to_string(file_name).expect("File not read");
    content
}

enum Statement {
    Start,
    Slash,
    SingleLineComment,
    MultiLineComment,
    Star,
    InString,
    AntiSlashString
}

fn remove_comment_from_content(content: String) -> String {
    let mut state = Statement::Start;
    let mut formatted = String::new();
    for char in content.split("") {
        match state {
            Statement::Start => match char {
                "/" => {
                    state = Statement::Slash;
                }
                "\"" => {
                    state = Statement::InString;
                    formatted.push_str(char);
                }
                _ => {
                    formatted.push_str(char);
                }
            },
            Statement::Slash => match char {
                "/" => {
                    state = Statement::SingleLineComment;
                }
                "*" => {
                    state = Statement::MultiLineComment;
                }
                _ => {
                    state = Statement::Start;
                    formatted.push_str("/");
                    formatted.push_str(char);
                }
            },
            Statement::SingleLineComment => match char {
                "\n" => state = Statement::Start,
                _ => {}
            },
            Statement::MultiLineComment => match char {
                "*" => state = Statement::Star,
                _ => {}
            },
            Statement::Star => match char {
                "/" => state = Statement::Start,
                "*" => {}
                &_ => state = Statement::MultiLineComment
            },
            Statement::InString => match char {
                "\"" => {
                    state = Statement::Start;
                    formatted.push_str(char);
                },
                "\\" => {
                    state = Statement::AntiSlashString;
                    formatted.push_str(char);
                }
                &_ => formatted.push_str(char),
            },
            Statement::AntiSlashString => {
                state = Statement::InString;
                formatted.push_str(char);
            }
        }
    }
    formatted
}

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


fn main() {
    let mut content = get_file_content("./src/test.rc");
    content = remove_comment_from_content(content);

    println!("{content}");
    let tokens = contents_to_tokens(content);
    println!("{:?}", tokens);

    let tree = Tree::<i32>::from_tuple((0, (1,(5,6,7),3), (2,3,4)));
    println!("{}", tree.iter().count());
}
