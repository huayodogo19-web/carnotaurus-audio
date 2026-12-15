import { appState } from "./state.js";

const STORAGE_KEY = "carnotaurus_tutorial_done_v1";

const STEPS = [
  {
    icon: "🦖",
    es: {
      badge: "Paso 1 de 5 · Bienvenida",
      title: "Carnotaurus Audio: DSP ligero sobre PipeWire",
      summary: "Procesamiento espacial y ecualización en tiempo real con consumo mínimo de CPU y RAM, interfaz sólida y cero procesos pesados en segundo plano.",
      points: [
        ["Interruptor Maestro:", "Enciende o apaga toda la cadena DSP al instante sin cortar tus aplicaciones."],
        ["Indicador OK / CLIP:", "Vigila picos en la barra superior para evitar distorsión."],
        ["Perfiles rápidos:", "Cambia entre Juego, Película, Música, Voz o tus presets guardados en un clic."],
      ],
    },
    en: {
      badge: "Step 1 of 5 · Welcome",
      title: "Carnotaurus Audio: Lightweight PipeWire DSP",
      summary: "Real-time spatial audio and EQ built for minimal CPU/RAM overhead, solid UI, and zero background bloat.",
      points: [
        ["Master Switch:", "Turns the entire DSP chain on or off instantly without interrupting playback."],
        ["OK / CLIP Meter:", "Monitors peaks in the top bar so you can prevent clipping."],
        ["Quick Profiles:", "Switch between Game, Movie, Music, Voice, or your saved presets in one click."],
      ],
    },
  },
  {
    icon: "🎧",
    es: {
      badge: "Paso 2 de 5 · Audífonos, Bocinas y Monitor",
      title: "Elige el modo según tu salida real",
      summary: "Ajusta la escena acústica para audífonos, altavoces de escritorio o bocinas integradas de laptop.",
      points: [
        ["7.1 / 5.1 / 2.1 + Diadema o In-Ear:", "Espacialización binaural ligera para audífonos con control de intensidad."],
        ["Bocinas (XTC / RACE):", "Cancela diafonía entre canales manteniendo los graves en mono para una escena 3D real en altavoces."],
        ["Monitor:", "Protege bocinas pequeñas con filtro pasa-altos en 125 Hz y bajos psicoacústicos sin distorsión."],
      ],
    },
    en: {
      badge: "Step 2 of 5 · Headphones, Speakers & Monitor",
      title: "Match the mode to your actual hardware",
      summary: "Tailor the acoustic stage for headphones, desktop speakers, or built-in laptop drivers.",
      points: [
        ["7.1 / 5.1 / 2.1 + Over-Ear / IEM:", "Lightweight binaural spatialization for headphones with adjustable width."],
        ["Speakers (XTC / RACE):", "Cancels inter-channel crosstalk while keeping bass mono for a wider 3D soundstage."],
        ["Monitor:", "Protects small drivers with a 125 Hz high-pass filter and clean psychoacoustic bass."],
      ],
    },
  },
  {
    icon: "🌙",
    es: {
      badge: "Paso 3 de 5 · Dinámica y Balance",
      title: "Control de volumen, Modo Noche y Balance L/R",
      summary: "Mejoras dinámicas O(1) diseñadas para uso diario en videos, series, juegos y música.",
      points: [
        ["Modo Noche:", "Suaviza explosiones y picos bruscos manteniendo claros los diálogos a volumen bajo."],
        ["Loudness, Diálogos y Nivelador:", "Conservan cuerpo a bajo volumen, realzan voces y evitan saltos entre pistas."],
        ["Balance L / R:", "Corrige audífonos o bocinas desbalanceados; haz doble clic en el deslizador para centrar."],
      ],
    },
    en: {
      badge: "Step 3 of 5 · Dynamics & Balance",
      title: "Volume control, Night Mode & L/R Balance",
      summary: "Zero-bloat O(1) dynamics crafted for everyday video, movies, gaming, and music.",
      points: [
        ["Night Mode:", "Tames sudden peaks and explosions while keeping dialogue clear at low volume."],
        ["Loudness, Dialogue & Leveler:", "Preserve low-volume body, boost speech clarity, and smooth level jumps."],
        ["L / R Balance:", "Compensates imbalanced headphones or speakers; double-click the slider to center."],
      ],
    },
  },
  {
    icon: "🎚️",
    es: {
      badge: "Paso 4 de 5 · Ecualización y Pruebas 360°",
      title: "EQ de 10 bandas, PEQ Pro y Radar 360°",
      summary: "Afina tu sonido al detalle sin sobrecargar el procesador.",
      points: [
        ["EQ 10 Bandas + Auto-Preamp:", "Ajuste rápido con reducción automática de ganancia para impedir saturación."],
        ["Experto Pro (PEQ):", "Ecualizador paramétrico de precisión y calibración de ángulos/sala."],
        ["Pruebas 360°:", "Comprueba cada canal del radar y compara modos espaciales en vivo."],
      ],
    },
    en: {
      badge: "Step 4 of 5 · EQ & 360° Tests",
      title: "10-Band EQ, Parametric Pro & 360° Radar",
      summary: "Dial in your sound precisely without taxing your CPU.",
      points: [
        ["10-Band EQ + Auto-Preamp:", "Quick tonal shaping with automatic headroom protection against clipping."],
        ["Expert Pro (PEQ):", "Precision parametric EQ plus virtual room and speaker angle tuning."],
        ["360° Tests:", "Verify each virtual channel on the radar and compare modes live."],
      ],
    },
  },
  {
    icon: "🌸",
    es: {
      badge: "Paso 5 de 5 · PipeWire Ligero y Temas",
      title: "Auto-Bypass de llamadas, Quantum y Temas Rosas",
      summary: "Todo en Configuración y Temas trabaja por eventos sin gastar CPU en reposo.",
      points: [
        ["Auto-Bypass en llamadas:", "Envía Discord, Zoom, Teams y Meet directo al hardware con latencia cero."],
        ["Latencia Quantum:", "Elige 256 (baja latencia), 512 (equilibrada) o 1024 (ahorro máximo de CPU)."],
        ["Temas Sólidos y Rosas:", "Prueba Sakura Neón, Sakura Nocturno, Rose Gold o Magenta Velvet cuando quieras."],
      ],
    },
    en: {
      badge: "Step 5 of 5 · Lightweight PipeWire & Themes",
      title: "Call Auto-Bypass, Quantum & Pink Themes",
      summary: "System controls run purely on PipeWire events with 0% idle CPU.",
      points: [
        ["Call Auto-Bypass:", "Routes Discord, Zoom, Teams, and Meet straight to hardware with zero DSP latency."],
        ["Quantum Latency:", "Pick 256 (low latency), 512 (balanced), or 1024 (max CPU savings)."],
        ["Solid & Pink Themes:", "Try Sakura Neon, Sakura Night, Rose Gold, or Magenta Velvet anytime."],
      ],
    },
  },
];

