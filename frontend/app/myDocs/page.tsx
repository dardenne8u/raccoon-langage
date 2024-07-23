"use client";

import React from "react";
import comments from "../../public/comments.json";
import localFont from 'next/font/local'
const Aquire = localFont({ src: '../../public/fonts/AquireBold.woff2' });

export default function myDocs() {

  return (
    <main className="flex w-full h-screen flex-col p-5">
      <div className="flex flex-col items-center text-xl p-5">
        <p className={Aquire.className}>Welcome to the auto generate documentation.</p>
        <p className="text-lg">Here you can see each function in the project.</p>
      </div>



      {comments.map((comment, index) => (
        <div className="flex flex-col p-5" key={index}>
          <p className="font-bold pb-3"> Function : {comment.name}</p>
          {comment.param.map((param, index) =>(
            <p key={index}>Parameter : {param}</p>
          ))}
          <p>Return : {comment.return}</p>
          <p>Example : </p>
          <code className="pl-4">{comment.example}</code>
        </div>
      ))}

    </main>
  );
}
