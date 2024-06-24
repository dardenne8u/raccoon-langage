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
        let titlesMatch;
        let codeMatch;
        let lastTitle = "";
        const titlesRegex = /## (.*)/g;
        const codeRegex = /```([\s\S]*?)```/g; 
        const titlesWithCode: TitleWithCode[] = [];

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
      <h2>Titres de niveau 2 avec exemples de code :</h2><br/>
      <ul>
        {titlesWithCode.map((item, index) => (
          <li key={index}>
            <p id={item.title} className="text-xl	font-bold	">{item.title}</p>
            <pre className=" p-2 bg-neutral-200 "><code>{item.code}</code></pre><br/>
          </li>
        ))}
      </ul>
    </div>
  );
}
