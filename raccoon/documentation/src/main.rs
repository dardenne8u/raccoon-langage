use crate::create_index_files::create_index_files;
use crate::extract_comments::{generate_json, parse_comment};
use crate::generate_html::{generate_html_from_json, write_html_in_file};
use crate::get_file_content::get_file_content;
use std::collections::HashMap;
// Declaring the modules
mod create_index_files;
mod extract_comments;
mod generate_html;
mod get_file_content;


fn main() {
    // Get file content from the specified directory
    let file_content: HashMap<String, String> = get_file_content("./documentation/example");
    for (file_name, content) in &file_content {
        // Parse the comments from the file content
        let parsed_comments = parse_comment(content.to_string());
        // Generate JSON from the parsed comments
        let json_output = generate_json(parsed_comments);
        // Generate HTML from the JSON and the file name
        let html_output = generate_html_from_json(&json_output, file_name).unwrap();
        // Write the generated HTML to a file
        write_html_in_file(&file_name, &html_output).expect("Échec de l'écriture du fichier HTML");
    }
    // Generate the index HTML file after processing all individual files
    let _html_output = create_index_files();
}