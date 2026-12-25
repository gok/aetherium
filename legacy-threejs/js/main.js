import * as THREE from 'three';
import { createTextures } from './textures.js';
import { audio } from './audio.js';
import { buildWorld, updateWorld, getRegionName } from './world.js';
import { JOURNAL_PAGES, renderIslandMapSVG } from './journal.js';
import { PlayerController } from './player.js';
import { buildFoundry } from './puzzles/foundry.js';
import { buildConservatory } from './puzzles/conservatory.js';
import { buildObservatory } from './puzzles/observatory.js';
import { buildSanctum } from './puzzles/sanctum.js';

// --- DOM Elements ---
const container = document.getElementById('canvas-container');
const titleOverlay = document.getElementById('title-overlay');
const hud = document.getElementById('hud');
const locationNameEl = document.getElementById('location-name');
const reticle = document.getElementById('reticle');
const tooltip = document.getElementById('interact-tooltip');
const tooltipTitle = document.getElementById('tooltip-title');
const tooltipHint = document.getElementById('tooltip-hint');
const toastEl = document.getElementById('toast');
const melodyStrip = document.getElementById('melody-strip');
const journalBadge = document.getElementById('journal-badge');
const muteIcon = document.getElementById('mute-icon');

// --- Game State ---
const state = {
  started: false,
  modalOpen: false,
  startTime: 0,
  elapsedSec: 0,
  puzzles: {
    foundry: false,
    conservatory: false,
    observatory: false,
  },
  bridgeLowered: false,
  awakened: false,
  collectedPages: new Set(),
  onCollectPage: null,
};

// --- Three.js Setup ---
const renderer = new THREE.WebGLRenderer({ antialias: true, powerPreference: 'high-performance' });
renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
renderer.setSize(window.innerWidth, window.innerHeight);
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFSoftShadowMap;
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.08;
container.appendChild(renderer.domElement);

const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(62, window.innerWidth / window.innerHeight, 0.15, 340);

const textures = createTextures();
const interactables = [];

// --- UI Helpers ---
let toastTimer = null;
function showToast(msg, duration = 4200) {
  toastEl.textContent = msg;
  toastEl.classList.remove('hidden');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toastEl.classList.add('hidden'), duration);
}

function setHoverTooltip(item) {
  if (!item) {
    tooltip.classList.add('hidden');
    reticle.classList.remove('active');
    return;
  }
  tooltipTitle.textContent = item.label;
  tooltipHint.innerHTML = `<kbd>Click</kbd> or <kbd>E</kbd> — ${item.hint || 'Interact'}`;
  tooltip.classList.remove('hidden');
  reticle.classList.add('active');
}

function updateConduitHUD() {
  document.getElementById('gem-foundry').classList.toggle('lit', state.puzzles.foundry);
  document.getElementById('gem-conservatory').classList.toggle('lit', state.puzzles.conservatory);
  document.getElementById('gem-observatory').classList.toggle('lit', state.puzzles.observatory);
}

function updateJournalBadge() {
  journalBadge.textContent = `${state.collectedPages.size}/4`;
  journalBadge.classList.toggle('hidden', state.collectedPages.size === 0);
}

function showMelodyStrip(visible, activeIdx = -1) {
  melodyStrip.classList.toggle('hidden', !visible);
  for (let i = 0; i < 4; i++) {
    const pip = document.getElementById(`note-pip-${i}`);
    if (pip) pip.classList.toggle('lit', i === activeIdx);
  }
}

function exitLock() {
  if (document.pointerLockElement && document.exitPointerLock) {
    document.exitPointerLock();
  }
}

function openModal(id) {
  closeAllModals();
  const el = document.getElementById(id);
  if (!el) return;
  exitLock();
  state.modalOpen = true;
  el.classList.remove('hidden');
  if (id === 'journal-modal') refreshJournalUI();
  if (id === 'help-modal') refreshHelpObjectives();
}

function closeAllModals() {
  for (const m of document.querySelectorAll('.modal')) {
    m.classList.add('hidden');
  }
  state.modalOpen = false;
}

