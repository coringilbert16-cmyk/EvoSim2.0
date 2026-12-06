const $ = id => document.getElementById(id);
const activeTasks = new Set();
let setupPending = false;
const buttons = ["dependencies","sync","verify","sim","gui","openRepo"];
function log(text) { const out=$("output"); out.textContent += text; out.scrollTop=out.scrollHeight; }
function setTask(id) { if(id) activeTasks.add(id); $("taskState").textContent=activeTasks.size ? `Running: ${[...activeTasks].join(", ")}` : "Idle"; $("stop").disabled=activeTasks.size===0; }
function setReady(ready) { buttons.forEach(id=>$(id).disabled=!ready); }
async function refresh() {
  try {
    const s=await window.evosim.status();
    $("repoPath").textContent=s.path;
    $("repoDot").classList.toggle("online",s.exists);
    $("repoState").textContent=s.exists ? (s.dirty ? "Repository ready · local changes" : "Repository ready") : "Repository not set up";
    $("branch").textContent=`Branch: ${s.branch || "—"}`;
    $("commit").textContent=`Commit: ${s.commit || "—"}`;
    $("dirty").textContent=`Working tree: ${s.exists ? (s.dirty ? "modified" : "clean") : "—"}`;
    setReady(s.exists);\n    const busy=activeTasks.size>0;\n    buttons.forEach(id=>$(id).disabled=!s.exists || busy);
    $("setup").textContent=s.exists ? "Project already set up" : "Set up local project";
    $("setup").disabled=s.exists || busy;
    $("sync").disabled=!s.exists || s.dirty || s.branch!=="implementation/step-0-foundation" || busy;
  } catch(e) { log(`Status error: ${e.message}\n`); }
}
async function run(command) {
  try {
    log(`\n\n========== ${command.toUpperCase()} ==========\n`);
    setTask(command);
    const result=await window.evosim.run(command);
    if(result.started) log(`Started repository clone into ${result.path}\n`);
    else log(`Started process (PID ${result.pid || "pending"})\n`);
    if(command==="setup" && result.started) setupPending=true;
  } catch(e) { log(`ERROR: ${e.message}\n`); setTask(null); }
}
$("setup").addEventListener("click",async()=>{
  try {
    $("setup").disabled=true;
    const result=await window.evosim.clone();
    if(result.alreadyPresent) log("Repository already exists.\n");
    else { setTask("setup"); setupPending=true; log("Cloning repository...\n"); }
    await refresh();
  } catch(e) { log(`ERROR: ${e.message}\n`); $("setup").disabled=false; }
});
$("sync").addEventListener("click",async()=>{
  try { const r=await window.evosim.sync(); setTask("sync"); log(`Started safe sync (PID ${r.pid}).\n`); }
  catch(e) { log(`SYNC REFUSED: ${e.message}\n`); }
});
$("dependencies").addEventListener("click",()=>run("setup"));
$("verify").addEventListener("click",()=>run("verify"));
$("sim").addEventListener("click",()=>run("sim"));
$("gui").addEventListener("click",()=>run("gui"));
$("refresh").addEventListener("click",refresh);
$("openRepo").addEventListener("click",()=>window.evosim.openRepo());
$("clear").addEventListener("click",()=>$("output").textContent="");
$("stop").addEventListener("click",async()=>{ if(activeTask) { await window.evosim.stop(activeTask); log("\nStop requested.\n"); } });
window.evosim.onOutput(({id,text})=>log(text));
window.evosim.onExit(async({id,code})=>{
  log(`\n[${id}] completed with exit code ${code}\n`);
  activeTasks.delete(id);\n  setTask();
  if(id==="setup" && setupPending && code===0) { setupPending=false; log("Repository clone complete. Use Install / update dependencies to install the toolchain packages.\n"); }
  await refresh();
});
(async()=>{ const info=await window.evosim.info(); $("version").textContent=`VERSION ${info.version}`; $("repoPath").textContent=info.repoPath; await refresh(); })();
