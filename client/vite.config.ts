import { defineConfig } from "vite";

const gateway = process.env.A2_GATEWAY_URL ?? "http://127.0.0.1:8787";

export default defineConfig({
  server: {
    host: "127.0.0.1",
    port: 5173,
    proxy: { "/v1": { target: gateway, changeOrigin: false } },
  },
  preview: {
    host: "127.0.0.1",
    port: 4173,
    proxy: { "/v1": { target: gateway, changeOrigin: false } },
  },
});
