use crate::extract_comments::{generate_json, get_file_content, parse_comment};
mod extract_comments;

fn main() {
    let file_content = get_file_content("./src/comment.rc");
    let parsed_comments = parse_comment(file_content);
    let json_output = generate_json(parsed_comments);
    println!("{}", json_output);
}
