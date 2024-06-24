mod extract_comments;

fn main() {
    //extract_comments_from_file
    //parse_comment
    //generate_html_documentation
    let filepath = "./src/comment.rc";
    let result = extract_comments::get_file_content(filepath);
    let commentaire = extract_comments::parse_comment(result);

    println!("{}", commentaire);
}


//Un bloc de commentaire au dessus d'un fonction -> Description de la fonction
/*
@name fonction_name
@param
@return
@example
*/