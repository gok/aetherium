import * as THREE from 'three';
import { createPlaqueTexture } from '../textures.js';
import { registerObstacle, addJournalLectern } from '../world.js';
import { audio } from '../audio.js';

const NOTES = [
  { name: 'C3', freq: 130.81, height: 6.2 },
  { name: 'D3', freq: 146.83, height: 5.5 },
  { name: 'E3', freq: 164.81, height: 4.9 },
  { name: 'G3', freq: 196.0, height: 4.3 },
  { name: 'C4', freq: 261.63, height: 3.6 },
];

const TARGET_INDICES = [0, 3, 2, 4]; // C3 -> G3 -> E3 -> C4

export function buildConservatory(scene, textures, interactables, state, hooks) {
  const cx = 32;
  const cy = 4.05;
  const cz = 4;

  const group = new THREE.Group();
  group.position.set(cx, cy, cz);
  scene.add(group);

  const brassMat = new THREE.MeshStandardMaterial({ map: textures.brass, metalness: 0.82, roughness: 0.25 });
  const copperMat = new THREE.MeshStandardMaterial({ map: textures.copper, metalness: 0.55, roughness: 0.42 });
  const woodMat = new THREE.MeshStandardMaterial({ map: textures.wood, roughness: 0.65 });
  const glassMat = new THREE.MeshStandardMaterial({
    color: 0x99f0d4,
    emissive: 0x1a5c4a,
    emissiveIntensity: 0.05,
    transparent: true,
    opacity: 0.14,
    roughness: 0.15,
    metalness: 0.08,
    side: THREE.DoubleSide,
  });

  // Octagonal verdigris-copper & glass pavilion with wide OPEN West archway (facing -X)
  const rad = 8.8;
  for (let i = 0; i < 8; i++) {
    const a = (i / 8) * Math.PI * 2 + Math.PI / 8;
    const px = Math.cos(a) * rad;
    const pz = Math.sin(a) * rad;
    const pillar = new THREE.Mesh(new THREE.CylinderGeometry(0.32, 0.4, 7.2, 8), copperMat);
    pillar.position.set(px, 3.6, pz);
    pillar.castShadow = true;
    group.add(pillar);
    registerObstacle(cx + px, cz + pz, 0.68);

    // Glass wall panels except on West entrance opening (angles around PI)
    const nextA = ((i + 1) / 8) * Math.PI * 2 + Math.PI / 8;
    const midA = (a + nextA) / 2;
    if (Math.cos(midA) < -0.65) continue;
    const mx = Math.cos(midA) * (rad * 0.92);
    const mz = Math.sin(midA) * (rad * 0.92);
    const panel = new THREE.Mesh(new THREE.BoxGeometry(0.18, 6.2, 6.1), glassMat);
    panel.position.set(mx, 3.2, mz);
    panel.rotation.y = -midA;
    group.add(panel);
    registerObstacle(cx + mx, cz + mz, 1.3);
  }

  // Structural copper cornice ring seating dome ribs cleanly atop pillars
  const corniceRing = new THREE.Mesh(new THREE.TorusGeometry(rad, 0.26, 10, 32), copperMat);
  corniceRing.rotation.x = Math.PI / 2;
  corniceRing.position.y = 7.05;
  group.add(corniceRing);

  // Open dome ribs overhead
  for (let i = 0; i < 8; i++) {
    const a = (i / 8) * Math.PI * 2;
    const rib = new THREE.Mesh(new THREE.TorusGeometry(rad, 0.18, 8, 24, Math.PI), copperMat);
    rib.position.y = 7.05;
    rib.rotation.y = a;
    group.add(rib);
  }
  const crownGlowMat = new THREE.MeshStandardMaterial({
    color: 0x80ffda,
    emissive: 0x3be0a4,
    emissiveIntensity: 0.35,
    roughness: 0.2,
  });
  const crownOrb = new THREE.Mesh(new THREE.OctahedronGeometry(0.95, 1), crownGlowMat);
  crownOrb.position.set(0, 10.6, 0);
  group.add(crownOrb);
  const domeLight = new THREE.PointLight(0x3be0a4, 8, 20, 1.5);
  domeLight.position.set(0, 8.2, 0);
  group.add(domeLight);

  // Entrance sign facing West (-X)
  const cSign = new THREE.Mesh(
    new THREE.BoxGeometry(0.24, 1.25, 5.2),
    new THREE.MeshStandardMaterial({ map: createPlaqueTexture('CONSERVATORY', 'THE HARMONIC ORGAN') })
  );
  cSign.position.set(-8.6, 6.2, 0);
  group.add(cSign);

  // Mahogany Organ Console facing West (-X)
  const consoleBox = new THREE.Mesh(new THREE.BoxGeometry(2.0, 1.5, 8.6), woodMat);
  consoleBox.position.set(2.2, 0.75, 0);
  consoleBox.castShadow = true;
  consoleBox.receiveShadow = true;
  group.add(consoleBox);
  registerObstacle(cx + 2.2, cz - 2.6, 1.2);
  registerObstacle(cx + 2.2, cz, 1.2);
  registerObstacle(cx + 2.2, cz + 2.6, 1.2);

  // Scrambled initial stops: [D3, C3, C4, E3]
  const pipeStops = [1, 0, 4, 2];
  const pipeRefs = [];
  let melodyTimers = [];

  // 4 Monumental Brass Organ Pipes + Pitch Sliders
  for (let i = 0; i < 4; i++) {
    const pz = (i - 1.5) * 1.95;
    const pGroup = new THREE.Group();
    pGroup.position.set(2.6, 1.5, pz);

    const tube = new THREE.Mesh(new THREE.CylinderGeometry(0.32, 0.24, 1.0, 18), brassMat);
    tube.castShadow = true;
    pGroup.add(tube);

    const flare = new THREE.Mesh(new THREE.CylinderGeometry(0.45, 0.32, 0.42, 18), brassMat);
    pGroup.add(flare);

    const haloMat = new THREE.MeshStandardMaterial({
      color: 0x3be0a4,
      emissive: 0x3be0a4,
      emissiveIntensity: 0.1,
    });
    const halo = new THREE.Mesh(new THREE.TorusGeometry(0.42, 0.05, 8, 20), haloMat);
    halo.rotation.x = Math.PI / 2;
    pGroup.add(halo);

    // Interactive pitch slider plaque on front (-X) face of console
    const plaqueCanvas = document.createElement('canvas');
    plaqueCanvas.width = 256;
    plaqueCanvas.height = 128;
    const plaqueTex = new THREE.CanvasTexture(plaqueCanvas);
    plaqueTex.colorSpace = THREE.SRGBColorSpace;
    const drawStopPlaque = () => {
      const ctx = plaqueCanvas.getContext('2d');
      ctx.fillStyle = '#18241e';
      ctx.fillRect(0, 0, 256, 128);
      ctx.strokeStyle = '#d8b05c';
      ctx.lineWidth = 8;
      ctx.strokeRect(6, 6, 244, 116);
      ctx.fillStyle = '#cbb07c';
      ctx.font = 'bold 26px Georgia';
      ctx.textAlign = 'center';
      ctx.fillText(`PIPE ${['I', 'II', 'III', 'IV'][i]}`, 128, 38);
      ctx.fillStyle = '#70ffd0';
      ctx.font = 'bold 54px ui-monospace, monospace';
      ctx.fillText(NOTES[pipeStops[i]].name, 128, 92);
      plaqueTex.needsUpdate = true;
    };
    drawStopPlaque();

    const plaque = new THREE.Mesh(
      new THREE.PlaneGeometry(1.15, 0.58),
      new THREE.MeshBasicMaterial({ map: plaqueTex })
    );
    plaque.rotation.y = -Math.PI / 2;
    plaque.position.set(-1.45, -0.52, 0);
    pGroup.add(plaque);

    // Handle knob (cloned material so hover highlights only this pipe)
    const handle = new THREE.Mesh(new THREE.SphereGeometry(0.2, 12, 12), brassMat.clone());
    handle.position.set(-1.55, 0.25, 0);
    pGroup.add(handle);

    const hit = new THREE.Mesh(
      new THREE.BoxGeometry(1.2, 2.2, 1.45),
      new THREE.MeshBasicMaterial({ visible: false })
    );
    hit.position.set(-1.3, 0.1, 0);
    hit.userData.interactable = {
      id: `organ-pipe-${i}`,
      label: `Organ Pipe ${['I', 'II', 'III', 'IV'][i]} (${NOTES[pipeStops[i]].name})`,
      hint: 'Click to tune to next note',
      highlightTarget: handle,
      onInteract: () => {
        pipeStops[i] = (pipeStops[i] + 1) % NOTES.length;
        const note = NOTES[pipeStops[i]];
        audio.playOrganNote(note.freq, 0.55);
        pipeRefs[i].pulse = 1.0;
        drawStopPlaque();
        updatePipeVisual(i);
        hit.userData.interactable.label = `Organ Pipe ${['I', 'II', 'III', 'IV'][i]} (${note.name})`;
      },
    };
    pGroup.add(hit);
    interactables.push(hit);

    group.add(pGroup);
    pipeRefs.push({ tube, flare, halo, haloMat, handle, hit, drawStopPlaque, targetH: NOTES[pipeStops[i]].height, currentH: NOTES[pipeStops[i]].height, pulse: 0 });
  }

  const updatePipeVisual = (i) => {
    const pr = pipeRefs[i];
    pr.targetH = NOTES[pipeStops[i]].height;
    pr.hit.userData.interactable.label = `Organ Pipe ${['I', 'II', 'III', 'IV'][i]} (${NOTES[pipeStops[i]].name})`;
  };

  for (let i = 0; i < 4; i++) updatePipeVisual(i);

  // Brass Phonograph / Chime Box (plays target melody C3 -> G3 -> E3 -> C4)
  const phono = new THREE.Group();
  phono.position.set(-1.6, 0, -4.6);
  const pBox = new THREE.Mesh(new THREE.BoxGeometry(1.1, 1.15, 1.1), woodMat);
  pBox.position.y = 0.58;
  pBox.castShadow = true;
  phono.add(pBox);
  const horn = new THREE.Mesh(new THREE.ConeGeometry(0.65, 1.25, 16, 1, true), new THREE.MeshStandardMaterial({ map: textures.brass, side: THREE.DoubleSide, metalness: 0.85, roughness: 0.22 }));
  horn.position.set(-0.2, 1.85, 0);
  horn.rotation.z = 0.65;
  phono.add(horn);
  const phonoPlaque = new THREE.Mesh(
    new THREE.PlaneGeometry(1.18, 0.44),
    new THREE.MeshBasicMaterial({ map: createPlaqueTexture('PHONOGRAPH', 'HEAR MOTIF', { width: 320, height: 112 }) })
  );
  phonoPlaque.rotation.y = -Math.PI / 2;
  phonoPlaque.position.set(-0.62, 0.72, 0);
  phono.add(phonoPlaque);

  const phonoHit = new THREE.Mesh(
    new THREE.BoxGeometry(1.3, 2.2, 1.3),
    new THREE.MeshBasicMaterial({ visible: false })
  );
  phonoHit.position.y = 1.1;
  phonoHit.userData.interactable = {
    id: 'conservatory-phonograph',
    label: 'Antique Brass Phonograph',
    hint: 'Play the Aetherial Motif clue',
    highlightTarget: horn,
    onInteract: () => {
      melodyTimers.forEach(clearTimeout);
      melodyTimers = [];
      hooks.showMelodyStrip(true, -1);
      TARGET_INDICES.forEach((nIdx, step) => {
        const tm = setTimeout(() => {
          audio.playOrganNote(NOTES[nIdx].freq, 0.55);
          hooks.showMelodyStrip(true, step);
        }, step * 620);
        melodyTimers.push(tm);
      });
      melodyTimers.push(setTimeout(() => hooks.showMelodyStrip(false, -1), 3200));
    },
  };
  phono.add(phonoHit);
  interactables.push(phonoHit);
  group.add(phono);
  registerObstacle(cx - 1.6, cz - 4.6, 0.75);

  // Sound the Organ Lever (south side of console)
  const leverBase = new THREE.Mesh(new THREE.CylinderGeometry(0.32, 0.44, 1.1, 8), copperMat);
  leverBase.position.set(-0.6, 0.55, 4.6);
  group.add(leverBase);
  const leverArm = new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.06, 1.1, 8), brassMat);
  leverArm.position.set(-0.6, 1.45, 4.6);
  leverArm.rotation.z = 0.35;
  group.add(leverArm);
  const leverKnob = new THREE.Mesh(new THREE.SphereGeometry(0.16, 12, 12), new THREE.MeshStandardMaterial({ color: 0x3be0a4, emissive: 0x1a9c6c, emissiveIntensity: 0.6 }));
  leverKnob.position.set(-0.8, 1.9, 4.6);
  group.add(leverKnob);
  const leverPlaque = new THREE.Mesh(
    new THREE.PlaneGeometry(1.24, 0.44),
    new THREE.MeshBasicMaterial({ map: createPlaqueTexture('SOUND ORGAN', 'TEST CHORD', { width: 320, height: 112 }) })
  );
  leverPlaque.rotation.y = -Math.PI / 2;
  leverPlaque.position.set(-1.05, 0.74, 4.6);
  group.add(leverPlaque);

  const testChord = () => {
    audio.playLever();
    melodyTimers.forEach(clearTimeout);
    melodyTimers = [];
    pipeStops.forEach((nIdx, step) => {
      melodyTimers.push(setTimeout(() => {
        audio.playOrganNote(NOTES[nIdx].freq, 0.58);
        pipeRefs[step].pulse = 1.2;
      }, step * 360));
    });

    const match = TARGET_INDICES.every((t, i) => pipeStops[i] === t);
    if (match) {
      if (!state.puzzles.conservatory) {
        state.puzzles.conservatory = true;
        melodyTimers.push(setTimeout(() => {
          audio.playConduitSurge();
          hooks.onPuzzleSolved('conservatory', 'Emerald Harmonic Conduit Restored! The Aetherial Chord resonates.');
        }, 1500));
      }
    } else {
      melodyTimers.push(setTimeout(() => {
        const played = pipeStops.map((s) => NOTES[s].name).join(' · ');
        hooks.showToast(`Played [${played}]. Compare with the Phonograph or Journal Page III.`);
      }, 1550));
    }
  };

  const leverHit = new THREE.Mesh(
    new THREE.BoxGeometry(1.1, 2.1, 1.1),
    new THREE.MeshBasicMaterial({ visible: false })
  );
  leverHit.position.set(-0.6, 1.1, 4.6);
  leverHit.userData.interactable = {
    id: 'conservatory-lever',
    label: 'Sound the Organ Lever',
    hint: 'Play all 4 pipes & test harmony',
    highlightTarget: leverKnob,
    onInteract: testChord,
  };
  group.add(leverHit);
  interactables.push(leverHit);
  registerObstacle(cx - 0.6, cz + 4.6, 0.62);

  // Journal Page III inside Conservatory
  addJournalLectern(scene, interactables, textures, state, {
    x: cx - 3.6,
    z: cz + 4.9,
    rotY: -2.2,
    pageId: 2,
    title: 'The Aetherial Chord',
  });

  return {
    pipeStops,
    setStop: (i, val) => {
      pipeStops[i] = val;
      pipeRefs[i].drawStopPlaque();
      updatePipeVisual(i);
    },
    testChord,
    update: (t, dt) => {
      crownOrb.rotation.y += dt * (state.puzzles.conservatory ? 2.4 : 0.6);
      crownGlowMat.emissiveIntensity = state.puzzles.conservatory ? 2.2 : 0.35 + Math.sin(t * 2) * 0.1;
      domeLight.intensity = state.puzzles.conservatory ? 28 : 8;

      for (const pr of pipeRefs) {
        pr.currentH += (pr.targetH - pr.currentH) * Math.min(1, dt * 8);
        pr.tube.scale.y = pr.currentH;
        pr.tube.position.y = pr.currentH * 0.5;
        pr.flare.position.y = pr.currentH + 0.18;
        pr.halo.position.y = pr.currentH * 0.6;
        pr.pulse = Math.max(0, pr.pulse - dt * 1.8);
        pr.haloMat.emissiveIntensity = state.puzzles.conservatory ? 1.8 : 0.1 + pr.pulse * 2.2;
      }
    },
  };
}
