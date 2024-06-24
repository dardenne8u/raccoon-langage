use std::fs;


#[derive(PartialEq)] // Add the PartialEq trait
enum Statement {
    Start,
    Slash,
    Star,
    MultiLineComment
}


pub fn parse_comment (content :String) -> String {
    let mut statement = Statement::Start;
    let mut comment = String::new();

    for character in content.chars() {
        match statement {
            Statement::Start => {
                if character == '/' {
                    statement = Statement::Slash;
                }
            },
            Statement::Slash => {
                if character == '*' {
                    statement = Statement::MultiLineComment;
                } else {
                    statement = Statement::Start;
                }
            },
            Statement::MultiLineComment => {
                if character == '*' {
                    statement = Statement::Star;
                }
                comment.push(character);
            },
            Statement::Star => {
                if character == '/' {
                    statement = Statement::Start;
                    comment.remove(comment.len() - 1);
                } else {
                    statement = Statement::MultiLineComment;
                    comment.push(character);
                }
            },
            _ => {
                statement = Statement::Start;
            }
        }
    }
    comment // Add return statement
}


pub fn get_file_content(file_name: &str) -> String {
    let content = fs::read_to_string(file_name).expect("File not read");
    content
}
