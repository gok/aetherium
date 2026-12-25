import * as THREE from 'three';

// Deterministic pseudo-random helper for repeatable procedural textures
function mulberry32(seed) {
  let a = seed >>> 0;
  return function () {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function makeCanvas(w = 512, h = 512) {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  return c;
}

function toTexture(canvas, { repeatX = 1, repeatY = 1, srgb = true } = {}) {
  const tex = new THREE.CanvasTexture(canvas);
  tex.wrapS = THREE.RepeatWrapping;
  tex.wrapT = THREE.RepeatWrapping;
  tex.repeat.set(repeatX, repeatY);
  if (srgb) tex.colorSpace = THREE.SRGBColorSpace;
  tex.anisotropy = 4;
  return tex;
}

export function createTextures() {
  // 1. Hammered riveted brass
  const brassC = makeCanvas(512, 512);
  const bCtx = brassC.getContext('2d');
  const rngB = mulberry32(101);
  const bGrad = bCtx.createLinearGradient(0, 0, 512, 512);
  bGrad.addColorStop(0, '#c89b44');
  bGrad.addColorStop(0.5, '#b07f2e');
  bGrad.addColorStop(1, '#d3a854');
  bCtx.fillStyle = bGrad;
  bCtx.fillRect(0, 0, 512, 512);

  // Subtle hammered dimples
  for (let i = 0; i < 900; i++) {
    const x = rngB() * 512;
    const y = rngB() * 512;
    const r = 4 + rngB() * 14;
    const g = bCtx.createRadialGradient(x, y, 0, x, y, r);
    const bright = rngB() > 0.5;
    g.addColorStop(0, bright ? 'rgba(255,235,175,0.09)' : 'rgba(60,35,8,0.09)');
    g.addColorStop(1, 'rgba(0,0,0,0)');
    bCtx.fillStyle = g;
    bCtx.beginPath();
    bCtx.arc(x, y, r, 0, Math.PI * 2);
    bCtx.fill();
  }
  // Panel seam + rivets
  bCtx.strokeStyle = 'rgba(55,32,8,0.55)';
  bCtx.lineWidth = 4;
  bCtx.strokeRect(4, 4, 504, 504);
  bCtx.beginPath();
  bCtx.moveTo(256, 0); bCtx.lineTo(256, 512);
  bCtx.moveTo(0, 256); bCtx.lineTo(512, 256);
  bCtx.stroke();
  for (let p = 20; p < 512; p += 48) {
    for (const [rx, ry] of [[p, 18], [p, 494], [18, p], [494, p], [p, 240], [p, 272]]) {
      bCtx.fillStyle = '#5a3a12';
      bCtx.beginPath(); bCtx.arc(rx + 1.5, ry + 1.5, 5, 0, Math.PI * 2); bCtx.fill();
      bCtx.fillStyle = '#f2d389';
      bCtx.beginPath(); bCtx.arc(rx, ry, 4.5, 0, Math.PI * 2); bCtx.fill();
    }
  }

  // 2. Verdigris oxidized copper
  const copC = makeCanvas(512, 512);
  const cCtx = copC.getContext('2d');
  const rngC = mulberry32(202);
  cCtx.fillStyle = '#3f766a';
  cCtx.fillRect(0, 0, 512, 512);
  for (let i = 0; i < 650; i++) {
    const x = rngC() * 512;
    const y = rngC() * 512;
    const r = 10 + rngC() * 34;
    const pick = rngC();
    cCtx.fillStyle =
      pick < 0.35
        ? 'rgba(130, 82, 52, 0.22)'
        : pick < 0.72
          ? 'rgba(72, 148, 128, 0.18)'
          : 'rgba(32, 68, 60, 0.22)';
    cCtx.beginPath();
    cCtx.arc(x, y, r, 0, Math.PI * 2);
    cCtx.fill();
  }
  cCtx.strokeStyle = 'rgba(28, 48, 44, 0.5)';
  cCtx.lineWidth = 3;
  for (let x = 0; x <= 512; x += 64) {
    cCtx.beginPath(); cCtx.moveTo(x, 0); cCtx.lineTo(x, 512); cCtx.stroke();
  }

  // 3. Mossy Victorian cobblestone
  const cobC = makeCanvas(512, 512);
  const coCtx = cobC.getContext('2d');
  const rngCo = mulberry32(303);
  coCtx.fillStyle = '#303429'; // dark mossy mortar
  coCtx.fillRect(0, 0, 512, 512);
  const rows = 10;
  const cols = 8;
  const rw = 512 / cols;
  const rh = 512 / rows;
  for (let r = 0; r < rows; r++) {
    const offset = (r % 2) * (rw * 0.5);
    for (let c = -1; c <= cols; c++) {
      const x = c * rw + offset + 3;
      const y = r * rh + 3;
      const shade = 92 + Math.floor(rngCo() * 44);
      const warm = Math.floor(rngCo() * 14);
      coCtx.fillStyle = `rgb(${shade + warm}, ${shade + Math.floor(warm * 0.6)}, ${shade - 8})`;
      coCtx.beginPath();
      coCtx.roundRect(x, y, rw - 6, rh - 6, 8);
      coCtx.fill();
      coCtx.strokeStyle = 'rgba(255,245,220,0.08)';
      coCtx.lineWidth = 2;
      coCtx.stroke();
    }
  }
  // Subtle moss patches
  for (let i = 0; i < 160; i++) {
    coCtx.fillStyle = 'rgba(65, 96, 52, 0.22)';
    coCtx.beginPath();
    coCtx.arc(rngCo() * 512, rngCo() * 512, 3 + rngCo() * 10, 0, Math.PI * 2);
    coCtx.fill();
  }

  // 4. Weathered ashlar stone
  const stoneC = makeCanvas(512, 512);
  const sCtx = stoneC.getContext('2d');
  const rngS = mulberry32(404);
  sCtx.fillStyle = '#47433b';
  sCtx.fillRect(0, 0, 512, 512);
  for (let r = 0; r < 8; r++) {
    const h = 64;
    const off = (r % 2) * 64;
    for (let c = -1; c < 5; c++) {
      const x = c * 128 + off + 3;
      const y = r * h + 3;
      const v = 112 + Math.floor(rngS() * 34);
      sCtx.fillStyle = `rgb(${v + 8}, ${v + 2}, ${v - 8})`;
      sCtx.fillRect(x, y, 122, h - 6);
    }
  }
  for (let i = 0; i < 600; i++) {
    sCtx.fillStyle = rngS() > 0.5 ? 'rgba(0,0,0,0.08)' : 'rgba(255,245,220,0.06)';
    sCtx.fillRect(rngS() * 512, rngS() * 512, 4 + rngS() * 10, 3 + rngS() * 8);
  }

  // 5. Brick foundry wall
  const brC = makeCanvas(512, 512);
  const brCtx = brC.getContext('2d');
  const rngBr = mulberry32(505);
  brCtx.fillStyle = '#38302b';
  brCtx.fillRect(0, 0, 512, 512);
  for (let r = 0; r < 16; r++) {
    const bh = 32;
    const off = (r % 2) * 32;
    for (let c = -1; c < 9; c++) {
      const x = c * 64 + off + 2;
      const y = r * bh + 2;
      const rr = 110 + Math.floor(rngBr() * 48);
      const gg = 48 + Math.floor(rngBr() * 24);
      const bb = 32 + Math.floor(rngBr() * 18);
      brCtx.fillStyle = `rgb(${rr},${gg},${bb})`;
      brCtx.fillRect(x, y, 60, bh - 4);
    }
  }
  // Soot weathering
  const soot = brCtx.createLinearGradient(0, 0, 0, 512);
  soot.addColorStop(0, 'rgba(15,10,8,0.45)');
  soot.addColorStop(0.35, 'rgba(15,10,8,0.05)');
  soot.addColorStop(1, 'rgba(15,10,8,0.35)');
  brCtx.fillStyle = soot;
  brCtx.fillRect(0, 0, 512, 512);

  // 6. Dark walnut timber planks
  const woodC = makeCanvas(512, 512);
  const wCtx = woodC.getContext('2d');
  const rngW = mulberry32(606);
  wCtx.fillStyle = '#4e331e';
  wCtx.fillRect(0, 0, 512, 512);
  for (let p = 0; p < 8; p++) {
    const y = p * 64;
    const tone = Math.floor((rngW() - 0.5) * 18);
    wCtx.fillStyle = `rgb(${84 + tone}, ${54 + Math.floor(tone * 0.7)}, ${31 + Math.floor(tone * 0.5)})`;
    wCtx.fillRect(0, y + 2, 512, 60);
    // Grain streaks
    for (let g = 0; g < 22; g++) {
      wCtx.strokeStyle = rngW() > 0.5 ? 'rgba(30,16,6,0.2)' : 'rgba(150,104,60,0.14)';
      wCtx.lineWidth = 1 + rngW() * 2;
      const gy = y + 4 + rngW() * 54;
      wCtx.beginPath();
      wCtx.moveTo(0, gy);
      wCtx.bezierCurveTo(170, gy + (rngW() - 0.5) * 8, 340, gy + (rngW() - 0.5) * 8, 512, gy);
      wCtx.stroke();
    }
    wCtx.fillStyle = '#24140a';
    wCtx.fillRect(0, y, 512, 3);
  }

  // 7. Riveted cast iron
  const ironC = makeCanvas(512, 512);
  const iCtx = ironC.getContext('2d');
  const rngI = mulberry32(707);
  iCtx.fillStyle = '#31353a';
  iCtx.fillRect(0, 0, 512, 512);
  for (let i = 0; i < 900; i++) {
    iCtx.fillStyle = rngI() > 0.5 ? 'rgba(255,255,255,0.04)' : 'rgba(0,0,0,0.09)';
    iCtx.fillRect(rngI() * 512, rngI() * 512, 3 + rngI() * 8, 3 + rngI() * 8);
  }
  iCtx.strokeStyle = '#1b1e22';
  iCtx.lineWidth = 6;
  iCtx.strokeRect(4, 4, 504, 504);

  // 8. Grassy cliffside ground
  const turfC = makeCanvas(512, 512);
  const tCtx = turfC.getContext('2d');
  const rngT = mulberry32(808);
  tCtx.fillStyle = '#4c5b3a';
  tCtx.fillRect(0, 0, 512, 512);
  for (let i = 0; i < 1600; i++) {
    const p = rngT();
    tCtx.fillStyle =
      p < 0.4
        ? 'rgba(92, 108, 60, 0.35)'
        : p < 0.78
          ? 'rgba(64, 72, 48, 0.35)'
          : 'rgba(116, 102, 74, 0.25)';
    tCtx.beginPath();
    tCtx.arc(rngT() * 512, rngT() * 512, 3 + rngT() * 14, 0, Math.PI * 2);
    tCtx.fill();
  }

  // 9. Soft radial puff sprite for steam & aether motes
  const puffC = makeCanvas(128, 128);
  const pCtx = puffC.getContext('2d');
  const pg = pCtx.createRadialGradient(64, 64, 4, 64, 64, 60);
  pg.addColorStop(0, 'rgba(255,255,255,0.85)');
  pg.addColorStop(0.45, 'rgba(235,230,220,0.4)');
  pg.addColorStop(1, 'rgba(220,220,220,0)');
  pCtx.fillStyle = pg;
  pCtx.fillRect(0, 0, 128, 128);

  return {
    brass: toTexture(brassC, { repeatX: 1, repeatY: 1 }),
    copper: toTexture(copC, { repeatX: 2, repeatY: 2 }),
    cobble: toTexture(cobC, { repeatX: 6, repeatY: 6 }),
    stone: toTexture(stoneC, { repeatX: 3, repeatY: 2 }),
    brick: toTexture(brC, { repeatX: 3, repeatY: 2 }),
    wood: toTexture(woodC, { repeatX: 2, repeatY: 2 }),
    iron: toTexture(ironC, { repeatX: 2, repeatY: 2 }),
    turf: toTexture(turfC, { repeatX: 14, repeatY: 14 }),
    steamPuff: new THREE.CanvasTexture(puffC),
  };
}

// Helper for crisp brass/parchment signage plaques
export function createPlaqueTexture(title, subtitle = '', { bg = '#1e130a', border = '#d8aa54', text = '#f6dfb0', sub = '#cbb07c', width = 512, height = 192 } = {}) {
  const c = makeCanvas(width, height);
  const ctx = c.getContext('2d');
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, width, height);
  ctx.strokeStyle = border;
  ctx.lineWidth = 10;
  ctx.strokeRect(8, 8, width - 16, height - 16);
  ctx.strokeStyle = 'rgba(240,207,133,0.4)';
  ctx.lineWidth = 2;
  ctx.strokeRect(20, 20, width - 40, height - 40);

  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  const maxTextW = width - 64;
  ctx.fillStyle = text;
  let titleSize = subtitle ? Math.round(height * 0.24) : Math.round(height * 0.3);
  ctx.font = `bold ${titleSize}px Georgia, serif`;
  while (titleSize > 16 && ctx.measureText(title).width > maxTextW) {
    titleSize -= 2;
    ctx.font = `bold ${titleSize}px Georgia, serif`;
  }
  ctx.fillText(title, width / 2, subtitle ? height * 0.38 : height * 0.52, maxTextW);

  if (subtitle) {
    ctx.fillStyle = sub;
    let subSize = Math.round(height * 0.16);
    ctx.font = `bold ${subSize}px ui-monospace, monospace`;
    while (subSize > 12 && ctx.measureText(subtitle).width > maxTextW) {
      subSize -= 2;
      ctx.font = `bold ${subSize}px ui-monospace, monospace`;
    }
    ctx.fillText(subtitle, width / 2, height * 0.72, maxTextW);
  }

  const tex = new THREE.CanvasTexture(c);
  tex.colorSpace = THREE.SRGBColorSpace;
  return tex;
}

// Helper for analog boiler pressure gauge faces
export function drawGaugeFace(canvas, label, value, target = 6, solved = false) {
  const ctx = canvas.getContext('2d');
  const w = canvas.width;
  const h = canvas.height;
  const cx = w / 2;
  const cy = h / 2;
  const r = w * 0.44;

  ctx.clearRect(0, 0, w, h);
  // Parchment dial
  const grad = ctx.createRadialGradient(cx, cy, 10, cx, cy, r);
  grad.addColorStop(0, solved ? '#e8ffe9' : '#f4e6c3');
  grad.addColorStop(1, solved ? '#9ed9ad' : '#ccb482');
  ctx.fillStyle = grad;
  ctx.beginPath();
  ctx.arc(cx, cy, r, 0, Math.PI * 2);
  ctx.fill();

  ctx.strokeStyle = '#3a2410';
  ctx.lineWidth = 8;
  ctx.stroke();

  // Arc range from 135 deg to 405 deg (0..9)
  const startA = Math.PI * 0.75;
  const endA = Math.PI * 2.25;
  const span = endA - startA;

  // Green target band centered on `target`
  const tStart = startA + ((target - 0.35) / 9) * span;
  const tEnd = startA + ((target + 0.35) / 9) * span;
  ctx.strokeStyle = '#1f9d55';
  ctx.lineWidth = 22;
  ctx.beginPath();
  ctx.arc(cx, cy, r * 0.78, tStart, tEnd);
  ctx.stroke();

  // Danger red band above 7
  const rStart = startA + (7.3 / 9) * span;
  ctx.strokeStyle = 'rgba(180, 48, 36, 0.75)';
  ctx.lineWidth = 10;
  ctx.beginPath();
  ctx.arc(cx, cy, r * 0.78, rStart, endA);
  ctx.stroke();

  // Tick marks & numbers 0..9
  ctx.fillStyle = '#241509';
  ctx.strokeStyle = '#241509';
  ctx.font = 'bold 28px Georgia, serif';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  for (let i = 0; i <= 9; i++) {
    const a = startA + (i / 9) * span;
    const x1 = cx + Math.cos(a) * r * 0.86;
    const y1 = cy + Math.sin(a) * r * 0.86;
    const x2 = cx + Math.cos(a) * r * 0.7;
    const y2 = cy + Math.sin(a) * r * 0.7;
    ctx.lineWidth = i === target ? 7 : 4;
    ctx.beginPath();
    ctx.moveTo(x1, y1);
    ctx.lineTo(x2, y2);
    ctx.stroke();

    const tx = cx + Math.cos(a) * r * 0.56;
    const ty = cy + Math.sin(a) * r * 0.56;
    ctx.fillStyle = i === target ? '#146b38' : '#241509';
    ctx.fillText(String(i), tx, ty);
  }

  // Label and numeric value readout
  ctx.fillStyle = '#2b1a0c';
  ctx.font = 'bold 34px Georgia, serif';
  ctx.fillText(label, cx, cy + r * 0.34);

  ctx.fillStyle = value === target ? '#0d7a3c' : value > target ? '#a82a1e' : '#4a3216';
  ctx.font = 'bold 40px ui-monospace, monospace';
  ctx.fillText(`${value} bar`, cx, cy + r * 0.56);
}
