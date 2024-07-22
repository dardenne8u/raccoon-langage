use scraper::{Html, Selector};
use std::fs::{self, File};
use std::io::{self, prelude::*};
use std::path::Path;

pub fn create_index_files() -> std::io::Result<()> {
    let css_content=String::from("body {\n    font-family: \"Lato\", sans-serif;\n}\n\n.sidenav     {\n    height: 100%;\n    width: 180px;\n       position: fixed;\n    z-index: 1;\n    top: 0;\n    left: 0;\n    background-color: #a09f9f;\n   overflow-x: hidden;\n    padding-top: 20px;\n}\n\n.sidenav a {\n    padding: 6px 8px 6px 16px;\n    text-decoration: none;\n    font-size: 21px;\n    color: #000000;\n    display: block;\n}\n\n.sidenav a:hover {\n    color: #f1f1f1;\n}\n.ul{\n    padding-left: 1px;\n    list-style-type: none;\n}\n\n.main {\n    margin-left: 180px;\n    font-size: 18px;\n    padding: 0px 10px;\n}\n");
    let mut css_file = File::create("./documentation/doc_local/index.css")?;
    css_file.write_all(css_content.as_bytes())?;

    let js_content = String::from("async function loadContent(page) {\n    try {\n        const response = await fetch(`./html/${page}`);\n        const content = await response.text();\n        document.getElementById('main-content').innerHTML = content;\n    } catch (error) {\n        console.error('Error loading content:', error);\n    }\n}\n");
    let mut js_file = File::create("./documentation/doc_local/script.js")?;
    js_file.write_all(js_content.as_bytes())?;

    let html_content = create_html("./documentation/doc_local/html");
    let mut html_file = File::create("./documentation/doc_local/index.html")?;
    html_file.write_all(html_content.as_bytes())?;

    println!("{}", html_content);
    Ok(())
}

pub fn create_html(directory: &str) -> String {
    let path = Path::new(directory);
    let html_start_content = String::from("<!DOCTYPE html>\n<html lang=\"en\">\n    <head>\n        <meta charset=\"UTF-8\">\n        <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n        <link rel=\"stylesheet\" href=\"index.css\">\n        <script src=\"script.js\" defer></script>\n        <title>Document</title>\n    </head>\n    <body>\n        <div class=\"sidenav\">\n            <ul class=\"ul\">\n");
    let mut html_link_content = String::new();
    let html_link_end_content = String::from("            </ul>\n        </div>\n        <div id=\"main-content\" class=\"main\">\n");
    let mut html_add_content = String::new();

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

                        html_add_content.push_str(&file_content);
                        html_add_content.push('\n');

                        let document = Html::parse_document(&file_content);
                        let id_selector = Selector::parse("[id]").unwrap();
                        let h1_selector = Selector::parse("h1").unwrap();

                        let h1_text = document
                            .select(&h1_selector)
                            .next()
                            .map(|h1| h1.text().collect::<Vec<_>>().concat())
                            .unwrap_or_default();

                        for element in document.select(&id_selector) {
                            if let Some(id) = element.value().attr("id") {
                                html_link_content.push_str(&format!(
                                    "                <li><a href=\"#\" onclick=\"loadContent('{}')\">{}</a></li>\n",
                                    
                                    id, h1_text
                                ));
                            }
                        }
                    }
                }
            }
        }
    } else {
        eprintln!("Directory not found");
    }

    let html_end_content = String::from("        </div>\n    </body>\n</html>\n");
    let final_html_content = format!("{html_start_content}{html_link_content}{html_link_end_content}{html_add_content}{html_end_content}");

    final_html_content
}
