use scraper::{Html, Selector};
use std::fs::{self, File};
use std::io::{self, prelude::*};
use std::path::Path;

pub fn create_index_files() -> std::io::Result<()> {
    let css_content=String::from("/* Sidenav menu */\n.sidenav { \n height: 100%;\n width:250px;\n position:fixed;\n z-index: 1;\n top: 0;\n left:-250px;\n background-color: #e8e8e8;\n padding-top: 60px;\n transition: left 0.5s ease;\n} \n\n /* Sidenav menu links */\n.sidenav a { \n padding: 8px 8px 8px 32px;\n text-decoration: none;\n font-size: 25px;\n color: #818181;\n display: block;\n transition: 0.3s;\n} \n\n.sidenav a:hover { \n color: #111;\n} \n\n.sidenav ul {\n list-style-type: none;\n padding: 0;\n margin: 0;\n}\n\n /* Active class */\n.sidenav.active{ \n left: 0;\n} \n\n/* Close btn */\n.sidenav .close { \n position: absolute;\n top: 0;\n right: 25px;\n font-size: 36px;\n} \n\n /* Icône burger */ \n.burger-icon span { \ndisplay: block;\n width: 35px;\n height: 5px;\n background-color: black;\n margin: 6px 0;\n} ");
    let mut css_file = File::create("./documentation/doc_local/index.css")?;
    css_file.write_all(css_content.as_bytes())?;

    let js_content = String::from("var sidenav = document.getElementById(\"mySidenav\");\nvar openBtn = document.getElementById(\"openBtn\");\nvar closeBtn = document.getElementById(\"closeBtn\");\n\nopenBtn.onclick = openNav;\ncloseBtn.onclick = closeNav;\n\n/* Set the width of the side navigation to 250px */ \nfunction openNav() { \n    sidenav.classList.add(\"active\");\n}\n\n/* Set the width of the side navigation to 0 */ \nfunction closeNav() {\n    sidenav.classList.remove(\"active\");\n} \n ");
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
    let html_start_content = String::from("<!DOCTYPE html>\n<html lang=\"en\">\n    <head>\n        <meta charset=\"UTF-8\">\n        <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n        <link rel=\"stylesheet\" href=\"index.css\">\n        <script src=\"script.js\" defer></script>\n        <title>Document</title>\n    </head>\n    <body>\n        <div id=\"mySidenav\" class=\"sidenav\">\n            <a id=\"closeBtn\" href=\"#\" class=\"close\">×</a>\n            <ul>\n");
    let mut html_link_content = String::new();
    let html_link_end_content = String::from("            </ul>\n        </div>\n        <a href=\"#\" id=\"openBtn\">\n            <span class=\"burger-icon\">\n                <span></span>\n                <span></span>\n                <span></span>\n            </span>\n        </a>\n        <div>\n");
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
                                    "                <li><a href=\"./html/{}\">{}</a></li>\n",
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
