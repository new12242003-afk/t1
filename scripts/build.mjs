/** Builds the API and the website for this computer: `npm run build`. */
import { spawnSync } from "node:child_process";
import { cargo } from "./cargo.mjs";
import { rootDir } from "./supabase.mjs";

// Cloudflare's build machine has no Rust. There, `npm run deploy` builds both as container images.
if (process.env.WORKERS_CI) {
  console.log("Nothing to build here: the deploy command builds the container images.");
} else {
  cargo(["build", "--release"]);
  const website = spawnSync("npm --prefix frontend run build", { cwd: rootDir, stdio: "inherit", shell: true });
  if (website.error) throw website.error;
  process.exitCode = website.status ?? 1;
}
