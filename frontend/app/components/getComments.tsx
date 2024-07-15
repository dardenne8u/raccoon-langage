"use client";

import React from "react";
import comments from "../../public/comments.json";
import localFont from 'next/font/local';

const Aquire = localFont({ src: '../../public/fonts/AquireBold.woff2' });

type Comment = {
  name: string;
  return: string;
  param?: string[];
  desc?: string;
  example?: string;
};

export default function GetComments() {

  return (
    <main className="flex w-full h-screen flex-col p-5">
      {comments.map((comment: Comment, index: number) => (
        <div className="flex flex-col p-4" key={index}>
          <div className="flex-1 text-lg font-bold py-2">
            <p className={Aquire.className} id={comment.name} >{comment.name || "Unnamed Function"}</p>
          </div>
          
          <div className="">
            <p>Return: {comment.return || "No return value specified"}</p>
            {(comment.param || []).map((param, paramIndex) => (
              <p key={paramIndex}>Parameter: {param}</p>
            ))}
            {comment.desc && <p>Description: {comment.desc}</p>}
            {comment.example && (
              <>
                <p>Example:</p>
                <code className="pl-4">{comment.example}</code>
              </>
            )}
          </div>
        </div>
      ))}
    </main>
  );
}
