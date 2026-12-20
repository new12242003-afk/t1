import { bindings, defineConfig, defineContainer, exports } from "cf/config";
import * as entrypoint from "./src/index.ts" with { type: "cf-worker" };

// Both images are built from the repository root, because they need backend/ or frontend/.
const web = defineContainer({
  name: "personnel-web",
  schedulingPolicy: "durable-object",
  images: { base: { dockerfile: "./web.Dockerfile", buildContext: "../.." } },
});

const api = defineContainer({
  name: "personnel-api",
  schedulingPolicy: "durable-object",
  images: { base: { dockerfile: "./api.Dockerfile", buildContext: "../.." } },
});

export default defineConfig({
  worker: {
    name: "personnel",
    entrypoint,
    compatibilityDate: "2026-12-16",
    observability: { enabled: true, traces: { enabled: true } },
    // Version URLs would be extra public addresses of an internal system.
    previewUrls: false,
    // Only for `npm run dev`. On Cloudflare the sign-in comes from the Access application.
    access: { dev: { aud: "local", identity: { email: "local@example.com" } } },
    env: {
      DATABASE_URL: bindings.secret(),
    },
    exports: {
      WebContainer: exports.durableObject({ storage: "sqlite", container: web }),
      ApiContainer: exports.durableObject({ storage: "sqlite", container: api }),
    },
  },
  containers: [web, api],
});
