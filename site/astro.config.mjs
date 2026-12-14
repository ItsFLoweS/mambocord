import { defineConfig } from "astro/config";

// Static site for https://github.com/ItsFLoweS/mambocord, deployed to GitHub Pages by .github/workflows/pages.yml.
export default defineConfig({
  site: "https://github.com/ItsFLoweS/mambocord",
  trailingSlash: "ignore",
  build: { format: "directory" },
});
