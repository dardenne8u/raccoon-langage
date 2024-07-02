import React from "react";
import comments from "../../public/comments.json";
export default function myDocs() {

  return (
    <main className="flex w-full h-full flex-col  p-5">
      {comments.map((comment, index) => (
        <div key={index}>
          <p>Name : {comment.name}</p>
          {comment.param.map((param, index) =>(
              <p key={index}>Parameter : {param}</p>
          ))}
          <p>Return : {comment.return}</p>
          <p>Example : <code>{comment.example}</code></p>
        </div>
      ))}
    </main>
  );
}
