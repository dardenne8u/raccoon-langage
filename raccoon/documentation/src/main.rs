use crate::extract_comments::{generate_json, get_file_content, parse_comment};
use std::fs::File;
use std::io::Write;
mod extract_comments;

fn main() {
    let file_content = get_file_content("./documentation/src/comments.rc");
    let parsed_comments = parse_comment(file_content);
    let json_output = generate_json(parsed_comments);
    println!("{}", json_output);

    let mut file = File::create("../frontend/public/comments.json").expect("Failed to create file");
    file.write_all(json_output.as_bytes())
        .expect("Failed to write to file");
}
