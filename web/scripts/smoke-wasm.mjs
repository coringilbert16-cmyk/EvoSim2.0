import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const scriptDir = fileURLToPath(new URL(".", import.meta.url));
const wasmPath = resolve(scriptDir, "../public/evosim_core.wasm");
const bytes = await readFile(wasmPath);
const { instance } = await WebAssembly.instantiate(bytes, {});
const wasm = instance.exports;

for (const name of [
  "memory",
  "evosim_initialize",
  "evosim_step",
  "evosim_projection_ptr",
  "evosim_projection_len",
  "evosim_error_ptr",
  "evosim_error_len",
]) {
  assert.ok(name in wasm, `WebAssembly bridge is missing export: ${name}`);
}

function readUtf8(pointerName, lengthName) {
  const pointer = wasm[pointerName]();
  const length = wasm[lengthName]();
  return new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, pointer, length));
}

function projection() {
  return JSON.parse(readUtf8("evosim_projection_ptr", "evosim_projection_len"));
}

function checkStatus(status) {
  if (status === 0) return;
  const error = readUtf8("evosim_error_ptr", "evosim_error_len");
  throw new Error(error || `Rust bridge returned status ${status}`);
}

checkStatus(wasm.evosim_initialize());
const initial = projection();
assert.equal(initial.projection_schema_version, 3);
assert.equal(initial.world_id, "world:m1-reference:browser");
assert.equal(initial.tick, 0);
assert.equal(initial.patches.length, 721);
assert.equal(initial.organisms.length, 0, "environment bootstrap must not invent a founder");

const patchAmounts = initial.patches.map((patch) => {
  const entry = patch.material_inventory.find(
    (material) => material.material_id === "material:chebi-29991-l-aspartate",
  );
  assert.ok(entry, `patch ${patch.id} is missing its configured aspartate stock`);
  assert.equal(entry.quantity_basis, "mol");
  return entry.quantity_value;
});
const amountCounts = new Map();
for (const amount of patchAmounts) amountCounts.set(amount, (amountCounts.get(amount) ?? 0) + 1);
assert.equal(amountCounts.size, 2, "reference field should preserve its two configured concentration levels");
assert.deepEqual([...amountCounts.values()].sort((a, b) => a - b), [58, 663]);

checkStatus(wasm.evosim_step());
const stepped = projection();
assert.equal(stepped.tick, 1);
assert.equal(stepped.patches.length, 721);
console.log("WASM smoke test passed: real Rust M1 world, 721 finite patches, 663 background + 58 hotspot allocations, no fabricated founder, and authoritative tick advancement.");
