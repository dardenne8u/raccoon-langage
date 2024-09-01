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

    // remove the extension from the file name
    let file_stem = Path::new(name_file)
        .file_stem()
        .ok_or("Nom de fichier invalide")?
        .to_string_lossy();

    // add the extension to the file name
    let file_name_with_extension: String = format!("{}.html", file_stem);

    // Start html document
    let mut html_output: String = format!("<div id=\"{}\">\n", file_name_with_extension);

    // Check if the json is an array
    if let Value::Array(items) = data {
        let mut classes = vec![];
        let mut functions = vec![];

        // Loop through the array and categorize items into classes and functions
        for item in items {
            if let Value::Object(map) = item {
                if let Some(Value::String(type_str)) = map.get("type") {
                    match type_str.as_str() {
                        "class" => classes.push(map),
                        "function" => functions.push(map),
                        _ => (),
                    }
                }
            }
        }

        // Process classes first
        for class in classes {
            if let Some(name) = class.get("name") {
                html_output.push_str(&format!(
                    "<h1>Class: {}</h1>\n",
                    name.as_str().unwrap_or("")
                ));
            }
            if let Some(desc) = class.get("desc") {
                html_output.push_str(&format!(
                    "<p><strong>Description:</strong> {}</p>\n",
                    desc.as_str().unwrap_or("")
                ));
            }
        }

        // Process functions after classes
        for function in functions {
            if let Some(name) = function.get("name") {
                html_output.push_str(&format!(
                    "<h1>Function: {}</h1>\n",
                    name.as_str().unwrap_or("")
                ));
            }
            if let Some(desc) = function.get("desc") {
                html_output.push_str(&format!(
                    "<p><strong>Description:</strong> {}</p>\n",
                    desc.as_str().unwrap_or("")
                ));
            }
            if let Some(param) = function.get("param") {
                html_output.push_str(&format!(
                    "<p><strong>Paramètres:</strong></p>\n<table>\n<tr><th>Paramètre</th></tr>\n"
                ));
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
            if let Some(return_val) = function.get("return") {
                html_output.push_str(&format!(
                    "<p><strong>Retour:</strong> {}</p>\n",
                    return_val.as_str().unwrap_or("")
                ));
            }
            if let Some(example) = function.get("example") {
                let formatted_example = format_code(example.as_str().unwrap_or(""));
                html_output.push_str(&format!(
                    "<p>Exemple : <pre> <code id=code>{}</code></pre>\n",
                    formatted_example
                ));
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

fn format_code(input: &str) -> String {
    let mut formatted = String::new();
    let mut indentation_level = 0;
    let indent = "    "; // 4 espaces pour chaque niveau d'indentation

    for line in input.lines() {
        for ch in line.chars() {
            match ch {
                '{' => {
                    formatted.push_str("{\n");
                    indentation_level += 1;
                    formatted.push_str(&indent.repeat(indentation_level));
                }
                '}' => {
                    formatted.push('\n');
                    if indentation_level > 0 {
                        indentation_level -= 1;
                    }
                    formatted.push_str(&indent.repeat(indentation_level));
                    formatted.push('}');
                }
                _ => {
                    formatted.push(ch);
                }
            }
        }
        formatted.push('\n');
        formatted.push_str(&indent.repeat(indentation_level));
    }

    formatted
}
