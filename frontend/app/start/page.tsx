"use client";

import React from "react";
import localFont from 'next/font/local'
const Aquire = localFont({ src: '../../public/fonts/AquireBold.woff2' });

export default function Start() {
  return (
    <main className="flex w-full h-screen flex-col items-center p-5">
      <p className={Aquire.className}>Start</p>
    </main>
  );
}