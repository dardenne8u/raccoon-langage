use std::fs::File;
use std::io::Write;
use crate::get_file_content::get_file_content;
use crate::extract_comments::{generate_json, parse_comment};
mod get_file_content;
mod extract_comments;

fn main() {

    let file_content = get_file_content("./documentation/src");
    let parsed_comments = parse_comment(file_content);
    let json_output = generate_json(parsed_comments);
    println!("{}", json_output);
    
    let mut file = File::create("../frontend/public/comments.json").expect("Failed to create file");
    file.write_all(json_output.as_bytes()).expect("Failed to write to file");
}


