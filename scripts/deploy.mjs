/**
 * Deploys the website and the API to Cloudflare: `npm run deploy`. Docker must be running.
 *
 * The API's DATABASE_URL comes from deploy/cloudflare/.env.cloud, which `db:setup --cloud` writes.
 * Workers Builds has no such file, so there it comes from the build secret DATABASE_URL.
 */
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { rootDir } from "./supabase.mjs";

const projectDir = join(rootDir, "deploy", "cloudflare");
const secretsFile = join(projectDir, ".env.cloud");
const cfDir = join(projectDir, "node_modules", "cf");

// cf prefers values of the environment to those in the file, so only the file may have one.
const { DATABASE_URL, ...env } = process.env;

function run(args) {
  const result = spawnSync(process.execPath, args, { cwd: projectDir, stdio: "inherit", env });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}

if (!existsSync(secretsFile)) {
  if (!DATABASE_URL) {
    console.error(
      process.env.WORKERS_CI
        ? "DATABASE_URL is missing. Add it in Cloudflare: Settings > Build > Build variables and secrets."
        : "Run `npm run db:setup -- --cloud` first; see deploy/cloudflare/README.md.",
    );
    process.exit(1);
  }
  writeFileSync(secretsFile, `DATABASE_URL=${DATABASE_URL}\n`, { mode: 0o600 });
}

if (!existsSync(cfDir)) run([process.env.npm_execpath, "ci"]);
const { bin } = JSON.parse(readFileSync(join(cfDir, "package.json"), "utf8"));
run([join(cfDir, typeof bin === "string" ? bin : bin.cf), "deploy", "--secrets-file", ".env.cloud", ...process.argv.slice(2)]);
