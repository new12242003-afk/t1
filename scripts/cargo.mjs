/**
 * Runs cargo for the backend: `node scripts/cargo.mjs test`.
 *
 * On Windows it uses Rust's GNU toolchain with Rust's own linker and dlltool, so neither
 * Visual Studio nor MinGW is needed. Elsewhere it is plain cargo.
 */
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

const TOOLCHAIN = "stable-x86_64-pc-windows-gnu";
export const backendDir = fileURLToPath(new URL("../backend", import.meta.url));

export function cargoEnv(env = process.env) {
  if (process.platform !== "win32") return env;
  const dlltoolDir = join(homedir(), ".cargo", "llvm-dlltool");
  const dlltool = join(dlltoolDir, "dlltool.exe");
  if (!existsSync(dlltool)) {
    const bin = join(homedir(), ".rustup", "toolchains", TOOLCHAIN, "lib", "rustlib", "x86_64-pc-windows-gnu", "bin");
    const llvmAr = join(bin, "llvm-ar.exe");
    if (!existsSync(llvmAr)) {
      throw new Error(`Run first:\n  rustup toolchain install ${TOOLCHAIN} --component llvm-tools,clippy,rustfmt`);
    }
    // llvm-ar is several tools in one and acts as dlltool when it has that name.
    mkdirSync(dlltoolDir, { recursive: true });
    copyFileSync(llvmAr, dlltool);
  }
  const pathKey = Object.keys(env).find((key) => key.toLowerCase() === "path") ?? "PATH";
  const path = [dlltoolDir, join(homedir(), ".cargo", "bin"), env[pathKey]].join(delimiter);
  return { ...env, [pathKey]: path, RUSTUP_TOOLCHAIN: TOOLCHAIN };
}

/** Runs cargo in backend/ and stops this process when it fails. */
export function cargo(args, options = {}) {
  const result = spawnSync("cargo", args, { cwd: backendDir, stdio: "inherit", ...options, env: cargoEnv(options.env) });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
  return result;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) cargo(process.argv.slice(2));
