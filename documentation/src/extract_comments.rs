use std::fs;

#[derive(PartialEq)]
enum Statement {
    Start,
    Slash,
    Star,
    MultiLineComment,
    EndMultiLineComment,
    CheckIsAFonction,
    Space,
}

pub fn parse_comment(content: String) -> String {
    let mut statement = Statement::Start;
    let mut comment = String::new();
    let mut temp_comment = String::new();

    for character in content.chars() {
        match statement {
            Statement::Start => {
                if character == '/' {
                    statement = Statement::Slash;
                }
            }
            Statement::Slash => {
                if character == '*' {
                    statement = Statement::MultiLineComment;
                    temp_comment.clear(); // Clear temporary comment storage
                } else {
                    statement = Statement::Start;
                }
            }
            Statement::MultiLineComment => {
                if character == '*' {
                    statement = Statement::Star;
                }
                temp_comment.push(character);
            }
            Statement::Star => {
                if character == '/' {
                    statement = Statement::EndMultiLineComment;
                    temp_comment.pop(); // Remove the last '*' from temp_comment
                } else {
                    statement = Statement::MultiLineComment;
                    temp_comment.push(character);
                }
            }
            Statement::EndMultiLineComment => {
                if character == '\n' {
                    statement = Statement::CheckIsAFonction;
                } else {
                    statement = Statement::EndMultiLineComment;
                }
            }
            Statement::CheckIsAFonction => {
                if character == 'f' {
                    statement = Statement::Space;
                } else if !character.is_whitespace() {
                    statement = Statement::Start; // Reset if it's not a function
                }
            }
            Statement::Space => {
                if character == ' ' {
                    comment.push_str(&temp_comment); // Append temp_comment to the final comment
                    statement = Statement::Start;
                } else {
                    statement = Statement::Start;
                }
            }
            _ => {
                statement = Statement::Start;
            }
        }
    }
    comment
}

pub fn get_file_content(file_name: &str) -> String {
    let content = fs::read_to_string(file_name).expect("File not read");
    content
}