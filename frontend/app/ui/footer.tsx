"use client";

import React from "react";
import Image from "next/image";
import localFont from 'next/font/local'
const Aquire = localFont({ src: '../../public/fonts/Aquire.woff2' });

export default function Footer() {
  return (
    <footer className="footer footer-center pt-10 bg-primary text-primary-content">
      <aside>
        <Image
          className="h-8 w-auto"
          src="/assets/raccoon.png"
          alt="Your Company"
          width={2500}
          height={2500}
        />
        <div className="font-bold ">
          <p className={Aquire.className}>Raccoon</p>
          <p>Providing reliable tech since 2024</p>
        </div>
        <p>Copyright © 2024 - All right reserved</p>
      </aside>
      <nav>
        <div className="grid grid-flow-col gap-4">{/* Ajout icons */}</div>
      </nav>
    </footer>
  );
}
