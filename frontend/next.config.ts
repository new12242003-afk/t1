import type { NextConfig } from "next";

const securityHeaders = [
  { key: "X-Content-Type-Options", value: "nosniff" },
  { key: "X-Frame-Options", value: "DENY" },
  { key: "Referrer-Policy", value: "same-origin" },
  // Browsers ignore this over plain HTTP, so it does not affect `npm start`.
  { key: "Strict-Transport-Security", value: "max-age=31536000" },
];

const nextConfig: NextConfig = {
  cacheComponents: true,
  partialPrefetching: true,
  poweredByHeader: false,
  // Set by deploy/cloudflare/web.Dockerfile; `npm start` needs the normal output.
  output: process.env.BUILD_STANDALONE === "1" ? "standalone" : undefined,
  headers: async () => [{ source: "/:path*", headers: securityHeaders }],
  turbopack: {
    // The repository root has its own lockfile for the Supabase CLI.
    root: __dirname,
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
};

export default nextConfig;
