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
                } else if character == ' ' {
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

#[derive(Debug)]
enum StatementJson {
    Start,
    CheckTag,
    ReadValue,
}

pub fn generate_json(content: String) -> String {
    let mut json = String::new();
    let mut statement = StatementJson::Start;
    let mut temp_line = String::new();

    for character in content.chars() {
        match statement {
            StatementJson::Start => {
                if character == '@' {
                    statement = StatementJson::CheckTag;
                }
            }
            StatementJson::CheckTag => {
                if character.is_alphabetic() {
                    temp_line.push(character);
                } else {
                    if temp_line == "name" {
                        json.push_str("{\n");
                        json.push_str("\"name\": \"");
                        statement = StatementJson::ReadValue;
                    } else if temp_line == "param" {
                        json.push_str("\"param\": \"");
                        statement = StatementJson::ReadValue;
                    } else if temp_line == "return" {
                        json.push_str("\"return\": \"");
                        statement = StatementJson::ReadValue;
                    } else if temp_line == "example" {
                        json.push_str("\"example\": \"");
                        statement = StatementJson::ReadValue;
                    } else {
                        statement = StatementJson::Start;
                    }
                    temp_line.clear();
                }
            }
            StatementJson::ReadValue => {
                if character == '\n' {
                    json.push_str(temp_line.trim());
                    json.push_str("\",\n");
                    temp_line.clear();
                    statement = StatementJson::Start;
                } else {
                    temp_line.push(character);
                }
            }
        }
    }
    json.push_str("}\n"); // Close the JSON object
    json
}