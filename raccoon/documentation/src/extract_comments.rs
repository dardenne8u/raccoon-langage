use std::collections::HashMap;

#[derive(PartialEq)]
enum Statement {
    Start,
    Slash,
    MultiLineComment,
    EndMultiLineComment,
    CheckLineReturn,
    CheckIsFunction,
}
/*
@name parse_comment
@return Return the parsing comment.
@desc A function used to parse the comment.
@param content The content of the file.
*/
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
                    statement = Statement::CheckLineReturn;
                } else {
                    current_comment.push('*');
                    current_comment.push(character);
                    statement = Statement::MultiLineComment;
                }
            }
            Statement::CheckLineReturn => {
                if character == '\n' {
                    statement = Statement::CheckIsFunction;
                } else if character == '\r' || character == ' ' {
                } else {
                    statement = Statement::Start;
                }
            }
            Statement::CheckIsFunction => {
                if character == ' ' {
                    continue;
                }

                if character == 'f' {
                    current_comment.insert(0, 'f');
                    comments.push(current_comment.trim().to_string());
                    current_comment.clear();
                } else if character == 'c' {
                    current_comment.insert(0, 'c');
                    comments.push(current_comment.trim().to_string());
                    current_comment.clear();
                }
                statement = Statement::Start;
            }
        }
    }
    comments
}
/*
@name generate_json
@return A JSON string representing the comments.
@desc A vector of comments extracted from the source code.
@param A vector of strings containing the comments.
*/
pub fn generate_json(comments: Vec<String>) -> String {
    let mut json: String = String::from("[\n");

    // tag for the comments
    let tags: Vec<&str> = vec!["@name", "@param", "@return", "@example", "@desc"];

    // Iterate over each comment with its index.
    for (index, comment) in comments.iter().enumerate() {
        let mut comment_json: String = String::from("  {\n");
        let mut current_content: String = String::new(); // Current content of the comment.
        let mut tag: String = String::new(); // Current tag.
        let mut first: bool = true; // Indicator for the first element.

        // A hashmap to store the contents of the tags.
        let mut tag_map: HashMap<String, Vec<String>> = HashMap::new();

        // Determine if it's a function or a class.
        let comment_type = if comment.starts_with("f") {
            "function"
        } else if comment.starts_with("c") {
            "class"
        } else {
            "unknown"
        };

        // Remove the first line (which contains the 'f' or 'c') from the comment.
        let lines: Vec<&str> = comment.lines().skip(1).collect();

        // Iterate over each line of the comment.
        for line in lines {
            let trimmed_line: &str = line.trim(); // Remove leading and trailing spaces.

            // Check if the line starts with one of the tags.
            if let Some(_t) = tags.iter().find(|&&t| trimmed_line.starts_with(t)) {
                // If we have a tag and current content, add it to the tag_map.
                if !tag.is_empty() && !current_content.is_empty() {
                    let entry: &mut Vec<String> = tag_map.entry(tag.clone()).or_insert(Vec::new());
                    entry.push(current_content.trim().replace('\"', "\\\""));
                }
                // Split the line into two parts: the tag and the rest of the content.
                let parts: Vec<&str> = trimmed_line[1..].splitn(2, ' ').collect();
                tag = parts[0].to_string();
                current_content = parts.get(1).unwrap_or(&"").to_string();
            } else {
                // If the line doesn't start with a tag, it not part of the tag content except tag example
                if tag == "@example" {
                    current_content.push_str(trimmed_line);
                } else if tag == "@desc" {
                    current_content.push_str(trimmed_line);
                } else {
                    current_content.push_str(" ");
                    current_content.push_str(trimmed_line);
                }
            }
        }

        // Add the last content to the tag_map.
        if !tag.is_empty() && !current_content.is_empty() {
            let entry: &mut Vec<String> = tag_map.entry(tag.clone()).or_insert(Vec::new());
            entry.push(current_content.trim().replace('\"', "\\\""));
        }

        // Include the type of the comment (function or class).
        comment_json.push_str(&format!("    \"type\": \"{}\",\n", comment_type));

        // Build the JSON for each tag and its content.
        for (tag, contents) in tag_map.iter() {
            if !first {
                comment_json.push_str(",\n");
            }
            first = false;
            if tag == "param" {
                // If the tag is "param", format the content as a JSON array regardless of the number of elements.
                let params: String = contents
                    .iter()
                    .map(|c: &String| format!("\"{}\"", c))
                    .collect::<Vec<String>>()
                    .join(", ");
                comment_json.push_str(&format!("    \"{}\": [{}]", tag, params));
            } else {
                // Otherwise, format the content as a JSON string.
                comment_json.push_str(&format!("    \"{}\": \"{}\"", tag, contents.join(" ")));
            }
        }

        comment_json.push_str("\n  }");
        json.push_str(&comment_json);

        // Add a comma after each JSON object except the last one.
        if index < comments.len() - 1 {
            json.push_str(",\n");
        }
    }

    // Add a closing bracket and return the JSON string.
    json.push_str("\n]");
    println!("{}", json);
    json
}
