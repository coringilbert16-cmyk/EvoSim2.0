import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const webDir = resolve(scriptDir, "..");
const repoRoot = resolve(webDir, "..");

function run(command, args) {
  const result = spawnSync(command, args, { cwd: repoRoot, stdio: "inherit", shell: process.platform === "win32" });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}

run("rustup", ["target", "add", "wasm32-unknown-unknown"]);
run("cargo", ["build", "--release", "--target", "wasm32-unknown-unknown", "-p", "evosim-core", "--lib"]);

const artifact = resolve(repoRoot, "target/wasm32-unknown-unknown/release/evosim_core.wasm");
const publicDir = resolve(webDir, "public");
mkdirSync(publicDir, { recursive: true });
copyFileSync(artifact, resolve(publicDir, "evosim_core.wasm"));
console.log("Built and copied the authoritative EvoSim Rust WebAssembly module.");
