use std::fs;

#[derive(PartialEq)]
enum Statement {
    Start,
    Slash,
    MultiLineComment,
    EndMultiLineComment,
}

pub fn parse_comment(content: String) -> Vec<String> {
    let mut statement = Statement::Start;
    let mut comments = Vec::new();
    let mut current_comment = String::new();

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
                    current_comment.clear();
                } else {
                    statement = Statement::Start;
                }
            }
            Statement::MultiLineComment => {
                if character == '*' {
                    statement = Statement::EndMultiLineComment;
                } else {
                    current_comment.push(character);
                }
            }
            Statement::EndMultiLineComment => {
                if character == '/' {
                    statement = Statement::Start;
                    comments.push(current_comment.trim().to_string());
                    current_comment.clear();
                } else {
                    current_comment.push('*');
                    current_comment.push(character);
                    statement = Statement::MultiLineComment;
                }
            }
        }
    }
    comments
}

pub fn get_file_content(file_name: &str) -> String {
    fs::read_to_string(file_name).expect("File not read")
}

const TAG :[&str;4 ] = ["@name","@param", "@return", "@example"];

#[derive(Debug)]
enum StatementJson {
    Start,
}

pub fn generate_json(comments: Vec<String>) -> String {
    let mut json = String::from("[\n");

    for (index, comment) in comments.iter().enumerate() {
        let mut comment_json = String::from("  {\n");
        let _statement = StatementJson::Start;
        let mut current_content = String::new();
        let mut tag = String::new();
        let mut first = true;

        for line in comment.lines() {
            let trimmed_line = line.trim();
            if trimmed_line.starts_with('@') {
                if trimmed_line.contains(TAG[0]) {
                    if !tag.is_empty() && !current_content.is_empty() {
                        if !first {
                            comment_json.push_str(",\n");
                        }
                        first = false;
                        comment_json.push_str(&format!(
                            "    \"{}\": \"{}\"",
                            tag,
                            current_content.trim().replace('\"', "\\\"")
                        ));
                    }
                }
                else if trimmed_line.contains(TAG[1]) {
                    if !tag.is_empty() && !current_content.is_empty() {
                        if !first {
                            comment_json.push_str(",\n");
                        }
                        first = false;
                        comment_json.push_str(&format!(
                            "    \"{}\": \"{}\"",
                            tag,
                            current_content.trim().replace('\"', "\\\"")
                        ));
                    }
                }
                else if trimmed_line.contains(TAG[2]) {
                    if !tag.is_empty() && !current_content.is_empty() {
                        if !first {
                            comment_json.push_str(",\n");
                        }
                        first = false;
                        comment_json.push_str(&format!(
                            "    \"{}\": \"{}\"",
                            tag,
                            current_content.trim().replace('\"', "\\\"")
                        ));
                    }
                }
                else if trimmed_line.contains(TAG[3]) {
                    if !tag.is_empty() && !current_content.is_empty() {
                        if !first {
                            comment_json.push_str(",\n");
                        }
                        first = false;
                        comment_json.push_str(&format!(
                            "    \"{}\": \"{}\"",
                            tag,
                            current_content.trim().replace('\"', "\\\"")
                        ));
                    }
                }else {
                    continue;
                }

                // if !tag.is_empty() && !current_content.is_empty() {
                //     if !first {
                //         comment_json.push_str(",\n");
                //     }
                //     first = false;
                //     comment_json.push_str(&format!(
                //         "    \"{}\": \"{}\"",
                //         tag,
                //         current_content.trim().replace('\"', "\\\"")
                //     ));
                // }
                let parts: Vec<&str> = trimmed_line[1..].splitn(2, ' ').collect();
                tag = parts[0].to_string();
                current_content = parts.get(1).unwrap_or(&"").to_string();
            } else {
                if !current_content.is_empty() {
                    current_content.push('\n');
                }
                current_content.push_str(trimmed_line);
            }
        }

        if !tag.is_empty() && !current_content.is_empty() {
            if !first {
                comment_json.push_str(",\n");
            }
            comment_json.push_str(&format!(
                "    \"{}\": \"{}\"",
                tag,
                current_content.trim().replace('\"', "\\\"")
            ));
        }

        comment_json.push_str("\n  }");
        json.push_str(&comment_json);

        if index < comments.len() - 1 {
            json.push_str(",\n");
        }
    }

    json.push_str("\n]");
    json
}