let backdropEl = null;
let currentStep = 0;

function getLang() {
  return appState.config && appState.config.language === "en" ? "en" : "es";
}

function closeTutorial(markDone = true) {
  if (markDone) {
    try {
      localStorage.setItem(STORAGE_KEY, "1");
    } catch (_) {}
  }
  if (backdropEl) {
    backdropEl.classList.add("hidden");
  }
}

function renderStep() {
  if (!backdropEl) return;
  const lang = getLang();
  const step = STEPS[currentStep];
  const copy = step[lang] || step.es;

  backdropEl.querySelector(".carno-tut-icon").textContent = step.icon;
  backdropEl.querySelector(".carno-tut-badge").textContent = copy.badge;
  backdropEl.querySelector(".carno-tut-title").textContent = copy.title;
  backdropEl.querySelector(".carno-tut-summary").textContent = copy.summary;

  const ul = backdropEl.querySelector(".carno-tut-points");
  ul.innerHTML = "";
  for (const [lead, body] of copy.points) {
    const li = document.createElement("li");
    const st = document.createElement("strong");
    st.textContent = lead;
    li.appendChild(st);
    li.appendChild(document.createTextNode(" " + body));
    ul.appendChild(li);
  }

  const dotsWrap = backdropEl.querySelector(".carno-tut-dots");
  dotsWrap.innerHTML = "";
  STEPS.forEach((_, idx) => {
    const dot = document.createElement("button");
    dot.type = "button";
    dot.className = "carno-tut-dot" + (idx === currentStep ? " active" : "");
    dot.addEventListener("click", () => {
      currentStep = idx;
      renderStep();
    });
    dotsWrap.appendChild(dot);
  });

  const prevBtn = backdropEl.querySelector("#carno-tut-prev");
  const nextBtn = backdropEl.querySelector("#carno-tut-next");
  const skipBtn = backdropEl.querySelector("#carno-tut-skip");

  prevBtn.textContent = lang === "en" ? "Back" : "Anterior";
  prevBtn.disabled = currentStep === 0;
  prevBtn.style.visibility = currentStep === 0 ? "hidden" : "visible";

  skipBtn.textContent = lang === "en" ? "Skip" : "Omitir";
  const isLast = currentStep === STEPS.length - 1;
  nextBtn.textContent = isLast
    ? (lang === "en" ? "Got it" : "Entendido")
    : (lang === "en" ? "Next" : "Siguiente");
}

