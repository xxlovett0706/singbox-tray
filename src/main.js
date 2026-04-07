const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const statusTextEl = document.querySelector("#status-text");
const pidTextEl = document.querySelector("#pid-text");
const pathInputEl = document.querySelector("#path-input");
const configInputEl = document.querySelector("#config-input");
const startButtonEl = document.querySelector("#start-button");
const stopButtonEl = document.querySelector("#stop-button");
const refreshButtonEl = document.querySelector("#refresh-button");
const messageEl = document.querySelector("#message");

function setMessage(text, type = "info") {
  messageEl.textContent = text;
  messageEl.dataset.type = type;
}

function renderStatus(payload) {
  statusTextEl.textContent = payload.status;
  pidTextEl.textContent = payload.pid ?? "-";
  pathInputEl.value = payload.executable;
  configInputEl.value = payload.config_path;
  startButtonEl.disabled = payload.running;
  stopButtonEl.disabled = !payload.running;
}

async function refreshStatus() {
  try {
    const payload = await invoke("get_status");
    renderStatus(payload);
    setMessage("状态已同步", "info");
  } catch (error) {
    setMessage(`读取状态失败: ${error}`, "error");
  }
}

async function startSingbox() {
  try {
    const payload = await invoke("start_singbox");
    renderStatus(payload);
    setMessage("sing-box 已启动", "success");
  } catch (error) {
    setMessage(String(error), "error");
  }
}

async function stopSingbox() {
  try {
    const payload = await invoke("stop_singbox");
    renderStatus(payload);
    setMessage("sing-box 已停止", "success");
  } catch (error) {
    setMessage(String(error), "error");
  }
}

window.addEventListener("DOMContentLoaded", async () => {
  startButtonEl.addEventListener("click", startSingbox);
  stopButtonEl.addEventListener("click", stopSingbox);
  refreshButtonEl.addEventListener("click", refreshStatus);

  await listen("singbox-status", (event) => {
    renderStatus(event.payload);
  });

  await refreshStatus();
});
