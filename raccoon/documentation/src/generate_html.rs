use serde_json::Value;
use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::path::Path;

/*
@name generate_html_from_json
@return Return the HTML generated from the JSON.
@param json_input The JSON input.
@param name_file
*/
pub fn generate_html_from_json(
    json_input: &str,
    name_file: &String,
) -> Result<String, Box<dyn Error>> {
    // Parse json
    let data: Value = serde_json::from_str(json_input)?;

    // Enlever l'extension du nom de fichier
    let file_stem = Path::new(name_file)
        .file_stem()
        .ok_or("Nom de fichier invalide")?
        .to_string_lossy();

    // Ajouter l'extension .html au nom de fichier
    let file_name_with_extension = format!("{}.html", file_stem);

    // Start html document
    let mut html_output: String = format!("<div id=\"{}\">\n", file_name_with_extension);

    // Check if the json is an array
    if let Value::Array(functions) = data {
        // Loop through the array
        for function in functions {
            // Check if the value is an object
            if let Value::Object(map) = function {
                if let Some(name) = map.get("name") {
                    html_output.push_str(&format!("<h1>{}</h1>\n", name.as_str().unwrap_or("")));
                }
                if let Some(desc) = map.get("desc") {
                    html_output.push_str(&format!(
                        "<p><strong>Description:</strong> {}</p>\n",
                        desc.as_str().unwrap_or("")
                    ));
                }
                if let Some(param) = map.get("param") {
                    html_output.push_str(&format!("<p><strong>Paramètres:</strong></p>\n<table>\n<tr><th>Paramètre</th></tr>\n"));
                    if let Value::Array(params) = param {
                        for param in params {
                            html_output.push_str(&format!(
                                "<tr><td>{}</td></tr>\n",
                                param.as_str().unwrap_or("")
                            ));
                        }
                    }
                    html_output.push_str("</table>\n");
                }
                if let Some(return_val) = map.get("return") {
                    html_output.push_str(&format!(
                        "<p><strong>Retour:</strong> {}</p>\n",
                        return_val.as_str().unwrap_or("")
                    ));
                }
                if let Some(example) = map.get("example") {
                    html_output.push_str(&format!(
                        "<p>Exemple : <code> {}</code></p>\n",
                        example.as_str().unwrap_or("")
                    ));
                }
            }
        }
    }

    // End html document
    html_output.push_str("</div>\n");

    // Return the html
    Ok(html_output)
}

/*
@name write_html_in_file
@return Write the HTML in a file.
@param file_name The name of the file.
@param html_output The HTML output.
*/
pub fn write_html_in_file(
    file_name: &str,
    html_output: &String,
) -> Result<(), Box<dyn std::error::Error>> {
    // Enlever l'extension du nom de fichier
    let file_stem = Path::new(file_name)
        .file_stem()
        .ok_or("Nom de fichier invalide")?
        .to_string_lossy();

    // Définir le chemin du fichier
    let file_path = format!("./documentation/doc_local/html/{}.html", file_stem);

    // Créer le fichier s'il n'existe pas
    let mut file = File::create(&file_path)?;

    // Écrire le contenu HTML dans le fichier
    file.write_all(html_output.as_bytes())?;

    Ok(())
}
