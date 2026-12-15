import { intensityPill, intensitySlider, masterBtn, masterVolPill, masterVolSlider, quitBtn, resetEqBtn, toggleDialogue, toggleEq, toggleLeveler, toggleLoudness, togglePreamp } from "./js/dom.js";
import { buildSliders, buildSpeakersUI, initEq } from "./js/eq.js";
import { tr } from "./i18n.js";
import { initMedia, onMediaTabToggle, renderV131UI } from "./js/media.js";
import { buildPeqGrid, initPeq } from "./js/peq.js";
import { initProfiles } from "./js/profiles.js";
import { renderAll, renderMeta } from "./js/render.js";
import { appState, formatDb, invoke } from "./js/state.js";
import { initTest360, renderTestUI } from "./js/test360.js";
import { buildThemePresets, initThemes } from "./js/themes.js";
import { initTutorial } from "./js/tutorial.js";
import { initVisualizer } from "./js/visualizer.js";

// Pestañas
document.querySelectorAll("#tabs-nav .tab-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    const tab = btn.dataset.tab;
    document.querySelectorAll("#tabs-nav .tab-btn").forEach((b) => b.classList.toggle("active", b === btn));
    document.querySelectorAll(".tab-view").forEach((v) => v.classList.toggle("active", v.id === `tab-${tab}`));
    onMediaTabToggle(tab === "media");
  });
});

// Controles generales
masterBtn.addEventListener("click", async () => {
  appState.config = await invoke("set_master", { enabled: !appState.config.active.master_enabled });
  renderMeta();
});

quitBtn.addEventListener("click", async () => {
  await invoke("quit_app");
});

document.querySelectorAll(".profile-card").forEach((btn) => {
  btn.addEventListener("click", async () => {
    appState.activeSavedName = null;
    appState.config = await invoke("set_profile", { profile: btn.dataset.profile });
    renderAll();
  });
});

document.querySelectorAll("#spatial-segmented button, #test-spatial-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    appState.activeSavedName = null;
    appState.config = await invoke("set_spatial", { mode: btn.dataset.spatial });
    renderMeta();
  });
});

document.querySelectorAll("#headphone-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    appState.config = await invoke("set_headphone", { kind: btn.dataset.hp });
    renderMeta();
  });
});

intensitySlider.addEventListener("input", async () => {
  const pct = parseInt(intensitySlider.value, 10);
  intensityPill.textContent = `${tr("Intensidad", (appState.config && appState.config.language) || "en")}: ${pct}%`;
  appState.activeSavedName = null;
  appState.config = await invoke("set_intensity", { value: pct / 100 });
  renderMeta();
});

masterVolSlider.addEventListener("input", async () => {
  const db = parseFloat(masterVolSlider.value);
  masterVolPill.textContent = `${formatDb(db)} dB`;
  appState.config = await invoke("set_master_volume", { value: db });
});

toggleLoudness.addEventListener("change", async () => {
  appState.activeSavedName = null;
  appState.config = await invoke("set_loudness", { enabled: toggleLoudness.checked });
  renderMeta();
});

toggleDialogue.addEventListener("change", async () => {
  appState.activeSavedName = null;
  appState.config = await invoke("set_dialogue", { enabled: toggleDialogue.checked });
  renderMeta();
});

toggleLeveler.addEventListener("change", async () => {
  appState.activeSavedName = null;
  appState.config = await invoke("set_leveler", { enabled: toggleLeveler.checked });
  renderMeta();
});

toggleEq.addEventListener("change", async () => {
  appState.config = await invoke("set_eq_enabled", { enabled: toggleEq.checked });
  renderMeta();
});

togglePreamp.addEventListener("change", async () => {
  appState.config = await invoke("set_auto_preamp", { enabled: togglePreamp.checked });
  renderMeta();
});

resetEqBtn.addEventListener("click", async () => {
  appState.activeSavedName = null;
  appState.config = await invoke("reset_eq");
  renderAll();
});

// Sincronizacion en vivo si cambias algo desde la mini-ventana de Waybar
if (window.__TAURI__ && window.__TAURI__.event) {
  window.__TAURI__.event.listen("config-updated", (ev) => {
    if (ev && ev.payload) {
      appState.config = ev.payload;
      renderAll();
      renderTestUI();
      renderV131UI();
    }
  });
}

buildSliders();
buildPeqGrid();
buildSpeakersUI();
buildThemePresets();

initProfiles();
initPeq();
initEq();
initTest360();
initThemes();
initVisualizer();
initMedia();

invoke("get_config").then((initial) => {
  appState.config = initial;
  renderAll();
  renderTestUI();
  renderV131UI();
});

