import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
import { chromium } from "playwright";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const webDir = resolve(scriptDir, "..");
const screenshotDir = resolve(webDir, "artifacts");
const port = 4173;
const server = spawn("npm", ["run", "preview", "--", "--host", "127.0.0.1", "--port", String(port), "--strictPort"], {
  cwd: webDir,
  stdio: "inherit",
  shell: process.platform === "win32",
});

let browser;
try {
  const url = `http://127.0.0.1:${port}`;
  let ready = false;
  for (let attempt = 0; attempt < 60; attempt += 1) {
    try {
      const response = await fetch(url);
      if (response.ok) { ready = true; break; }
    } catch {}
    await delay(500);
  }
  assert.ok(ready, "Vite preview server did not become ready");

  browser = await chromium.launch({ headless: true });
  const page = await browser.newPage({ viewport: { width: 1440, height: 1000 }, deviceScaleFactor: 1 });
  const pageErrors = [];
  page.on("pageerror", (error) => pageErrors.push(error.message));
  await page.goto(url, { waitUntil: "networkidle" });
  await page.waitForFunction(() => document.querySelectorAll(".world-map svg g").length === 721);

  const renderedPatches = await page.locator(".world-map svg g").count();
  assert.equal(renderedPatches, 721, "browser must render all authoritative world patches");
  assert.equal(await page.getByText("Uniform D-glucose stock").count(), 1, "browser must identify the finite glucose layer");
  assert.equal(await page.getByText("D-glucose total stock").count(), 1, "browser inspector must expose authoritative glucose stock");
  assert.equal(await page.locator(".map-legend .glucose-key").count(), 1, "glucose legend key must be rendered");
  assert.equal(await page.locator(".map-legend .aspartate-key").count(), 1, "aspartate legend key must be rendered");
  const glucosePerPatch = await page.locator(".inspector dl div").filter({ hasText: "D-glucose / patch" }).locator("dd").textContent();
  const glucoseTotal = await page.locator(".inspector dl div").filter({ hasText: "D-glucose total stock" }).locator("dd").textContent();
  assert.equal(glucosePerPatch?.trim(), "1.000e-17 mol", "renderer must show the actual finite per-patch glucose quantity");
  assert.equal(glucoseTotal?.trim(), "7.210e-15 mol", "renderer must show the conserved finite world glucose total");
  const initialTick = await page.locator(".metrics article").nth(0).locator("strong").textContent();
  assert.equal(initialTick?.trim(), "0");
  const founderCount = await page.locator(".metrics article").nth(2).locator("strong").textContent();
  assert.equal(founderCount?.trim(), "0", "environment bootstrap must not fabricate a founder");

  await page.getByRole("button", { name: "Step forward" }).click();
  await page.waitForFunction(() => document.querySelector(".metrics article strong")?.textContent?.trim() === "1");
  assert.deepEqual(pageErrors, [], "browser page must not emit uncaught JavaScript errors");

  await mkdir(screenshotDir, { recursive: true });
  const screenshotPath = resolve(screenshotDir, "m1-reference-world.png");
  await page.screenshot({ path: screenshotPath, fullPage: true });
  console.log(`Browser smoke test passed: ${renderedPatches} authoritative SVG patches rendered, tick advanced 0→1, founder count remained zero. Screenshot: ${screenshotPath}`);
} finally {
  if (browser) await browser.close();
  server.kill();
}