function formatTime(sec) {
  const m = Math.floor(sec / 60);
  const s = Math.floor(sec % 60);
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

function refreshHelpObjectives() {
  const list = document.getElementById('help-objectives-list');
  if (!list) return;
  list.innerHTML = `
    <ul>
      <li>${state.puzzles.foundry ? '✅' : '○'} Restore the <strong>Boiler Foundry</strong> (West)</li>
      <li>${state.puzzles.conservatory ? '✅' : '○'} Tune the <strong>Resonance Conservatory</strong> (East)</li>
      <li>${state.puzzles.observatory ? '✅' : '○'} Align the <strong>Celestial Observatory</strong> (North-West)</li>
      <li>${state.bridgeLowered ? '✅' : '○'} Pull the <strong>Master Ignition Lever</strong> to lower the Drawbridge</li>
      <li>${state.awakened ? '✅' : '○'} Activate the <strong>Aetherium Linking Engine</strong> inside the Sanctum</li>
    </ul>
  `;
}

let activeJournalTab = 'map';
function refreshJournalUI() {
  const mapEl = document.getElementById('island-map-container');
  if (mapEl) {
    mapEl.innerHTML = renderIslandMapSVG(state, player.pos, player.yaw);
  }
  const summary = document.getElementById('map-progress-summary');
  if (summary) {
    const litCount = [state.puzzles.foundry, state.puzzles.conservatory, state.puzzles.observatory].filter(Boolean).length;
    summary.innerHTML = `
      <strong>Conduits Restored:</strong> ${litCount} / 3<br/>
      <strong>Drawbridge:</strong> ${state.bridgeLowered ? 'Lowered & Passable' : 'Raised'}<br/>
      <strong>Journal Pages:</strong> ${state.collectedPages.size} / 4
    `;
  }

  // Update tab locked states
  for (let i = 0; i < 4; i++) {
    const tab = document.querySelector(`.journal-tab[data-tab="page-${i}"]`);
    if (tab) {
      tab.classList.toggle('locked', !state.collectedPages.has(i));
    }
  }
  showJournalTab(activeJournalTab);
}

function showJournalTab(tabId) {
  activeJournalTab = tabId;
  document.querySelectorAll('.journal-tab').forEach((t) => {
    t.classList.toggle('active', t.dataset.tab === tabId);
  });
  const mapPanel = document.getElementById('journal-tab-map');
  const pagesPanel = document.getElementById('journal-tab-pages');

  if (tabId === 'map') {
    mapPanel.classList.add('active');
    pagesPanel.classList.remove('active');
    return;
  }

  mapPanel.classList.remove('active');
  pagesPanel.classList.add('active');
  const idx = Number(tabId.split('-')[1]);
  const page = JOURNAL_PAGES[idx];

  if (!state.collectedPages.has(idx)) {
    pagesPanel.innerHTML = `
      <div class="page-locked">
        <h3>Page ${page.numeral} — Undiscovered</h3>
        <p style="margin-top:10px">Explore <strong>${page.location}</strong> to recover this missing journal leaf.</p>
      </div>
    `;
    return;
  }

  pagesPanel.innerHTML = `
    <div class="page-sheet">
      <div>
        <h3>Page ${page.numeral}: ${page.title}</h3>
        <div class="page-meta">${page.location}</div>
        <div class="page-prose">
          ${page.prose.map((p) => `<p>${p}</p>`).join('')}
        </div>
      </div>
      <div class="page-diagram">${page.diagram}</div>
    </div>
  `;
}

// --- Collect Journal Page Callback ---
state.onCollectPage = (pageId, marker) => {
  const page = JOURNAL_PAGES[pageId];
  const isNew = !state.collectedPages.has(pageId);
  state.collectedPages.add(pageId);
  if (marker) marker.visible = false;
  updateJournalBadge();
  audio.playPagePickup();
  activeJournalTab = `page-${pageId}`;
  openModal('journal-modal');
  if (isNew) {
    showToast(`Collected Journal Page ${page.numeral}: ${page.title}`);
  }
};

// --- Puzzle Hooks ---
const hooks = {
  showToast,
  showMelodyStrip,
  openSpyglass: () => openModal('spyglass-modal'),
  onPuzzleSolved: (key, msg) => {
    updateConduitHUD();
    showToast(msg, 5500);
    const doneCount = [state.puzzles.foundry, state.puzzles.conservatory, state.puzzles.observatory].filter(Boolean).length;
    if (doneCount === 3) {
      setTimeout(() => {
        showToast('All 3 conduits glow! Return to the Central Plaza and pull the Master Ignition Lever.', 6500);
      }, 2800);
    }
  },
  onBridgeLowered: () => {
    refreshJournalUI();
  },
  onAwaken: () => {
    state.elapsedSec = Math.floor((performance.now() - state.startTime) / 1000);
    showToast('The Aetherium Linking Engine awakens!', 4000);
    setTimeout(() => {
      document.getElementById('stat-time').textContent = formatTime(state.elapsedSec);
      document.getElementById('stat-pages').textContent = `${state.collectedPages.size} / 4`;
      openModal('victory-modal');
    }, 2400);
  },
};

// --- Build World & Puzzles ---
const worldRefs = buildWorld(scene, textures, interactables, state);
const foundry = buildFoundry(scene, textures, interactables, state, hooks);
const conservatory = buildConservatory(scene, textures, interactables, state, hooks);
const observatory = buildObservatory(scene, textures, interactables, state, hooks);
const sanctum = buildSanctum(scene, textures, interactables, state, hooks);

const player = new PlayerController(camera, renderer.domElement, interactables, state, {
  setHoverTooltip,
});

// --- UI Event Wiring ---
document.getElementById('btn-start').addEventListener('click', () => {
  audio.unlock();
  state.started = true;
  state.startTime = performance.now();
  titleOverlay.classList.add('hidden');
  hud.classList.remove('hidden');
  showToast('Welcome to Aetherium. Read the lectern ahead, then ascend to the Central Plaza.', 5200);
});

document.getElementById('btn-journal').addEventListener('click', () => {
  if (!state.started) return;
  if (!document.getElementById('journal-modal').classList.contains('hidden')) closeAllModals();
  else openModal('journal-modal');
});

document.getElementById('btn-help').addEventListener('click', () => {
  if (!state.started) return;
  if (!document.getElementById('help-modal').classList.contains('hidden')) closeAllModals();
  else openModal('help-modal');
});

document.getElementById('btn-mute').addEventListener('click', () => {
  audio.unlock();
  const muted = audio.toggleMute();
  muteIcon.textContent = muted ? '🔇' : '🔊';
});

document.querySelectorAll('[data-close]').forEach((el) => {
  el.addEventListener('click', () => closeAllModals());
});

document.querySelectorAll('.journal-tab').forEach((tab) => {
  tab.addEventListener('click', () => showJournalTab(tab.dataset.tab));
});

document.getElementById('btn-continue').addEventListener('click', () => closeAllModals());
document.getElementById('btn-replay').addEventListener('click', () => window.location.reload());

window.addEventListener('keydown', (e) => {
  if (!state.started) return;
  if (e.code === 'KeyJ') {
    if (!document.getElementById('journal-modal').classList.contains('hidden')) closeAllModals();
    else openModal('journal-modal');
  } else if (e.code === 'KeyH') {
    if (!document.getElementById('help-modal').classList.contains('hidden')) closeAllModals();
    else openModal('help-modal');
  } else if (e.code === 'KeyM') {
    audio.unlock();
    muteIcon.textContent = audio.toggleMute() ? '🔇' : '🔊';
  } else if (e.code === 'Escape') {
    closeAllModals();
  }
});

window.addEventListener('resize', () => {
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(window.innerWidth, window.innerHeight);
});

// Expose clean debug/test handle for automated verification
window.__AETHERIUM__ = {
  state,
  player,
  foundry,
  conservatory,
  observatory,
  sanctum,
  getRegion: () => getRegionName(player.pos.x, player.pos.z),
  teleport: (x, z, yaw, pitch) => player.teleport(x, z, yaw, pitch),
};

// --- Main Animation Loop ---
let lastTime = performance.now();
let currentRegion = '';

function animate(now) {
  requestAnimationFrame(animate);
  const dt = Math.min(0.05, (now - lastTime) / 1000);
  lastTime = now;
  const t = now * 0.001;

  // Scenic gentle camera orbit while on Title Screen
  if (!state.started) {
    const orbitA = t * 0.09 + 0.55;
    camera.position.set(Math.sin(orbitA) * 44, 17 + Math.sin(t * 0.2) * 1.4, Math.cos(orbitA) * 44 - 2);
    camera.lookAt(0, 6.2, -2);
  } else {
    player.update(dt);
    const region = getRegionName(player.pos.x, player.pos.z);
    if (region !== currentRegion) {
      currentRegion = region;
      locationNameEl.textContent = region;
    }
  }

  updateWorld(worldRefs, t, dt, state);
  foundry.update(t, dt);
  conservatory.update(t, dt);
  observatory.update(t, dt);
  sanctum.update(t, dt);

  renderer.render(scene, camera);
}

requestAnimationFrame(animate);
