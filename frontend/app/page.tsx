import React from "react";
import ContentSections from "./ui/home/ContentSections";
import HeroSections from "./ui/home/HeroSections";
export default function Home() {
  return (
    <main className="flex w-full h-full flex-col items-center">
      <HeroSections/>
      <ContentSections/>
    </main>
  );
}