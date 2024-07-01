mod extract_comments;

fn main() {
    let filepath = "./src/comment.rc";
    let result = extract_comments::get_file_content(filepath);
    let comment = extract_comments::parse_comment(result);
    let cloned_comment = comment.clone();
    let json = extract_comments::generate_json(cloned_comment);

    println!("{}", comment);
    println!("{}", json);
}