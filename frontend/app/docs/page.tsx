import Link from "next/link";
import React from "react";
import MarkdownConverter from "../components/docMd";

export default function Docs() {
  return (
    <main className="flex w-full h-screen flex-col items-center ">
      <div className="border-b-2 border-b-neutral-300 drawer lg:drawer-open">
        <input id="my-drawer-2" type="checkbox" className="drawer-toggle" />
        <div className="drawer-content flex flex-col items-start justify-center">
          {/* Page content here */}
          <MarkdownConverter />
          <label htmlFor="my-drawer-2" className="btn btn-ghost  drawer-button lg:hidden">{'>'} Menu</label>
        </div>
        <div className="drawer-side">
          <label htmlFor="my-drawer-2" aria-label="close sidebar" className="drawer-overlay"></label> 
          <ul className="menu p-4 w-60 min-h-full bg-neutral-100 text-base-content">
            {/* Sidebar content here */}
            <li><Link href="" className="font-bold pt-4">Sidebar Item 1</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>

            <li><Link href="" className="font-bold pt-4">Sidebar Item 1</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>

            <li><Link href="" className="font-bold pt-4">Sidebar Item 1</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>
            <li><Link href="" className="pl-6">Sidebar Item 2</Link></li>          
          </ul>        
        </div>
      </div>
    </main>
  );
}

