const $ = id => document.getElementById(id);
const activeTasks = new Set();
let setupPending = false;

function log(text) {
  const out = $("output");
  out.textContent += text;
  out.scrollTop = out.scrollHeight;
}
function updateTaskUi() {
  $("taskState").textContent = activeTasks.size ? `Running: ${[...activeTasks].join(", ")}` : "Idle";
  $("stop").disabled = activeTasks.size === 0;
  $("dependencies").disabled = !window.repoReady || activeTasks.has("setup");
  $("sync").disabled = !window.repoFolderExists || activeTasks.has("sync");
  $("verify").disabled = !window.repoReady || activeTasks.has("verify");
  $("sim").disabled = !window.repoReady || activeTasks.has("sim");
  $("gui").disabled = !window.repoReady || activeTasks.has("gui");
  $("openRepo").disabled = !window.repoFolderExists;
  $("setup").disabled = window.repoFolderExists || activeTasks.has("setup");
}
function setTask(id) {
  if (id) activeTasks.add(id);
  updateTaskUi();
}

async function refreshRequirements() {
  const target = $("requirements");
  try {
    const items = await window.evosim.prerequisites();
    target.replaceChildren(...items.map(item => {
      const row = document.createElement("div");
      row.className = "requirement";
      const status = document.createElement("span");
      status.className = item.available ? "available" : "missing";
      status.textContent = item.available ? "READY" : "MISSING";
      const label = document.createElement("strong");
      label.textContent = item.name;
      const detail = document.createElement("span");
      detail.textContent = item.neededFor;
      row.append(status, label, detail);
      return row;
    }));
  } catch (e) {
    target.textContent = `Could not inspect local tools: ${e.message}`;
  }
}

async function refresh() {
  try {
    const s = await window.evosim.status();
    window.repoReady = s.exists && s.trusted && s.branch === "implementation/step-0-foundation";
    window.repoFolderExists = s.folderExists;
    window.repoDirty = s.dirty;
    $("repoPath").textContent = s.path;
    $("repoDot").classList.toggle("online", window.repoReady);
    const state = !s.folderExists ? "Repository not set up"
      : !s.exists ? "Existing folder is not a Git clone — will not overwrite"
      : !s.trusted ? "Unexpected repository remote"
      : s.branch !== "implementation/step-0-foundation" ? "Unexpected branch"
      : s.dirty ? "Repository ready · local changes will be preserved during sync"
      : "Repository ready";
    $("repoState").textContent = state;
    $("branch").textContent = `Branch: ${s.branch || "—"}`;
    $("commit").textContent = `Commit: ${s.commit || "—"}`;
    $("dirty").textContent = `Working tree: ${s.exists ? (s.dirty ? "modified · auto-preserved on sync" : "clean") : "—"}`;
    $("setup").textContent = s.folderExists ? "Project folder already exists" : "Clone project once";
    updateTaskUi();
  } catch (e) {
    log(`Status error: ${e.message}\n`);
  }
}
async function run(command) {
  try {
    log(`\n\n========== ${command.toUpperCase()} ==========\n`);
    setTask(command);
    const result = await window.evosim.run(command);
    log(`Started process (PID ${result.pid || "pending"})\n`);
  } catch (e) {
    activeTasks.delete(command);
    updateTaskUi();
    log(`ERROR: ${e.message}\n`);
  }
}

$("setup").addEventListener("click", async () => {
  try {
    setTask("setup");
    log("\n========== CLONE PROJECT ==========\n");
    const result = await window.evosim.clone();
    if (result.alreadyPresent) {
      activeTasks.delete("setup");
      log("Repository already exists.\n");
    } else {
      setupPending = true;
      log(`Cloning repository into ${result.path}...\n`);
    }
    await refresh();
  } catch (e) {
    activeTasks.delete("setup");
    updateTaskUi();
    log(`ERROR: ${e.message}\n`);
  }
});
$("dependencies").addEventListener("click", () => run("setup"));
$("sync").addEventListener("click", async () => {
  try {
    setTask("sync");
    const result = await window.evosim.sync();
    log(`Started safe sync (PID ${result.pid}).\n`);
  } catch (e) {
    activeTasks.delete("sync");
    updateTaskUi();
    log(`SYNC REFUSED: ${e.message}\n`);
  }
});
$("verify").addEventListener("click", () => run("verify"));
$("sim").addEventListener("click", () => run("sim"));
$("gui").addEventListener("click", () => run("gui"));
$("refresh").addEventListener("click", refresh);
$("checkTools").addEventListener("click", refreshRequirements);
$("openRepo").addEventListener("click", () => window.evosim.openRepo());
$("openLogs").addEventListener("click", () => window.evosim.openLogs());
$("clear").addEventListener("click", () => $("output").textContent = "");
$("stop").addEventListener("click", async () => {
  for (const id of [...activeTasks]) {
    try { await window.evosim.stop(id); }
    catch (e) { log(`Could not stop ${id}: ${e.message}\n`); }
  }
  log("\nStop requested for active tasks.\n");
});

window.evosim.onOutput(({ id, text }) => log(text));
window.evosim.onExit(async ({ id, code }) => {
  log(`\n[${id}] completed with exit code ${code}\n`);
  activeTasks.delete(id);
  if (id === "setup" && setupPending && code === 0) {
    setupPending = false;
    log("Repository clone complete. Select Install / update dependencies next.\n");
  }
  await refresh();
});

(async () => {
  const info = await window.evosim.info();
  $("version").textContent = `VERSION ${info.version}`;
  $("repoPath").textContent = info.repoPath;
  await refresh();
  await refreshRequirements();
})();
