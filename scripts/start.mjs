/** Runs the built API and website on this computer only: `npm start`. Ctrl+C stops both. */
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";
import { backendDir } from "./cargo.mjs";
import { rootDir } from "./supabase.mjs";

const API = "http://127.0.0.1:8080";
const SITE = "http://127.0.0.1:3000";
const frontendDir = join(rootDir, "frontend");
const apiProgram = join(backendDir, "target", "release", process.platform === "win32" ? "api.exe" : "api");
const envFile = join(backendDir, ".env");

if (!existsSync(envFile)) throw new Error("Run `npm run db:setup` first");
if (!existsSync(apiProgram) || !existsSync(join(frontendDir, ".next", "BUILD_ID"))) throw new Error("Run `npm run build` first");
process.loadEnvFile(envFile);

const { DATABASE_URL, ...shared } = process.env;
const next = createRequire(join(frontendDir, "package.json")).resolve("next/dist/bin/next");
const children = [
  // Only the API gets the database password.
  spawn(apiProgram, { stdio: "inherit", env: { ...shared, DATABASE_URL, API_BIND: new URL(API).host } }),
  // Nobody but this computer reaches the website, so the address that Next.js reports can be trusted.
  spawn(process.execPath, [next, "start", "-H", new URL(SITE).hostname, "-p", new URL(SITE).port], {
    cwd: frontendDir,
    stdio: "inherit",
    env: { ...shared, API_URL: API, CLIENT_IP_HEADER: "x-forwarded-for", NEXT_TELEMETRY_DISABLED: "1" },
  }),
];

let isStopping = false;
function stop(code) {
  if (isStopping) return;
  isStopping = true;
  for (const child of children) child.kill();
  process.exitCode = code;
}
for (const child of children) child.on("exit", (code) => stop(code ?? 0));
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => stop(0));

const answers = async (url) => {
  try {
    return (await fetch(url, { redirect: "manual" })).status < 400;
  } catch {
    return false;
  }
};
for (let attempt = 0; attempt < 60 && !isStopping; attempt++) {
  if ((await answers(`${API}/health/live`)) && (await answers(`${SITE}/login`))) {
    console.log(`\nReady: ${SITE}`);
    if (!(await answers(`${API}/health/ready`))) console.log("The database does not answer. Start Docker, then run `npm run db:start`.");
    break;
  }
  await wait(500);
}
