use crate::get_file_content::get_file_content;
use crate::extract_comments::{generate_json, parse_comment};
use crate::create_index_files::create_index_files;
mod get_file_content;
mod extract_comments;
mod create_index_files;


fn main() {

    let file_content = get_file_content("./documentation/doc_local");
    let parsed_comments = parse_comment(file_content);
    let json_output = generate_json(parsed_comments);
    let html_output = create_index_files();
}