const aboutKofiBtn = document.getElementById("about-kofi-btn");
if (aboutKofiBtn) {
  aboutKofiBtn.addEventListener("click", () => {
    invoke("open_project_link", { target: "kofi" }).catch(() => {});
  });
}
const aboutRepoBtn = document.getElementById("about-repo-btn");
if (aboutRepoBtn) {
  aboutRepoBtn.addEventListener("click", () => {
    invoke("open_project_link", { target: "repo" }).catch(() => {});
  });
}


// Bloque 1 ligero: Modo Noche y Balance L/R
const toggleNightEl = document.getElementById("toggle-night-mode");
if (toggleNightEl) {
  toggleNightEl.addEventListener("change", async () => {
    appState.config = await invoke("set_night_mode", { enabled: toggleNightEl.checked });
    renderMeta();
  });
}

const balanceSliderEl = document.getElementById("balance-slider");
if (balanceSliderEl) {
  balanceSliderEl.addEventListener("input", async () => {
    const val = parseFloat(balanceSliderEl.value);
    const pill = document.getElementById("balance-pill");
    if (pill) {
      const isEn = appState.config && appState.config.language === "en";
      if (Math.abs(val) < 0.05) pill.textContent = isEn ? "Center (0.0 dB)" : "Centro (0.0 dB)";
      else if (isEn) pill.textContent = val < 0 ? `Left ${Math.abs(val).toFixed(1)} dB` : `Right ${val.toFixed(1)} dB`;
      else pill.textContent = val < 0 ? `Izq ${Math.abs(val).toFixed(1)} dB` : `Der ${val.toFixed(1)} dB`;
    }
    appState.config = await invoke("set_balance_db", { value: val });
  });
  balanceSliderEl.addEventListener("dblclick", async () => {
    balanceSliderEl.value = "0";
    appState.config = await invoke("set_balance_db", { value: 0 });
    renderMeta();
  });
}


// Bloque 2 ligero: Auto-Bypass de llamadas y Quantum PipeWire
const toggleCallBypassEl = document.getElementById("toggle-call-auto-bypass");
if (toggleCallBypassEl) {
  toggleCallBypassEl.addEventListener("change", async () => {
    appState.config = await invoke("set_call_auto_bypass", { enabled: toggleCallBypassEl.checked });
    renderMeta();
  });
}

document.querySelectorAll("#quantum-segmented button").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const frames = parseInt(btn.dataset.quantum, 10);
    if (!Number.isFinite(frames)) return;
    appState.config = await invoke("set_quantum_frames", { frames });
    renderMeta();
  });
});

initTutorial();

// Verificador manual de actualizaciones (0% red en reposo)
const checkUpdatesBtn = document.getElementById("check-updates-btn");
const openReleaseBtn = document.getElementById("open-release-btn");
const updateStatusText = document.getElementById("update-status-text");
let pendingReleaseUrl = "";

if (checkUpdatesBtn && updateStatusText) {
  checkUpdatesBtn.addEventListener("click", async () => {
    const isEn = appState.config && appState.config.language === "en";
    checkUpdatesBtn.disabled = true;
    if (openReleaseBtn) openReleaseBtn.classList.add("hidden");
    updateStatusText.textContent = isEn ? "Checking GitHub Releases..." : "Consultando GitHub Releases...";
    try {
      const res = await invoke("check_for_updates");
      if (res.update_available) {
        pendingReleaseUrl = res.release_url || "";
        updateStatusText.textContent = isEn
          ? `New version available: v${res.latest_version} (installed: v${res.current_version})`
          : `Nueva versión disponible: v${res.latest_version} (instalada: v${res.current_version})`;
        if (openReleaseBtn) openReleaseBtn.classList.remove("hidden");
      } else {
        pendingReleaseUrl = "";
        updateStatusText.textContent = isEn
          ? `Up to date (v${res.current_version})`
          : `Ya tienes la última versión (v${res.current_version})`;
      }
    } catch (err) {
      pendingReleaseUrl = "";
      const rawErr = String(err);
      if (isEn) {
        if (rawErr.includes("No se pudo conectar")) updateStatusText.textContent = "Could not connect to GitHub Releases.";
        else if (rawErr.includes("Release publicado")) updateStatusText.textContent = "No GitHub Release published yet.";
        else if (rawErr.includes("Límite de consultas")) updateStatusText.textContent = "GitHub rate limit reached. Try again later.";
        else updateStatusText.textContent = rawErr;
      } else {
        updateStatusText.textContent = rawErr;
      }
    } finally {
      checkUpdatesBtn.disabled = false;
    }
  });
}

if (openReleaseBtn) {
  openReleaseBtn.addEventListener("click", async () => {
    if (!pendingReleaseUrl) return;
    try {
      await invoke("open_release_url", { url: pendingReleaseUrl });
    } catch (_) {}
  });
}
