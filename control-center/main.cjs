const { app, BrowserWindow, ipcMain, shell } = require("electron");
const { spawn, execFile } = require("node:child_process");
const { promisify } = require("node:util");
const path = require("node:path");
const fs = require("node:fs");
const os = require("node:os");
const execFileAsync = promisify(execFile);

const OWNER = "coringilbert16-cmyk";
const REPO = "EvoSim2.0";
const BRANCH = "implementation/step-0-foundation";
const REMOTE = `https://github.com/${OWNER}/${REPO}.git`;
const REPO_DIR = path.join(app.getPath("documents"), REPO);
const LOG_DIR = path.join(app.getPath("userData"), "logs");
fs.mkdirSync(LOG_DIR, { recursive: true });
const LOG_FILE = path.join(LOG_DIR, `control-center-${new Date().toISOString().replace(/[:.]/g, "-")}.log`);
const processes = new Map();
let mainWindow;

function send(channel, payload) {
  if (mainWindow && !mainWindow.isDestroyed()) mainWindow.webContents.send(channel, payload);
}
function createWindow() {
  mainWindow = new BrowserWindow({
    width: 1180, height: 820, minWidth: 900, minHeight: 640,
    title: "EvoSim2.0 Control Center",
    backgroundColor: "#101820",
    webPreferences: { preload: path.join(__dirname, "preload.cjs"), contextIsolation: true, nodeIntegration: false, sandbox: true }
  });
  mainWindow.webContents.setWindowOpenHandler(() => ({ action: "deny" }));
  mainWindow.webContents.on("will-navigate", event => event.preventDefault());
  mainWindow.loadFile(path.join(__dirname, "index.html"));
}
async function commandExists(command) {
  try { await execFileAsync("where.exe", [command], { windowsHide: true }); return true; }
  catch { return false; }
}
async function ensureGit() {
  if (!(await commandExists("git"))) throw new Error("Git for Windows is required. Install it, reopen this application, and retry.");
}
async function repoStatus() {
  const folderExists = fs.existsSync(REPO_DIR);
  if (!fs.existsSync(path.join(REPO_DIR, ".git"))) {
    return { exists: false, folderExists, path: REPO_DIR, trusted: false, dirty: false };
  }
  const run = async (...args) => (await execFileAsync("git", args, { cwd: REPO_DIR, windowsHide: true })).stdout.trim();
  const [branch, commit, status, remote] = await Promise.all([
    run("branch", "--show-current"), run("log", "-1", "--format=%h %s"),
    run("status", "--short"), run("remote", "get-url", "origin")
  ]);
  return { exists: true, folderExists: true, trusted: remote === REMOTE, path: REPO_DIR, branch, commit, dirty: status.length > 0, status, remote };
}
function emitLog(id, text) {
  const value = String(text);
  fs.appendFileSync(LOG_FILE, `[${new Date().toISOString()}] [${id}] ${value}`);
  send("task:output", { id, text: value });
}
function runProcess(id, executable, args, options = {}) {
  if (processes.has(id)) throw new Error(`Task '${id}' is already running.`);
  const child = spawn(executable, args, { cwd: options.cwd || REPO_DIR, windowsHide: true, shell: false });
  processes.set(id, child);
  emitLog(id, `> ${executable} ${args.join(" ")}`);
  child.stdout.on("data", data => emitLog(id, data.toString()));
  child.stderr.on("data", data => emitLog(id, data.toString()));
  child.on("error", error => { emitLog(id, `ERROR: ${error.message}`); processes.delete(id); send("task:exit", { id, code: -1 }); });
  child.on("close", code => { processes.delete(id); emitLog(id, `\nProcess exited with code ${code}.`); send("task:exit", { id, code }); });
  return { id, pid: child.pid };
}
async function cloneRepository() {
  await ensureGit();
  if (fs.existsSync(path.join(REPO_DIR, ".git"))) {
    const status = await repoStatus();
    if (!status.trusted) throw new Error("The Documents\\EvoSim2.0 folder is a Git repository, but its origin is not the official EvoSim2.0 remote.");
    return { alreadyPresent: true, status };
  }
  if (fs.existsSync(REPO_DIR) && fs.readdirSync(REPO_DIR).length) {
    throw new Error(`Target folder already exists and is not an EvoSim2.0 clone: ${REPO_DIR}. Move or rename that folder deliberately; the Control Center will not overwrite it.`);
  }
  fs.mkdirSync(path.dirname(REPO_DIR), { recursive: true });
  emitLog("setup", `Cloning ${REMOTE} (branch ${BRANCH}) into ${REPO_DIR}\n`);
  runProcess("setup", "git", ["clone", "--branch", BRANCH, "--single-branch", REMOTE, REPO_DIR], { cwd: os.homedir() });
  return { started: true, path: REPO_DIR };
}
function powershell(command) {
  const script = path.join(REPO_DIR, "evosim.ps1");
  if (!fs.existsSync(script)) throw new Error("Repository launcher was not found. Clone the approved project branch first.");
  return runProcess(command, "powershell.exe", ["-NoLogo", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", script, "-Command", command, "-Branch", BRANCH]);
}

app.whenReady().then(createWindow);
app.on("window-all-closed", () => { if (process.platform !== "darwin") app.quit(); });
app.on("before-quit", () => {
  for (const child of processes.values()) {
    if (child.pid) spawn("taskkill", ["/pid", String(child.pid), "/T", "/F"], { windowsHide: true });
  }
});

ipcMain.handle("app:info", () => ({ version: app.getVersion(), repoPath: REPO_DIR, branch: BRANCH }));
ipcMain.handle("app:prerequisites", async () => {
  const requirements = [
    { name: "Git for Windows", command: "git", neededFor: "Clone and update the project" },
    { name: "Windows PowerShell", command: "powershell.exe", neededFor: "Run project tasks" },
    { name: "Rust Cargo", command: "cargo", neededFor: "Build and test the simulation engine" },
    { name: "Rust compiler", command: "rustc", neededFor: "Build and test the simulation engine" },
    { name: "Node.js", command: "node", neededFor: "Build and run the research GUI" },
    { name: "npm", command: "npm", neededFor: "Install GUI dependencies" },
    { name: "Python", command: "python", neededFor: "Run analysis and Python tests" }
  ];
  return Promise.all(requirements.map(async item => ({
    ...item, available: await commandExists(item.command)
  })));
});

ipcMain.handle("repo:status", async () => repoStatus());
ipcMain.handle("repo:clone", async () => cloneRepository());
let syncInProgress = false;
async function gitSync() {
  if (syncInProgress) throw new Error("An update is already running.");
  syncInProgress = true;
  let stashCreated = false;
  let stashAfter = null;
  const runGit = async (...args) => {
    emitLog("sync", `> git ${args.join(" ")}\n`);
    try {
      const result = await execFileAsync("git", args, {
        cwd: REPO_DIR, windowsHide: true, maxBuffer: 10 * 1024 * 1024
      });
      if (result.stdout) emitLog("sync", result.stdout);
      if (result.stderr) emitLog("sync", result.stderr);
      return result.stdout.trim();
    } catch (error) {
      if (error.stdout) emitLog("sync", error.stdout);
      if (error.stderr) emitLog("sync", error.stderr);
      throw new Error(`git ${args[0]} failed: ${String(error.stderr || error.message).trim()}`);
    }
  };
  const readStashRef = async () => {
    try { return await runGit("rev-parse", "-q", "--verify", "refs/stash"); }
    catch { return null; }
  };
  const restoreStash = async () => {
    if (!stashCreated) return;
    emitLog("sync", "Restoring your local changes...\n");
    await runGit("stash", "pop", "--index");
    stashCreated = false;
    emitLog("sync", "Local changes restored successfully.\n");
  };
  try {
    await ensureGit();
    const status = await repoStatus();
    if (!status.exists) throw new Error("Set up the local repository first.");
    if (!status.trusted) throw new Error("Unexpected Git remote: " + status.remote);
    if (status.branch !== BRANCH) throw new Error(`Expected branch '${BRANCH}', found '${status.branch}'. No branch switch was performed.`);

    const stashBefore = await readStashRef();
    if (status.dirty) {
      emitLog("sync", "Preserving tracked and untracked local changes before updating.\n");
      await runGit("stash", "push", "--include-untracked", "--message", "EvoSim2.0 Control Center auto-preserve before GitHub sync");
      stashAfter = await readStashRef();
      stashCreated = Boolean(stashAfter && stashAfter !== stashBefore);
      const remaining = await runGit("status", "--porcelain");
      if (remaining) throw new Error("Git could not safely preserve every local change. Update cancelled; no local changes were discarded.");
      if (!stashCreated) throw new Error("Git did not create a safety stash for the reported local changes. Update cancelled.");
    }

    try {
      emitLog("sync", `Fetching approved branch '${BRANCH}'...\n`);
      await runGit("fetch", "origin", BRANCH);
      emitLog("sync", "Applying GitHub updates using fast-forward only...\n");
      await runGit("pull", "--ff-only", "origin", BRANCH);
    } catch (updateError) {
      try { await restoreStash(); }
      catch (restoreError) {
        throw new Error(`${updateError.message} Local changes remain protected in Git stash ${stashAfter || "(reference unavailable)"}, but automatic restoration needs attention: ${restoreError.message}`);
      }
      throw updateError;
    }

    try { await restoreStash(); }
    catch (restoreError) {
      throw new Error(`GitHub update completed, but local changes could not be reapplied cleanly. Git has kept the safety stash (${stashAfter}). Resolve the conflict before trying another update. Details: ${restoreError.message}`);
    }

    const finalStatus = await repoStatus();
    emitLog("sync", `\nUpdate complete. Local branch is now at ${finalStatus.commit}.\n`);
    return { completed: true, commit: finalStatus.commit };
  } catch (error) {
    emitLog("sync", `\nSYNC ERROR: ${error.message}\n`);
    throw error;
  } finally {
    syncInProgress = false;
  }
}

ipcMain.handle("repo:sync", async () => {
  try {
    const result = await gitSync();
    send("task:exit", { id: "sync", code: 0 });
    return result;
  } catch (error) {
    send("task:exit", { id: "sync", code: -1 });
    throw error;
  }
});
ipcMain.handle("task:run", async (_event, command) => {
  if (!["setup", "verify", "sim", "gui"].includes(command)) throw new Error("Unsupported task.");
  if (command === "setup" && !fs.existsSync(path.join(REPO_DIR, ".git"))) {
    const result = await cloneRepository();
    if (result.started) return result;
  }
  const status = await repoStatus();
  if (!status.exists) throw new Error("Set up the local repository first.");
  if (!status.trusted) throw new Error("This folder points to an unexpected Git remote: " + status.remote);
  if (status.branch !== BRANCH) throw new Error(`Expected branch '${BRANCH}', found '${status.branch}'.`);
  const result = powershell(command);
  if (command === "gui") {
    const timer = setInterval(async () => {
      try {
        await execFileAsync("powershell.exe", ["-NoProfile", "-Command", "(Invoke-WebRequest -UseBasicParsing http://127.0.0.1:5173 -TimeoutSec 2).StatusCode"], { windowsHide: true });
        clearInterval(timer);
        shell.openExternal("http://127.0.0.1:5173");
      } catch { if (!processes.has("gui")) clearInterval(timer); }
    }, 1500);
  }
  return result;
});
ipcMain.handle("task:stop", async (_event, id) => {
  const child = processes.get(id);
  if (!child || !child.pid) return false;
  await execFileAsync("taskkill", ["/pid", String(child.pid), "/T", "/F"], { windowsHide: true });
  return true;
});
ipcMain.handle("repo:open", async () => shell.openPath(REPO_DIR));
ipcMain.handle("logs:open", async () => shell.openPath(LOG_DIR));
