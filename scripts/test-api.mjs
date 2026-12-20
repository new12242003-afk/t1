/**
 * Runs all backend tests: `npm run test:api`.
 *
 * The tests get their own database, personnel_test, rebuilt from the local one each time,
 * so they never touch the data you work with. Needs `npm run db:setup` first.
 */
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { backendDir, cargo } from "./cargo.mjs";

const CONTAINER = "supabase_db_hospital-personnel";
const TEST_DATABASE = "personnel_test";

function inContainer(script) {
  const result = spawnSync("docker", ["exec", CONTAINER, "bash", "-euo", "pipefail", "-c", script], { encoding: "utf8" });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(result.stderr || result.stdout);
}

inContainer(`
  psql -U postgres -X -q -v ON_ERROR_STOP=1 -c 'drop database if exists ${TEST_DATABASE} with (force)' -c 'create database ${TEST_DATABASE}'
  psql -U postgres -X -q -v ON_ERROR_STOP=1 -d ${TEST_DATABASE} -c 'create schema if not exists extensions' \
    -c 'create extension pg_trgm schema extensions' -c 'create extension btree_gist schema extensions'
  pg_dump -U postgres -n app -n audit -n app_private postgres | psql -U postgres -X -q -v ON_ERROR_STOP=1 -d ${TEST_DATABASE} > /dev/null
`);

process.loadEnvFile(join(backendDir, ".env"));
const url = new URL(process.env.DATABASE_URL);
url.pathname = `/${TEST_DATABASE}`;
const owner = new URL(url);
owner.username = "postgres";
owner.password = "postgres";

cargo(["test", "--workspace", ...process.argv.slice(2), "--", "--include-ignored"], {
  env: { ...process.env, TEST_DATABASE_URL: url.href, TEST_OWNER_URL: owner.href },
});
