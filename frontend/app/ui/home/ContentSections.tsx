"use client";

import {
  CloudArrowUpIcon,
  LockClosedIcon,
  ServerIcon,
} from "@heroicons/react/20/solid";
import localFont from "next/font/local";
const Aquire = localFont({ src: "../../../public/fonts/Aquire.woff2" });
import Image from "next/image";

export default function ContentSections() {
  return (
    <div className="relative isolate overflow-hidden bg-white px-6 py-12 sm:py-16 lg:overflow-visible lg:px-0">
      <div className="absolute inset-0 -z-10 overflow-hidden">
        <svg
          className="absolute left-[max(50%,25rem)] top-0 h-[64rem] w-[128rem]  stroke-gray-200 [mask-image:radial-gradient(64rem_64rem_at_top,white,transparent)]"
          aria-hidden="true"
        >
          <defs>
            <pattern
              id="e813992c-7d03-4cc4-a2bd-151760b470a0"
              width={200}
              height={200}
              x="50%"
              y={-1}
              patternUnits="userSpaceOnUse"
            >
              <path d="M100 200V.5M.5 .5H200" fill="none" />
            </pattern>
          </defs>
          <svg x="50%" y={-1} className="fill-gray-50">
            <path
              d="M-100.5 0h201v201h-201Z M699.5 0h201v201h-201Z M499.5 400h201v201h-201Z M-300.5 600h201v201h-201Z"
              strokeWidth={0}
            />
          </svg>
          <rect
            width="100%"
            height="100%"
            strokeWidth={0}
            fill="url(#e813992c-7d03-4cc4-a2bd-151760b470a0)"
          />
        </svg>
      </div>
      <div className="mx-auto grid max-w-2xl grid-cols-1 gap-x-8 gap-y-16 lg:mx-0 lg:max-w-none lg:grid-cols-2 lg:items-start lg:gap-y-10">
        <div className="lg:col-span-2 lg:col-start-1 lg:row-start-1 lg:mx-auto lg:grid lg:w-full lg:max-w-7xl lg:grid-cols-2 lg:gap-x-8 lg:px-8">
          <div className="lg:pr-4">
            <div className="lg:max-w-lg">
              <div className=" text-3xl font-bold tracking-tight text-gray-900 sm:text-4xl">
                <p className={Aquire.className}>Why Choose Raccoon?</p>
              </div>
              <div className="text-base font-semibold leading-7 text-indigo-600 mt-8">
                <p className={Aquire.className}>Intuitive Syntax</p>
              </div>
              <p className="mt-2">
                Raccoon’s syntax is designed to be easy to read and write,
                reducing the learning curve for beginners and increasing
                productivity for experienced developers.
              </p>
            </div>
          </div>
        </div>
        <div className="ml-6 -mt-12 p-12 lg:sticky lg:top-4 lg:col-start-2 lg:row-span-2 lg:row-start-1 lg:overflow-hidden ">
          <Image
            className="w-[48rem] max-w-none rounded-xl bg-gray-900 shadow-xl ring-1 ring-gray-400/10 sm:w-[28rem] h-[32rem] sm:h-[42rem]"
            src="/assets/code.png"
            alt=""
            width={2500}
            height={2000}
          />
        </div>
        <div className="lg:col-span-2 lg:col-start-1 lg:row-start-2 lg:mx-auto lg:grid lg:w-full lg:max-w-7xl lg:grid-cols-2 lg:gap-x-8 lg:px-8">
          <div className="lg:pr-4">
            <div className="max-w-xl text-base leading-7 text-gray-700 lg:max-w-lg">
              <ul role="list" className="space-y-8 text-gray-600">
                <li className="flex gap-x-3">
                  <CloudArrowUpIcon
                    className="mt-1 h-5 w-5 flex-none text-indigo-600"
                    aria-hidden="true"
                  />
                  <span>
                    <strong className="font-semibold text-gray-900">
                      <p className={Aquire.className}>High Performance.</p>
                    </strong>{" "}
                    Optimized for speed, Raccoon ensures that your applications
                    run quickly and efficiently.
                  </span>
                </li>
                <li className="flex gap-x-3">
                  <LockClosedIcon
                    className="mt-1 h-5 w-5 flex-none text-indigo-600"
                    aria-hidden="true"
                  />
                  <span>
                    <strong className="font-semibold text-gray-900">
                      <p className={Aquire.className}>Cross-Platform</p>
                    </strong>{" "}
                    Develop once, deploy anywhere. Raccoon supports multiple
                    platforms, allowing you to build versatile applications.
                  </span>
                </li>
                <li className="flex gap-x-3">
                  <ServerIcon
                    className="mt-1 h-5 w-5 flex-none text-indigo-600"
                    aria-hidden="true"
                  />
                  <span>
                    <strong className="font-semibold text-gray-900">
                      <p className={Aquire.className}>
                        Robust Standard Library
                      </p>
                    </strong>{" "}
                    Packed with powerful utilities and modules, Raccoon’s
                    standard library helps you tackle common tasks effortlessly.
                  </span>
                </li>
                <li className="flex gap-x-3">
                  <ServerIcon
                    className="mt-1 h-5 w-5 flex-none text-indigo-600"
                    aria-hidden="true"
                  />
                  <span>
                    <strong className="font-semibold text-gray-900">
                      <p className={Aquire.className}>Strong Community</p>
                    </strong>{" "}
                    Join a growing community of developers who are passionate
                    about Raccoon. Share knowledge, collaborate on projects, and
                    contribute to the language’s evolution.
                  </span>
                </li>
              </ul>
              <p className="mt-8">
                Raccoon combines the best aspects of modern programming
                languages with unique features that enhance both usability and
                performance. Whether you are building a simple app or a complex
                system, Raccoon’s powerful and flexible environment supports
                your goals and accelerates your development process.
              </p>
              <div className="mt-16 text-2xl font-bold tracking-tight text-gray-900">
                <p className={Aquire.className}>Join the Raccoon Revolution</p>
              </div>
              <p className="mt-6">
                Raccoon is more than just a programming language, it&apos;s a
                revolution in the way we think about and write code. Embrace the
                future of programming with Raccoon and become a part of our
                vibrant and innovative community.
              </p>
              <p className="mt-6">
                Download Raccoon Today and start creating amazing applications
                with ease and efficiency!
              </p>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
