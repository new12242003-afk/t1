/**
 * Prepares the local database: `npm run db:setup`. Safe to run again.
 *
 * 1. starts Supabase (Docker must be running) and applies new migrations
 * 2. adds the synthetic hospital, unless --no-demo is given
 * 3. gives the API's login role a new random password and writes it to backend/.env
 * 4. creates or resets the administrator `admin`
 *
 * The administrator's password comes from ADMIN_PASSWORD or is asked for.
 *
 * For a hosted Supabase project, after `npx supabase login`:
 *   npm run db:setup -- --cloud "<session pooler connection string>"
 * Copy the string from Connect in the Supabase dashboard; its password is not needed. The steps
 * are the same, but DATABASE_URL goes to deploy/cloudflare/.env.cloud. Synthetic data is only
 * added with --demo.
 *
 * --only-admin does step 4 alone, so the API keeps its password.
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

/** Where the database is, how the Supabase CLI reaches it, and what the API needs to log in. */
function databaseTarget() {
  const at = process.argv.indexOf("--cloud");
  if (at === -1) {
    return {
      envFile: join(backendDir, ".env"),
      cli: [],
      withDemo: !process.argv.includes("--no-demo"),
      url: (password) => `postgres://app_api:${password}@127.0.0.1:54322/postgres?sslmode=disable`,
    };
  }
  // The password in the copied string is the placeholder [YOUR-PASSWORD], which is not a valid URL.
  const match = /^postgres(?:ql)?:\/\/postgres\.([a-z]{20})(?::.*)?@([a-z0-9-]+\.pooler\.supabase\.com):5432\/postgres/.exec(process.argv[at + 1] ?? "");
  if (!match) throw new Error("--cloud needs the connection string of the session pooler (port 5432)");
  const [, ref, host] = match;
  return {
    envFile: join(rootDir, "deploy", "cloudflare", ".env.cloud"),
    cli: [`--remote=${ref}`, "--yes"],
    withDemo: process.argv.includes("--demo"),
    url: (password) => `postgres://app_api.${ref}:${password}@${host}:5432/postgres?sslmode=verify-full&sslrootcert=/etc/ssl/supabase-ca.crt`,
  };
}

/** Replaces one variable and keeps everything else in the file. */
function writeEnv(path, name, value) {
  const others = existsSync(path) ? readFileSync(path, "utf8").split(/\r?\n/).filter((line) => line && !line.startsWith(`${name}=`)) : [];
  writeFileSync(path, [...others, `${name}=${value}`, ""].join("\n"), { mode: 0o600 });
}

const target = databaseTarget();
const onlyAdmin = process.argv.includes("--only-admin");
const password = await adminPassword();
if (!password) throw new Error("The administrator needs a password");
if (target.cli.length > 0 && password.length < 12) throw new Error("A hosted database needs an administrator password of 12 characters or more");

if (!onlyAdmin) {
  console.log("1/4 database and migrations");
  if (target.cli.length > 0) {
    supabase(["db", "push", ...target.cli]);
  } else {
    supabase(["db", "start"]);
    supabase(["migration", "up"]);
  }
}

if (!onlyAdmin && target.withDemo) {
  console.log("2/4 synthetic data");
  const demo = spawnSync(process.execPath, ["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", join(rootDir, "supabase/demo/build-sql.ts")], {
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (demo.status !== 0) throw new Error(demo.stderr);
  runSql(demo.stdout, target.cli);
}

if (!onlyAdmin) {
  console.log("3/4 login of the API");
  const apiPassword = randomBytes(32).toString("hex");
  runSql(`alter role app_api password '${apiPassword}'`, target.cli);
  writeEnv(target.envFile, "DATABASE_URL", target.url(apiPassword));
}

console.log("4/4 administrator");
const adminSql = cargo(["run", "--quiet", "--release", "-p", "api", "--", "admin-sql", ADMIN], {
  input: `${password}\n`,
  encoding: "utf8",
  stdio: ["pipe", "pipe", "inherit"],
}).stdout;
runSql(adminSql, target.cli);
console.log(`Done. Sign in as "${ADMIN}".`);
