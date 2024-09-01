use std::fs::{self, File};
use std::io::prelude::*;
use std::path::Path;

pub fn create_index_files() -> std::io::Result<()> {
    //Create an CSS file with the CSS content
    let css_content=String::from("@font-face {\n  font-family: Aquire;\n    src: url(../public/fonts/Aquire.woff2);\n}\n\nbody {\n    font-family: \"Lato\", sans-serif;\n}\n\nh1 {\n    font-family: Aquire;\n    font-size: 30px;\n    padding-top: 20px;\n    padding-bottom: 15px;\n}\n\np {\n    margin: 2px;\n}\n\ntd {\n    padding: 2px 0px;\n}\n\nul {\n    padding-left: 1px;\n    list-style-type: none;\n}\n\n.main {\n    margin-left: 11rem;\n    font-size: 1rem;\n    padding: 0rem 9rem;\n}\n.sidenav {\n    height: 100%;\n    width: 180px;\n    position: fixed;\n    z-index: 1;\n    top: 0;\n    left: 0;\n    background-color: #a09f9f;\n    overflow-x: hidden;\n    padding-top: 20px;\n}\n\n.sidenav a {\n    padding: 6px 16px 6px 16px;\n    text-decoration: none;\n    font-size: 19px;\n    color: #000000;\n    display: block;\n    font-family: Aquire;\n}\n\n.sidenav a:hover {\n    color: #f1f1f1;\n}\n\n#search-bar {\n    width: 100% ;\n    margin: 10px 0px;\n    box-sizing: border-box;\n    border: 1px solid #ccc;\n    border-radius: 4px;\n    padding: 10px;\n}\n\n pre {\n background-color: #ccc; \n width: 25rem; \n padding: 1rem; \n border-radius: 5px; \n margin-left: 3rem; \n } ");

    let mut css_file = File::create("./documentation/doc_local/index.css")?;
    css_file.write_all(css_content.as_bytes())?;

    //Create an JS file with the JS content
    let js_content = String::from("async function loadContent(page) {\n    try {\n        const response = await fetch(`./html/${page}`);\n        const content = await response.text();\n\n        // Create link element\n        const link = document.createElement(\"a\");\n        link.href = \"index.html\";\n\n        // Create the return arrow element\n        const img1 = document.createElement(\'img\');\n        img1.src = \'../public/assets/return.png\';\n        img1.alt = \'return\';\n        img1.width = 30;\n        img1.style.marginTop = \'3.8rem\';\n        img1.style.marginRight = \'1.2rem\';\n\n        // Append arrow element to link element\n        link.appendChild(img1);\n\n        // Set the innerHTML content for mainContent\n        const mainContent = document.getElementById(\'main-content\');\n        mainContent.innerHTML = content;\n\n        // Prepend the link element to the main content\n        mainContent.insertBefore(link, mainContent.firstChild);\n        mainContent.style.display = \'flex\';\n\n        // Set the innerHTML content for path\n        const path = document.createElement(\"p\");\n        path.innerHTML = \"./\" + page;\n\n        const pageId = document.getElementById(page);\n        pageId.insertBefore(path, pageId.firstChild);\n\n   } catch (error) {\n        console.error('Error loading content:', error);\n    }\n}\n\n\nasync function searchFunction() {\n    // Declare variables\n    var input, filter, mainContent, divs, h1, p, table, i, txtValue;\n    input = document.getElementById('search-bar');\n    filter = input.value.toLowerCase();\n    mainContent = document.getElementById(\"main-content\");\n    divs = mainContent.getElementsByTagName('div');\n\n    // Loop through all div elements and hide those who don't match the search query\n    for (i = 0; i < divs.length; i++) {\n        h1 = divs[i].getElementsByTagName(\"h1\")[0];\n        p = divs[i].getElementsByTagName(\"p\");\n        table = divs[i].getElementsByTagName(\"table\")[0];\n\n        if (h1 || p || table) {\n            txtValue = h1.textContent || h1.innerText;\n            if (txtValue.toLowerCase().indexOf(filter) > -1) {\n                divs[i].style.display = \"\";\n            } else {\n                let found = false;\n                for (let j = 0; j < p.length; j++) {\n                    if (p[j].textContent.toLowerCase().indexOf(filter) > -1) {\n                        found = true;\n                        break;\n                    }\n                }\n                if (!found && table) {\n                    if (table.textContent.toLowerCase().indexOf(filter) > -1) {\n                        found = true;\n                    }\n                }\n                divs[i].style.display = found ? \"\" : \"none\";\n            }\n        }\n    }\n}\n    ");
    let mut js_file = File::create("./documentation/doc_local/script.js")?;
    js_file.write_all(js_content.as_bytes())?;

    //Create an HTML file with the HTML content
    let html_content = base_html();
    let mut html_file = File::create("./documentation/doc_local/index.html")?;
    html_file.write_all(html_content.as_bytes())?;

    // println!("{}", html_content);
    Ok(())
}

//Set up the content of the html file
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

    // Start building the body of HTML

    let mut body_html = String::from(
        r#" 
            <body>
                <div class="sidenav">
                    <a href="index.html" style="text-align: center;">
                        <img src="../public/assets/raccoon-local.png" alt="raccoon" width="90px" />
                        <img src="../public/assets/companyName.png" alt="raccoon" width="100px" />
                    </a>
                    <ul class="ul">"#,
    );

    for file_name in name_files_html {
        body_html.push_str(&format!(
            "<li><a href=\"#\" onclick=\"loadContent('{}.html')\">{}</a></li>\n",
            file_name, file_name
        ));
    }

    // Complete the list and body of the HTML
    body_html.push_str(
        r#"
                    </ul>
                </div>
                <div id="main-content" class="main">
                    <input type="text" id="search-bar" placeholder="Search..." onkeyup="searchFunction()">

                "#,
    );

    // Add HTML file content in div
    for file_content in content_files_html {
        body_html.push_str(&file_content);
    }

    // Complete the div and body of the HTML
    body_html.push_str(
        r#"
                </div>
            </body>
        </html>"#,
    );

    // Assemble the final result
    let result = format!("{}{}", head_html, body_html);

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
