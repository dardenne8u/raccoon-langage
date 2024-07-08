"use client";

import React, { useEffect, useState } from "react";

// Définir une interface pour les données JSON
interface DocData {
  name: string;
  param: string[];
  return: string;
  example: string;
}

export default function GenerateDocs() {
  const [data, setData] = useState<DocData[]>([]);

  useEffect(() => {
    fetch("comments.json")
      .then((response) => {
        if (!response.ok) {
          throw new Error("Network response was not ok " + response.statusText);
        }
        return response.json();
      })
      .then((data: DocData[]) => {
        setData(data);
      })
      .catch((error) => {
        console.error("There was a problem with the fetch operation:", error);
      });
  }, []);

  return (
    <div>
      <h1>GenerateDocs</h1>
      <ul>
        {data.map((item, index) => (
          <li key={index}>
            <p><strong>Nom :</strong> {item.name}</p>
            <p><strong>Paramètres :</strong></p>
            <ul>
              {Array.isArray(item.param) ? (
                item.param.map((param, paramIndex) => (
                  <li key={paramIndex}>{param}</li>
                ))
              ) : (
                <li>Aucun paramètre</li>
              )}
            </ul>
            <p><strong>Retour :</strong> {item.return}</p>
            <p><strong>Exemple :</strong> {item.example}</p>
          </li>
        ))}
      </ul>
    </div>
  );
}
