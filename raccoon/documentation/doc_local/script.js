async function loadContent(page) {
    try {
        const response = await fetch(`./html/${page}`);
        const content = await response.text();

        // Create link element
        const link = document.createElement("a");
        link.href = "index.html";

        // Create the return arrow element
        const img1 = document.createElement("img");
        img1.src = "../public/assets/return.png";
        img1.alt = "return";
        img1.width = 30;
        img1.style.marginTop = "3.8rem";
        img1.style.marginRight = "1.2rem";

        // Append arrow element to link element
        link.appendChild(img1);

        // Set the innerHTML content for mainContent
        const mainContent = document.getElementById("main-content");
        mainContent.innerHTML = content;

        // Prepend the link element to the main content
        mainContent.insertBefore(link, mainContent.firstChild);
        mainContent.style.display = "flex";

        // Create a new div to contain the path
        const pathDiv = document.createElement("div");
        pathDiv.id = "path"; // Set a specific id for the div

        // Create the p element to display the path
        const path = document.createElement("p");
        path.innerHTML = "./" + page;

        // Append the p element to the div
        pathDiv.appendChild(path);

        // Get the element with the corresponding page ID
        const pageId = document.getElementById(page);

        // Insert the div containing the path before the first child of pageId
        pageId.insertBefore(pathDiv, pageId.firstChild);
    } catch (error) {
        console.error("Error loading content:", error);
    }
}

async function searchFunction() {
    // Declare variables
    var input, filter, mainContent, divs, h1, p, table, i, txtValue;
    input = document.getElementById("search-bar");
    filter = input.value.toLowerCase();
    mainContent = document.getElementById("main-content");
    divs = mainContent.getElementsByTagName("div");

    // Loop through all div elements and hide those who don't match the search query
    for (i = 0; i < divs.length; i++) {
        h1 = divs[i].getElementsByTagName("h1")[0];
        p = divs[i].getElementsByTagName("p");
        table = divs[i].getElementsByTagName("table")[0];

        if (h1 || p || table) {
            txtValue = h1.textContent || h1.innerText;
            if (txtValue.toLowerCase().indexOf(filter) > -1) {
                divs[i].style.display = "";
            } else {
                let found = false;
                for (let j = 0; j < p.length; j++) {
                    if (p[j].textContent.toLowerCase().indexOf(filter) > -1) {
                        found = true;
                        break;
                    }
                }
                if (!found && table) {
                    if (table.textContent.toLowerCase().indexOf(filter) > -1) {
                        found = true;
                    }
                }
                divs[i].style.display = found ? "" : "none";
            }
        }
    }
}
