"use client";
import React, { useEffect, useState } from "react";
import { CopyToClipboard } from "react-copy-to-clipboard";
import localFont from 'next/font/local'
const Aquire = localFont({ src: '../../public/fonts/Aquire.woff2' });

interface TitleWithCode {
  title: string;
  code: string;
}

export default function MarkdownConverter() {
  const [titlesWithCode, setTitlesWithCode] = useState<TitleWithCode[]>([]);
  const [copied, setCopied] = useState<{ [key: number]: boolean }>({});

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
            titlesWithCode.push({
              title: lastTitle,
              code: codeMatch[1].trim(),
            });
          }
        }

        setTitlesWithCode(titlesWithCode);
      })
      .catch((error) => console.error("Error fetching markdown:", error));
  }, []);

  const handleCopy = (index: number) => {
    setCopied({ ...copied, [index]: true });
    setTimeout(() => {
      setCopied({ ...copied, [index]: false });
    }, 2000);
  };

  return (
    <div className="mb-4 mt-4">
      <ul>
        {titlesWithCode.map((item, index) => (
          <li key={index}>
            <div className="flex items-center space-x-4">
              <div className="flex-1 text-xl font-bold py-4">
                <p id={item.title} className={Aquire.className}>
                  {item.title}
                </p>
              </div>
             
              <CopyToClipboard
                text={item.code}
                onCopy={() => handleCopy(index)}
              >
                <button className="btn btn-ghost drawer-button">Copy</button>
              </CopyToClipboard>
            </div>
            <CopyToClipboard text={item.code} onCopy={() => handleCopy(index)}>
              <pre className="p-2 bg-neutral-200 rounded-xl cursor-pointer">
                <code>{item.code}</code>
              </pre>
            </CopyToClipboard>
          </li>
        ))}
      </ul>
    </div>
  );
}
