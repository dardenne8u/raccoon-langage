import React from "react";
import GenerateDocs from "../components/generateDocs";

export default function Start() {
  return (
    <main className="flex w-full h-screen flex-col items-center p-5">
      <p className="text-2xl">Start</p>
      <GenerateDocs />
    </main>
  );
}
