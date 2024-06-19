import React from "react";
import Image from "next/image";
export default function Footer() {
  return (
    <footer className="footer footer-center p-10 bg-primary text-primary-content">
      <aside>
        <Image
          className="h-8 w-auto"
          src="/assets/Raccoon-Face-Logo.png"
          alt="Your Company"
          width={32}
          height={32}
        />
        <p className="font-bold">
          Raccoon <br />
          Providing reliable tech since 2024
        </p>
        <p>Copyright © 2024 - All right reserved</p>
      </aside>
      <nav>
        <div className="grid grid-flow-col gap-4">{/* Ajout icons */}</div>
      </nav>
    </footer>
  );
}
