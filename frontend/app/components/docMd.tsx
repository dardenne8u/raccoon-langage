"use client";
import React, { useEffect, useState } from "react";

interface TitleWithCode {
  title: string;
  code: string;
}

export default function MarkdownConverter() {
  const [titlesWithCode, setTitlesWithCode] = useState<TitleWithCode[]>([]);

  useEffect(() => {
    fetch("Design.md")
      .then((response) => response.text())
      .then((text) => {
        const titlesRegex = /## (.*)/g;
        const codeRegex = /```([\s\S]*?)```/g; 

        let titlesMatch;
        let codeMatch;

        const titlesWithCode: TitleWithCode[] = [];
        let lastTitle = "";

        while ((titlesMatch = titlesRegex.exec(text)) !== null) {
          lastTitle = titlesMatch[1].trim();
          codeMatch = codeRegex.exec(text);
          if (codeMatch) {
            titlesWithCode.push({ title: lastTitle, code: codeMatch[1].trim() });
          }
        }

        setTitlesWithCode(titlesWithCode);
      })
      .catch((error) => console.error("Error fetching markdown:", error));
  }, []);

  return (
    <div>
      <h2>Titres de niveau 2 avec exemples de code :</h2>
      <ul>
        {titlesWithCode.map((item, index) => (
          <li key={index}>
            <h3>{item.title}</h3>
            <pre><code>{item.code}</code></pre>
          </li>
        ))}
      </ul>
    </div>
  );
}
