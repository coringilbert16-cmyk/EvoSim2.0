const { contextBridge, ipcRenderer } = require("electron");
contextBridge.exposeInMainWorld("evosim", {
  info: () => ipcRenderer.invoke("app:info"),
  prerequisites: () => ipcRenderer.invoke("app:prerequisites"),
  status: () => ipcRenderer.invoke("repo:status"),
  clone: () => ipcRenderer.invoke("repo:clone"),
  sync: () => ipcRenderer.invoke("repo:sync"),
  run: command => ipcRenderer.invoke("task:run", command),
  stop: id => ipcRenderer.invoke("task:stop", id),
  openRepo: () => ipcRenderer.invoke("repo:open"),
  openLogs: () => ipcRenderer.invoke("logs:open"),
  onOutput: callback => ipcRenderer.on("task:output", (_event, data) => callback(data)),
  onExit: callback => ipcRenderer.on("task:exit", (_event, data) => callback(data))
});
