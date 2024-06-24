use std::fs;

pub fn extract_comments() {
    let message: String = fs::read_to_string("comment.rs")?;
    println!("{}", message);
}
