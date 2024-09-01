"use client";

import Link from "next/link";
import React, { useEffect, useState } from "react";
import MarkdownConverter from "../components/markdownConverter";
import localFont from 'next/font/local'
const Aquire = localFont({ src: '../../public/fonts/Aquire.woff2' });

export default function Docs() {
  const [titles, setTitles] = useState<{ id: string; title: string }[]>([]);

  // Récupérer tous les <p> avec un id et les mettre dans la sidebar
  function titleSideBar() {
    const paragraphs = document.querySelectorAll("p[id]");
    const titlesArray = Array.from(paragraphs).map((paragraph) => {
      const element = paragraph as HTMLElement;
      return {
        id: element.id,
        title: element.innerText,
      };
    });
    setTitles(titlesArray);
  }

  useEffect(() => {
    titleSideBar();
  }, []);

  useEffect(() => {
    // Observer pour détecter les changements dans le DOM
    const observer = new MutationObserver(() => {
      titleSideBar();
    });
    const config = { childList: true, subtree: true };

    // Observer le contenu principal pour les changements
    const mainContent = document.querySelector(".drawer-content");
    if (mainContent) {
      observer.observe(mainContent, config);
    }

    // Nettoyer l'observer à la fin
    return () => {
      if (mainContent) {
        observer.disconnect();
      }
    };
  }, []);

  return (
    <main className="flex w-full h-100% flex-col items-center ">
      <div className="border-b-2 border-b-neutral-300 drawer lg:drawer-open">
        <input id="my-drawer-2" type="checkbox" className="drawer-toggle" />
        <div className="drawer-content flex flex-col items-start justify-center">
          <label
            htmlFor="my-drawer-2"
            className="btn btn-ghost drawer-button lg:hidden"
          >
            {">"} <p className={Aquire.className}>Menu</p>
          </label>
          <div className="flex flex-row self-center text-center font-bold text-3xl m-6">
            <p className={Aquire.className}>the Raccoon documentation</p>
          </div>
          <div className="flex text-center self-center">
            <p className="px-16 ">
              Raccoon is a modern, versatile programming language designed to provide developers with a powerful yet easy-to-use toolset.<br/>
              Whether you're a seasoned developer or just starting out,<br/> 
              Raccoon offers a range of features that make coding more efficient and enjoyable.</p>
          </div>
          <div className="self-center">
            <MarkdownConverter />
          </div>
        </div>
        <div className="drawer-side">
          <label
            htmlFor="my-drawer-2"
            aria-label="close sidebar"
            className="drawer-overlay"
          ></label>
          <ul className="menu p-4 w-60 min-h-full bg-neutral-100 text-base-content">
            {titles.map((title, index) => (
              <li key={index}  className={Aquire.className}>
                <Link href={`#${title.id}`} className="pl-6 pb-4">
                  {title.title}
                </Link>
              </li>
            ))}
          </ul>
        </div>
      </div>
    </main>
  );
}