function ensureModal() {
  if (backdropEl) return backdropEl;
  const el = document.createElement("div");
  el.className = "carno-tut-backdrop hidden";
  el.setAttribute("role", "dialog");
  el.setAttribute("aria-modal", "true");
  el.innerHTML = `
    <div class="carno-tut-card">
      <div class="carno-tut-head">
        <div class="carno-tut-badge-row">
          <span class="carno-tut-icon">🦖</span>
          <span class="carno-tut-badge"></span>
        </div>
        <button type="button" class="carno-tut-close" aria-label="Cerrar">✕</button>
      </div>
      <h3 class="carno-tut-title"></h3>
      <p class="carno-tut-summary"></p>
      <ul class="carno-tut-points"></ul>
      <div class="carno-tut-footer">
        <div class="carno-tut-dots"></div>
        <div class="carno-tut-actions">
          <button type="button" id="carno-tut-skip" class="ghost-btn">Omitir</button>
          <button type="button" id="carno-tut-prev" class="ghost-btn">Anterior</button>
          <button type="button" id="carno-tut-next" class="accent-btn">Siguiente</button>
        </div>
      </div>
    </div>
  `;

  el.addEventListener("click", (ev) => {
    if (ev.target === el) closeTutorial(true);
  });
  el.querySelector(".carno-tut-close").addEventListener("click", () => closeTutorial(true));
  el.querySelector("#carno-tut-skip").addEventListener("click", () => closeTutorial(true));
  el.querySelector("#carno-tut-prev").addEventListener("click", () => {
    if (currentStep > 0) {
      currentStep -= 1;
      renderStep();
    }
  });
  el.querySelector("#carno-tut-next").addEventListener("click", () => {
    if (currentStep < STEPS.length - 1) {
      currentStep += 1;
      renderStep();
    } else {
      closeTutorial(true);
    }
  });

  document.body.appendChild(el);
  backdropEl = el;
  return el;
}

export function openTutorial(stepIndex = 0) {
  ensureModal();
  currentStep = Math.max(0, Math.min(stepIndex, STEPS.length - 1));
  renderStep();
  backdropEl.classList.remove("hidden");
}

export function initTutorial() {
  const topBtn = document.getElementById("tutorial-btn");
  if (topBtn) {
    topBtn.addEventListener("click", () => openTutorial(0));
  }
  const settingsBtn = document.getElementById("open-tutorial-settings-btn");
  if (settingsBtn) {
    settingsBtn.addEventListener("click", () => openTutorial(0));
  }

  document.addEventListener("keydown", (ev) => {
    if (!backdropEl || backdropEl.classList.contains("hidden")) return;
    if (ev.key === "Escape") {
      closeTutorial(true);
    } else if (ev.key === "ArrowRight") {
      if (currentStep < STEPS.length - 1) {
        currentStep += 1;
        renderStep();
      } else {
        closeTutorial(true);
      }
    } else if (ev.key === "ArrowLeft" && currentStep > 0) {
      currentStep -= 1;
      renderStep();
    }
  });

  let done = false;
  try {
    done = localStorage.getItem(STORAGE_KEY) === "1";
  } catch (_) {}

  if (!done) {
    setTimeout(() => openTutorial(0), 350);
  }
}
