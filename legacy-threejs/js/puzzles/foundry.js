import * as THREE from 'three';
import { createPlaqueTexture, drawGaugeFace } from '../textures.js';
import { createGear, registerObstacle, addJournalLectern } from '../world.js';
import { audio } from '../audio.js';

const VALVE_SPECS = [
  { name: 'I — Main Intake', short: 'I: MAIN', effects: [3, 2, 0], note: '+3α  +2β  +0γ' },
  { name: 'II — Cross-Feed', short: 'II: CROSS', effects: [2, 3, 2], note: '+2α  +3β  +2γ' },
  { name: 'III — Condenser', short: 'III: COND.', effects: [1, 3, 3], note: '+1α  +3β  +3γ' },
  { name: 'IV — Bypass', short: 'IV: BYPASS', effects: [2, 1, 3], note: '+2α  +1β  +3γ' },
];

export function buildFoundry(scene, textures, interactables, state, hooks) {
  const cx = -32;
  const cy = 4.05;
  const cz = 4;

  const group = new THREE.Group();
  group.position.set(cx, cy, cz);
  scene.add(group);

  const brickMat = new THREE.MeshStandardMaterial({ map: textures.brick, roughness: 0.85 });
  const brassMat = new THREE.MeshStandardMaterial({ map: textures.brass, metalness: 0.8, roughness: 0.28 });
  const copperMat = new THREE.MeshStandardMaterial({ map: textures.copper, metalness: 0.55, roughness: 0.42 });
  const ironMat = new THREE.MeshStandardMaterial({ map: textures.iron, metalness: 0.72, roughness: 0.44 });
  const glowAmber = new THREE.MeshStandardMaterial({
    color: 0xffc060,
    emissive: 0xff8018,
    emissiveIntensity: 1.5,
    roughness: 0.3,
  });

  // Rotunda curved brick walls with wide OPEN East archway (angles around 0 rad face +X)
  const wallR = 9.0;
  const segCount = 14;
  for (let i = 0; i < segCount; i++) {
    const a = (i / segCount) * Math.PI * 2;
    // Leave generous East opening facing the causeway (angle ~0, ±0.52 rad)
    if (Math.cos(a) > 0.72) continue;
    const wx = Math.cos(a) * wallR;
    const wz = Math.sin(a) * wallR;
    const seg = new THREE.Mesh(new THREE.BoxGeometry(0.95, 6.4, 4.1), brickMat);
    seg.position.set(wx, 3.2, wz);
    seg.rotation.y = -a;
    seg.castShadow = true;
    seg.receiveShadow = true;
    group.add(seg);
    registerObstacle(cx + wx, cz + wz, 1.35);
  }

  // Entrance archway pillars + brass sign facing East (+X)
  for (const sz of [-2.9, 2.9]) {
    const p = new THREE.Mesh(new THREE.CylinderGeometry(0.45, 0.55, 6.8, 10), ironMat);
    p.position.set(8.6, 3.4, sz);
    p.castShadow = true;
    group.add(p);
    registerObstacle(cx + 8.6, cz + sz, 0.75);
  }
  const fSign = new THREE.Mesh(
    new THREE.BoxGeometry(0.24, 1.25, 4.8),
    new THREE.MeshStandardMaterial({ map: createPlaqueTexture('BOILER FOUNDRY', '6-BAR EQUILIBRIUM') })
  );
  fSign.position.set(8.8, 6.2, 0);
  group.add(fSign);

  // Two towering copper smokestacks behind the rotunda
  for (const [sx, sz, sh] of [[-3.0, -2.5, 11.5], [-5.0, 2.5, 12.2]]) {
    const stack = new THREE.Mesh(new THREE.CylinderGeometry(0.65, 0.9, sh, 16), copperMat);
    stack.position.set(sx, sh / 2, sz);
    stack.castShadow = true;
    group.add(stack);
    const band = new THREE.Mesh(new THREE.CylinderGeometry(0.8, 0.8, 0.45, 16), brassMat);
    band.position.set(sx, sh - 0.5, sz);
    group.add(band);
  }

  // Giant horizontal copper boiler drum on back (West) side
  const boiler = new THREE.Mesh(new THREE.CylinderGeometry(2.1, 2.1, 7.6, 20), copperMat);
  boiler.rotation.x = Math.PI / 2;
  boiler.position.set(-4.6, 2.8, 0);
  boiler.castShadow = true;
  group.add(boiler);
  registerObstacle(cx - 4.6, cz, 2.9);

  // Glowing furnace hearth grate facing player
  const grate = new THREE.Mesh(new THREE.BoxGeometry(0.5, 1.8, 2.8), glowAmber);
  grate.position.set(-2.6, 1.4, 0);
  group.add(grate);
  const furnaceLight = new THREE.PointLight(0xff8c2b, 10, 14, 1.6);
  furnaceLight.position.set(-1.5, 2.4, 0);
  group.add(furnaceLight);

  // Massive decorative flywheel on south wall
  const flywheel = createGear(2.8, 0.36, 18, ironMat);
  flywheel.position.set(-1.5, 3.6, -7.2);
  group.add(flywheel);

  // Overhead brass conduit header bar above gauges
  const header = new THREE.Mesh(new THREE.BoxGeometry(1.1, 0.65, 8.8), ironMat);
  header.position.set(-0.8, 4.9, 0);
  header.castShadow = true;
  group.add(header);

  // --- Puzzle State ---
  const valvesOpen = [false, false, false, false];
  const gaugeTargets = [6, 6, 6];
  const gaugeLabels = ['ALPHA α', 'BETA β', 'GAMMA γ'];
  const gaugeData = [];
  const valveRefs = [];

  // 3 Large Analog Pressure Gauges facing East (+X) so player reads them clearly!
  for (let i = 0; i < 3; i++) {
    const gz = (i - 1) * 2.5;
    const gGroup = new THREE.Group();
    gGroup.position.set(-0.6, 3.7, gz);

    const rim = new THREE.Mesh(new THREE.CylinderGeometry(1.02, 1.02, 0.28, 24), brassMat);
    rim.rotation.z = Math.PI / 2;
    gGroup.add(rim);

    const canvas = document.createElement('canvas');
    canvas.width = 512;
    canvas.height = 512;
    drawGaugeFace(canvas, gaugeLabels[i], 0, gaugeTargets[i], false);
    const tex = new THREE.CanvasTexture(canvas);
    tex.colorSpace = THREE.SRGBColorSpace;

    const face = new THREE.Mesh(
      new THREE.CircleGeometry(0.92, 32),
      new THREE.MeshBasicMaterial({ map: tex })
    );
    face.rotation.y = Math.PI / 2;
    face.position.x = 0.16;
    gGroup.add(face);

    // Physical 3D brass needle
    const needlePivot = new THREE.Group();
    needlePivot.position.set(0.19, 0, 0);
    const needle = new THREE.Mesh(
      new THREE.BoxGeometry(0.04, 0.68, 0.07),
      new THREE.MeshStandardMaterial({ color: 0x221008, metalness: 0.7, roughness: 0.3 })
    );
    needle.position.y = 0.28;
    needlePivot.add(needle);
    gGroup.add(needlePivot);

    const hub = new THREE.Mesh(new THREE.SphereGeometry(0.09, 12, 12), brassMat);
    hub.position.set(0.2, 0, 0);
    gGroup.add(hub);

    group.add(gGroup);
    gaugeData.push({ canvas, tex, needlePivot, currentVal: 0, targetAngle: Math.PI * 0.75 });
  }

  // Manifold console bench holding 4 interactive Brass Handwheel Valves
  const rack = new THREE.Mesh(new THREE.BoxGeometry(1.4, 1.25, 8.8), ironMat);
  rack.position.set(0.35, 0.62, 0);
  rack.castShadow = true;
  rack.receiveShadow = true;
  group.add(rack);
  registerObstacle(cx + 0.35, cz - 2.6, 1.0);
  registerObstacle(cx + 0.35, cz, 1.0);
  registerObstacle(cx + 0.35, cz + 2.6, 1.0);

  const computePressures = () => {
    const p = [0, 0, 0];
    for (let i = 0; i < 4; i++) {
      if (valvesOpen[i]) {
        p[0] += VALVE_SPECS[i].effects[0];
        p[1] += VALVE_SPECS[i].effects[1];
        p[2] += VALVE_SPECS[i].effects[2];
      }
    }
    return p;
  };

  const updateGauges = (showFeedback = false) => {
    const p = computePressures();
    const solvedNow = p[0] === 6 && p[1] === 6 && p[2] === 6;

    for (let i = 0; i < 3; i++) {
      const g = gaugeData[i];
      drawGaugeFace(g.canvas, gaugeLabels[i], p[i], 6, solvedNow);
      g.tex.needsUpdate = true;
      // Needle angle in YZ plane looking from +X toward -X: 0 at bottom-left, 9 at bottom-right
      const frac = Math.min(9, p[i]) / 9;
      g.targetAngle = Math.PI * 0.75 - frac * Math.PI * 1.5;
    }

    // Update valve lamp indicators
    for (let i = 0; i < 4; i++) {
      const vr = valveRefs[i];
      vr.statusMat.color.setHex(valvesOpen[i] ? 0x3be0a4 : 0x6e3a28);
      vr.statusMat.emissive.setHex(valvesOpen[i] ? 0x3be0a4 : 0x441a0d);
      vr.statusMat.emissiveIntensity = valvesOpen[i] ? 1.8 : 0.25;
      vr.targetRot = valvesOpen[i] ? Math.PI * 1.5 : 0;
      vr.hit.userData.interactable.label = `${VALVE_SPECS[i].name} (${valvesOpen[i] ? 'OPEN' : 'CLOSED'})`;
      vr.hit.userData.interactable.hint = `${VALVE_SPECS[i].note} · Press to ${valvesOpen[i] ? 'close' : 'open'}`;
    }

    if (solvedNow && !state.puzzles.foundry) {
      state.puzzles.foundry = true;
      audio.playConduitSurge();
      hooks.onPuzzleSolved('foundry', 'Amber Steam Conduit Restored! Equilibrium achieved at 6-6-6 bar.');
    } else if (showFeedback && !state.puzzles.foundry) {
      if (p[0] > 7 || p[1] > 7 || p[2] > 7) {
        hooks.showToast(`Pressure critical! (α:${p[0]}, β:${p[1]}, γ:${p[2]}) — Aim for 6-6-6.`);
      }
    }
  };

  for (let i = 0; i < 4; i++) {
    const vz = (i - 1.5) * 2.05;
    const vGroup = new THREE.Group();
    vGroup.position.set(1.05, 1.48, vz);

    // Pipe stem
    const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.12, 0.14, 0.55, 12), copperMat);
    stem.rotation.z = Math.PI / 2;
    vGroup.add(stem);

    // Rotating handwheel (cloned material so hover highlights only this valve)
    const wheelPivot = new THREE.Group();
    wheelPivot.position.x = 0.28;
    const wheelMat = brassMat.clone();
    const rim = new THREE.Mesh(new THREE.TorusGeometry(0.44, 0.06, 10, 20), wheelMat);
    rim.rotation.y = Math.PI / 2;
    wheelPivot.add(rim);
    for (let s = 0; s < 4; s++) {
      const sp = new THREE.Mesh(new THREE.CylinderGeometry(0.03, 0.03, 0.86, 6), wheelMat);
      sp.rotation.x = (s * Math.PI) / 4;
      wheelPivot.add(sp);
    }
    vGroup.add(wheelPivot);

    // Status bulb above wheel
    const statusMat = new THREE.MeshStandardMaterial({
      color: 0x6e3a28,
      emissive: 0x441a0d,
      emissiveIntensity: 0.25,
    });
    const bulb = new THREE.Mesh(new THREE.SphereGeometry(0.14, 12, 12), statusMat);
    bulb.position.set(0.05, 0.72, 0);
    vGroup.add(bulb);

    // Nameplate clearly below wheel
    const plaque = new THREE.Mesh(
      new THREE.PlaneGeometry(1.42, 0.48),
      new THREE.MeshBasicMaterial({ map: createPlaqueTexture(VALVE_SPECS[i].short, VALVE_SPECS[i].note, { width: 320, height: 112 }) })
    );
    plaque.rotation.y = Math.PI / 2;
    plaque.position.set(0.1, -0.78, 0);
    vGroup.add(plaque);

    const hit = new THREE.Mesh(
      new THREE.BoxGeometry(0.95, 1.45, 1.3),
      new THREE.MeshBasicMaterial({ visible: false })
    );
    hit.position.set(0.25, 0.05, 0);
    hit.userData.interactable = {
      id: `foundry-valve-${i}`,
      label: `${VALVE_SPECS[i].name} (CLOSED)`,
      hint: `${VALVE_SPECS[i].note} · Press to open`,
      highlightTarget: rim,
      onInteract: () => {
        valvesOpen[i] = !valvesOpen[i];
        audio.playValve(valvesOpen[i]);
        updateGauges(true);
      },
    };
    vGroup.add(hit);
    interactables.push(hit);

    group.add(vGroup);
    valveRefs.push({ wheelPivot, statusMat, hit, targetRot: 0 });
  }

  // Steam Vent Reset Lever on right side (south-east of manifold)
  const resetBase = new THREE.Mesh(new THREE.CylinderGeometry(0.32, 0.42, 1.0, 8), ironMat);
  resetBase.position.set(2.4, 0.5, 5.2);
  group.add(resetBase);
  const resetArm = new THREE.Mesh(new THREE.CylinderGeometry(0.05, 0.05, 1.0, 8), brassMat);
  resetArm.position.set(2.4, 1.35, 5.2);
  resetArm.rotation.z = -0.35;
  group.add(resetArm);
  const resetKnob = new THREE.Mesh(new THREE.SphereGeometry(0.14, 12, 12), new THREE.MeshStandardMaterial({ color: 0xc94130, roughness: 0.4 }));
  resetKnob.position.set(2.58, 1.8, 5.2);
  group.add(resetKnob);
  const resetPlaque = new THREE.Mesh(
    new THREE.PlaneGeometry(1.18, 0.44),
    new THREE.MeshBasicMaterial({ map: createPlaqueTexture('VENT RESET', 'CLOSE ALL', { width: 288, height: 108 }) })
  );
  resetPlaque.rotation.y = Math.PI / 2;
  resetPlaque.position.set(2.86, 0.62, 5.2);
  group.add(resetPlaque);
  const resetHit = new THREE.Mesh(
    new THREE.BoxGeometry(1.0, 1.9, 1.0),
    new THREE.MeshBasicMaterial({ visible: false })
  );
  resetHit.position.set(2.4, 1.1, 5.2);
  resetHit.userData.interactable = {
    id: 'foundry-reset',
    label: 'Steam Vent Reset Lever',
    hint: 'Close all four valves',
    highlightTarget: resetKnob,
    onInteract: () => {
      for (let i = 0; i < 4; i++) valvesOpen[i] = false;
      audio.playSteamHiss(0.75);
      updateGauges(false);
      hooks.showToast('All boiler valves vented shut.');
    },
  };
  group.add(resetHit);
  interactables.push(resetHit);
  registerObstacle(cx + 2.4, cz + 5.2, 0.55);

  // Journal Page II on side workbench
  addJournalLectern(scene, interactables, textures, state, {
    x: cx + 3.6,
    z: cz - 5.2,
    rotY: 1.05,
    pageId: 1,
    title: 'Six-Bar Equilibrium',
  });

  // Expose helper for clean testing/inspection
  const api = {
    valvesOpen,
    getPressures: computePressures,
    toggleValve: (idx) => {
      valvesOpen[idx] = !valvesOpen[idx];
      audio.playValve(valvesOpen[idx]);
      updateGauges(true);
    },
    update: (t, dt) => {
      // Spin flywheel faster when solved
      const speed = state.puzzles.foundry ? 2.6 : 0.45;
      flywheel.rotation.z -= speed * dt;
      // Smooth valve wheel rotation
      for (const vr of valveRefs) {
        vr.wheelPivot.rotation.x += (vr.targetRot - vr.wheelPivot.rotation.x) * Math.min(1, dt * 8);
      }
      // Smooth pressure gauge needles
      for (const g of gaugeData) {
        g.needlePivot.rotation.x += (g.targetAngle - g.needlePivot.rotation.x) * Math.min(1, dt * 7);
      }
      // Gentle furnace flicker (kept balanced so gauges remain crisp)
      furnaceLight.intensity = (state.puzzles.foundry ? 14 : 9) + Math.sin(t * 7.5) * 1.4;
    },
  };

  return api;
}
