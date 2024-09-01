use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::Path;

/*
@name get_file_content
@return Retourne le contenu des fichiers.
@param dir Le répertoire des fichiers.
*/
pub fn get_file_content(dir: &str) -> HashMap<String, String> {
    let mut file_content: HashMap<String, String> = HashMap::new();
    let path: &Path = Path::new(dir);

    if path.is_dir() {
        scan_directory(path, &mut file_content);
    } else {
        eprintln!("Le chemin spécifié n'est pas un dossier");
    }

    file_content
}

/*
@name scan_directory
@return Scan directory for content files
@param dir The directory to scan
@param file_content The content of the files
*/
fn scan_directory(dir: &Path, file_content: &mut HashMap<String, String>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries {
            if let Ok(entry) = entry {
                let path = entry.path();

                if path.is_dir() {
                    scan_directory(&path, file_content);
                } else if let Some(extension) = path.extension() {
                    if extension == "rc" {
                        let mut file =
                            fs::File::open(&path).expect("Impossible d'ouvrir le fichier");
                        let mut content: String = String::new();
                        file.read_to_string(&mut content)
                            .expect("Impossible de lire le fichier");

                        // Extraire seulement le nom du fichier
                        let file_name = path
                            .file_name()
                            .expect("Impossible d'obtenir le nom du fichier")
                            .to_string_lossy()
                            .to_string();

                        file_content.insert(file_name, content);
                    }
                }
            }
        }
    }
}
