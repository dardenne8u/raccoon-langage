use std::fs;
use std::path::Path;
use std::io::{self, Read};

pub fn get_file_content(dir: &str) -> String {
    let mut content = String::new();
    let path = Path::new(dir);

    if path.is_dir() {
        for entry in fs::read_dir(path).expect("Impossible de lire le dossier") {
            let entry = entry.expect("Impossible de lire l'entrée");
            let path = entry.path();
            
            if path.is_dir() {
                if let Some(extension) = path.extension() {
                    if extension == "rs" {
                        let mut file = fs::File::open(&path).expect("Impossible d'ouvrir le fichier");
                        let mut file_content = String::new();
                        file.read_to_string(&mut file_content).expect("Impossible de lire le fichier");

                        content.push_str(&file_content);
                        content.push('\n');
                    }
                }
            }

            if path.is_file() {
                if let Some(extension) = path.extension() {
                    if extension == "rs" {
                        let mut file = fs::File::open(&path).expect("Impossible d'ouvrir le fichier");
                        let mut file_content = String::new();
                        file.read_to_string(&mut file_content).expect("Impossible de lire le fichier");

                        content.push_str(&file_content);
                        content.push('\n');
                    }
                }
            }
            
        }
    } else {
        eprintln!("Le chemin spécifié n'est pas un dossier");
    }

    content
}
