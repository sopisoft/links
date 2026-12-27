import { defineConfig } from "vite";

export default defineConfig({
  resolve: {
    // MFM code blocks use plain text without embedding Shiki's entire grammar set.
    alias: [
      {
        find: /^shiki$/,
        replacement: new URL("./src/web/plain-code.ts", import.meta.url).pathname,
      },
    ],
  },
  base: "/assets/app/",
  build: {
    manifest: true,
    assetsDir: "",
    rolldownOptions: { input: "src/web/main.ts" },
  },
});
