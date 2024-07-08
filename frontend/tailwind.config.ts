import type { Config } from "tailwindcss";

const config: Config = {
  content: [
    "./pages/**/*.{js,ts,jsx,tsx,mdx}",
    "./components/**/*.{js,ts,jsx,tsx,mdx}",
    "./app/**/*.{js,ts,jsx,tsx,mdx}",
  ],
  theme: {
    colors: {
      pink: "#f72585ff",
      fandango: "#b5179eff",
      grape: "#7209b7ff", //secondary
      "federal-blue": "#03045Eff",
      "resolution-blue": "#02248Aff",
      "cobalt-blue": "#0044B6ff", 
      "tang-blue": "#0056C7ff",
      "celtic-blue": "#0067D8ff",
      "united-nations-blue": "#4893E4ff",//primary
      "jordy-blue": "#90BEEFff",
      "uranian-blue": "#ADCFF4ff",//accent
      "columbia-blue": "#C9DFF8ff",
    },
    extend: {
      backgroundImage: {
        "gradient-radial": "radial-gradient(var(--tw-gradient-stops))",
        "gradient-conic":
          "conic-gradient(from 180deg at 50% 50%, var(--tw-gradient-stops))",
      },
    },
  },
  plugins: [require("daisyui")],
  daisyui: {
    themes: [
      {
        mytheme: {
          primary: "#4893E4ff",
          secondary: "#7209b7ff",
          accent: "#C9DFF8ff",
          "base-100": "#ffffff",
        },
      },
    ],
    darkTheme: "light", // name of one of the included themes for dark mode
    base: true, // applies background color and foreground color for root element by default
    styled: true, // include daisyUI colors and design decisions for all components
    utils: true, // adds responsive and modifier utility classes
    prefix: "", // prefix for daisyUI classnames (components, modifiers and responsive class names. Not colors)
    logs: true, // Shows info about daisyUI version and used config in the console when building your CSS
    themeRoot: ":root", // The element that receives theme color CSS variables
  },
};
export default config;
