"use client";

import React from "react";
import Image from "next/image";
import localFont from "next/font/local";
const Aquire = localFont({ src: "../../../public/fonts/Aquire.woff2" });

export default function HeroSections() {
  return (
    <div className="bg-white">
      <div className="relative isolate px-6 pt-6 lg:px-8">
        <div
          className="absolute inset-x-0 top-0 z-0 transform-gpu overflow-hidden blur-3xl sm:top-0"
          aria-hidden="true"
        >
          <div
            className="relative left-[calc(50%-11rem)] aspect-[1155/678] w-[36.125rem] -translate-x-1/2 rotate-[30deg] bg-gradient-to-tr from-[#C9DFF8ff] to-primary opacity-30 sm:left-[calc(50%-30rem)] sm:w-[72.1875rem]"
            style={{
              clipPath:
                "polygon(74.1% 44.1%, 100% 61.6%, 97.5% 26.9%, 85.5% 0.1%, 80.7% 2%, 72.5% 32.5%, 60.2% 62.4%, 52.4% 68.1%, 47.5% 58.3%, 45.2% 34.5%, 27.5% 76.7%, 0.1% 64.9%, 17.9% 100%, 27.6% 76.8%, 76.1% 97.7%, 74.1% 44.1%)",
            }}
          />
        </div>
        <div className="mx-auto max-w-2xl py-32 sm:py-32 lg:py-16 z-10 relative">
          <div className="sm:mb-8 sm:flex sm:justify-center pb-4">
            <Image
              className="h-28 w-auto -z-10 opacity-75"
              src="/assets/raccoon.png"
              alt="Logo company"
              width={2500}
              height={2500}
            />
          </div>
          <div className="hidden sm:mb-8 sm:flex sm:justify-center">
            <div className="relative rounded-full px-3 py-1 text-sm leading-6 text-gray-600 ring-1 ring-gray-900/10 hover:ring-gray-900/20">
              Announcing our next round of funding.{" "}
              <a href="https://github.com/EpitechMscProPromo2026/T-YEP-600-STG_2" className="font-semibold text-indigo-600">
                <span className="absolute inset-0" aria-hidden="true" />
                Read more <span aria-hidden="true">&rarr;</span>
              </a>
            </div>
          </div>
          <div className="text-center">
            <h1 className="text-4xl font-bold tracking-tight text-gray-900 sm:text-6xl">
              <p className={Aquire.className}>
                {" "}
                Unleash the Power of Simplicity and Flexibility
              </p>
            </h1>
            <p className="mt-6 text-lg leading-8 text-gray-600">
              Raccoon is a cutting-edge programming language designed to make
              your coding experience more efficient, enjoyable, and powerful.
              Whether you&apos;re a seasoned developer or just starting out,
              Raccoon offers the tools and features you need to bring your ideas
              to life.
            </p>
            <div className="mt-10 flex items-center justify-center gap-x-6">
              <a
                href="/start"
                className="rounded-md bg-primary px-3.5 py-2.5 text-sm font-semibold text-white shadow-sm hover:bg-indigo-500 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-600"
              >
                <p className={Aquire.className}>Get started</p>
              </a>
              <a
                href="/docs"
                className="text-sm font-semibold leading-6 text-gray-900 border-primary border-2 p-2 rounded-md"
              >
                <p className={Aquire.className}>
                  Learn more <span aria-hidden="true">→</span>
                </p>
              </a>
            </div>
          </div>
        </div>
        <div
          className="absolute inset-x-0 top-[calc(100%-13rem)] -z-10 transform-gpu overflow-hidden blur-3xl sm:top-[calc(100%-30rem)]"
          aria-hidden="true"
        >
          <div
            className="relative left-[calc(50%+3rem)] aspect-[1155/678] w-[36.125rem] -translate-x-1/2 bg-gradient-to-tr from-[#C9DFF8ff] to-primary opacity-30 sm:left-[calc(50%+36rem)] sm:w-[72.1875rem]"
            style={{
              clipPath:
                "polygon(74.1% 44.1%, 100% 61.6%, 97.5% 26.9%, 85.5% 0.1%, 80.7% 2%, 72.5% 32.5%, 60.2% 62.4%, 52.4% 68.1%, 47.5% 58.3%, 45.2% 34.5%, 27.5% 76.7%, 0.1% 64.9%, 17.9% 100%, 27.6% 76.8%, 76.1% 97.7%, 74.1% 44.1%)",
            }}
          />
        </div>
      </div>
    </div>
  );
}
