use std::fs::{self, File};
use std::io::prelude::*;
use std::path::Path;

pub fn create_index_files() -> std::io::Result<()> {
    let css_content: String=String::from("body {\n    font-family: \"Lato\", sans-serif;\n}\n\n.sidenav     {\n    height: 100%;\n    width: 180px;\n       position: fixed;\n    z-index: 1;\n    top: 0;\n    left: 0;\n    background-color: #a09f9f;\n   overflow-x: hidden;\n    padding-top: 20px;\n}\n\n.sidenav a {\n    padding: 6px 8px 6px 16px;\n    text-decoration: none;\n    font-size: 21px;\n    color: #000000;\n    display: block;\n}\n\n.sidenav a:hover {\n    color: #f1f1f1;\n}\n.ul{\n    padding-left: 1px;\n    list-style-type: none;\n}\n\n.main {\n    margin-left: 180px;\n    font-size: 18px;\n    padding: 0px 10px;\n}\n");
    let mut css_file: File = File::create("./documentation/doc_local/index.css")?;
    css_file.write_all(css_content.as_bytes())?;

    let js_content: String = String::from("async function loadContent(page) {\n    try {\n        const response = await fetch(`./html/${page}`);\n        const content = await response.text();\n        document.getElementById('main-content').innerHTML = content;\n    } catch (error) {\n        console.error('Error loading content:', error);\n    }\n}\n");
    let mut js_file: File = File::create("./documentation/doc_local/script.js")?;
    js_file.write_all(js_content.as_bytes())?;

    let html_content: String = base_html();
    let mut html_file: File = File::create("./documentation/doc_local/index.html")?;
    html_file.write_all(html_content.as_bytes())?;

    println!("{}", html_content);
    Ok(())
}

fn base_html() -> String {
    let directory: &str = "./documentation/doc_local/html";
    let name_files_html: Vec<String> = scrap_name_file_html(directory);
    let content_files_html: Vec<String> = content_file_html(directory);

    let head_html: &str = r#"
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="UTF-8">
                <meta name="viewport" content="width=device-width, initial-scale=1.0">
                <link rel="stylesheet" href="index.css">
                <script src="script.js" defer></script>
                <title>Document</title>
            </head>"#;

    // Commencer la construction du corps de l'HTML
    let mut body_html: String = String::from(
        r#" 
            <body>
                <div class="sidenav">
                    <ul class="ul">"#,
    );

    for file_name in name_files_html {
        body_html.push_str(&format!(
            "<li><a href=\"#\" onclick=\"loadContent('{}.html')\">{}</a></li>",
            file_name, file_name
        ));
    }

    // Terminer la liste et le corps de l'HTML
    body_html.push_str(
        r#"
                    </ul>
                </div>
                <div id="main-content" class="main">
                "#,
    );

    // Ajouter le contenu des fichiers HTML dans la div
    for file_content in content_files_html {
        body_html.push_str(&file_content);
    }

    // Terminer la div et le corps de l'HTML
    body_html.push_str(
        r#"
                </div>
            </body>
        </html>"#,
    );

    // Assembler le résultat final
    let result: String = format!("{}{}", head_html, body_html);

    result
}

fn scrap_name_file_html(directory: &str) -> Vec<String> {
    let path = Path::new(directory);
    let mut name_files_html: Vec<String> = Vec::new();

    if path.is_dir() {
        for entry in fs::read_dir(path).expect("Directory can not be read") {
            let entry = entry.expect("Entry can not be read");
            let path = entry.path();

            if path.is_file() {
                if let Some(extension) = path.extension() {
                    if extension == "html" {
                        let file_name = path.file_stem().unwrap().to_string_lossy().into_owned();
                        name_files_html.push(file_name);
                    }
                }
            }
        }
    } else {
        eprintln!("Directory not found");
    }
    name_files_html
}

fn content_file_html(directory: &str) -> Vec<String> {
    let path = Path::new(directory);
    let mut content_files_html: Vec<String> = Vec::new();

    if path.is_dir() {
        for entry in fs::read_dir(path).expect("Directory can not be read") {
            let entry = entry.expect("Entry can not be read");
            let path = entry.path();

            if path.is_file() {
                if let Some(extension) = path.extension() {
                    if extension == "html" {
                        let mut file = fs::File::open(&path).expect("Can't open file");
                        let mut file_content = String::new();
                        file.read_to_string(&mut file_content)
                            .expect("File can not be read");

                        content_files_html.push(file_content);
                    }
                }
            }
        }
    } else {
        eprintln!("Directory not found");
    }
    content_files_html
}
