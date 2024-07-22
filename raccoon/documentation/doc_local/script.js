async function loadContent(page) {
    try {
        const response = await fetch(`./html/${page}`);
        const content = await response.text();
        document.getElementById('main-content').innerHTML = content;
    } catch (error) {
        console.error('Error loading content:', error);
    }
}
