use std::fs::File;
use std::io::Write;
use crate::get_file_content::get_file_content;
use crate::extract_comments::{generate_json, parse_comment};
use crate::generate_html::{generate_html_from_json, write_html_in_file};
use crate::get_file_content::get_file_content;
use std::collections::HashMap;
mod extract_comments;
mod generate_html;
use crate::create_index_files::create_index_files;
mod get_file_content;
mod create_index_files;


fn main() {
    let file_content: HashMap<String, String> = get_file_content("./documentation/example");
    let mut nb_file = 0; // Initialiser le compteur en dehors de la boucle

    for (file_name, content) in &file_content {
        println!("Fichier: {}", file_name);
        println!("-----------------------------------");

        let parsed_comments = parse_comment(content.to_string());
        let json_output = generate_json(parsed_comments);
        let html_output = generate_html_from_json(&json_output, nb_file).unwrap();

        println!("{}", html_output);

        // // Appeler la fonction pour écrire dans le fichier HTML
        write_html_in_file(&file_name, &html_output).expect("Échec de l'écriture du fichier HTML");

        nb_file += 1; // Incrémenter le compteur
    }
}
