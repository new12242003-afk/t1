/** Runs the project's own Supabase CLI, and SQL through it. */
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const rootDir = fileURLToPath(new URL("..", import.meta.url));
const manifest = createRequire(import.meta.url).resolve("supabase/package.json");
const { bin } = createRequire(import.meta.url)(manifest);
const cli = join(dirname(manifest), typeof bin === "string" ? bin : bin.supabase);

export function supabase(args, options = {}) {
  const result = spawnSync(process.execPath, [cli, ...args], { cwd: rootDir, encoding: "utf8", stdio: ["inherit", "pipe", "pipe"], ...options });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`supabase ${args[0]} ${args[1] ?? ""} failed:\n${result.stdout}${result.stderr}`);
  return result.stdout;
}

/**
 * Runs SQL as the owner of the local database, or of the one that `target` selects (`--remote=<ref>`).
 * It travels in a file, not in the process list.
 */
export function runSql(sql, target = []) {
  const dir = mkdtempSync(join(tmpdir(), "personnel-sql-"));
  try {
    const file = join(dir, "statement.sql");
    writeFileSync(file, sql, { mode: 0o600 });
    return supabase(["db", "query", "--file", file, ...target]);
  } finally {
    rmSync(dir, { recursive: true });
  }
}
