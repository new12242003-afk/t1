/**
 * Prepares the local database: `npm run db:setup`. Safe to run again.
 *
 * 1. starts Supabase (Docker must be running) and applies new migrations
 * 2. adds the synthetic hospital, unless --no-demo is given
 * 3. gives the API's login role a new random password and writes it to backend/.env
 * 4. creates or resets the administrator `admin`
 *
 * The administrator's password comes from ADMIN_PASSWORD or is asked for.
 */
import { spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline/promises";
import { backendDir, cargo } from "./cargo.mjs";
import { rootDir, runSql, supabase } from "./supabase.mjs";

const ADMIN = "admin";

async function adminPassword() {
  if (process.env.ADMIN_PASSWORD) return process.env.ADMIN_PASSWORD;
  const prompt = createInterface({ input: process.stdin, output: process.stdout });
  const answer = await prompt.question(`Password for the account "${ADMIN}": `);
  prompt.close();
  return answer;
}

/** Replaces one variable and keeps everything else in the file. */
function writeEnv(name, value) {
  const path = join(backendDir, ".env");
  const others = existsSync(path) ? readFileSync(path, "utf8").split(/\r?\n/).filter((line) => line && !line.startsWith(`${name}=`)) : [];
  writeFileSync(path, [...others, `${name}=${value}`, ""].join("\n"), { mode: 0o600 });
}

const password = await adminPassword();
if (!password) throw new Error("The administrator needs a password");

console.log("1/4 database and migrations");
supabase(["db", "start"]);
supabase(["migration", "up"]);

if (!process.argv.includes("--no-demo")) {
  console.log("2/4 synthetic data");
  const demo = spawnSync(process.execPath, ["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", join(rootDir, "supabase/demo/build-sql.ts")], {
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (demo.status !== 0) throw new Error(demo.stderr);
  runSql(demo.stdout);
}

console.log("3/4 login of the API");
const apiPassword = randomBytes(32).toString("hex");
runSql(`alter role app_api password '${apiPassword}'`);
writeEnv("DATABASE_URL", `postgres://app_api:${apiPassword}@127.0.0.1:54322/postgres?sslmode=disable`);

console.log("4/4 administrator");
const adminSql = cargo(["run", "--quiet", "--release", "-p", "api", "--", "admin-sql", ADMIN], {
  input: `${password}\n`,
  encoding: "utf8",
  stdio: ["pipe", "pipe", "inherit"],
}).stdout;
runSql(adminSql);
console.log(`Done. Sign in as "${ADMIN}".`);
