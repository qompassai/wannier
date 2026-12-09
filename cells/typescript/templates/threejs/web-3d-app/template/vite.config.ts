import { defineConfig } from "vite";

// Bundler resolution pair ("ESNext" / "bundler" in tsconfig) serves Vite.
// The build is self-contained: every import resolves from node_modules via
// package-lock.json; no CDN or remote module is ever emitted into dist/.
export default defineConfig({
  build: {
    target: "es2022",
    outDir: "dist",
    emptyOutDir: true,
  },
});
