import * as THREE from 'three';
import { createPlaqueTexture } from '../textures.js';
import { registerObstacle, addJournalLectern, getTerrainHeight } from '../world.js';
import { audio } from '../audio.js';

const COMPASS = ['N', 'NE', 'E', 'SE', 'S', 'SW', 'W', 'NW'];
const RING_SPECS = [
  { name: 'Outer Solar Ring', color: 0xff6b52, target: 2, radius: 3.1 }, // E (90°)
  { name: 'Middle Lunar Ring', color: 0x5cb3ff, target: 0, radius: 2.35 }, // N (0°)
  { name: 'Inner Aether Ring', color: 0x3be0a4, target: 5, radius: 1.6 }, // SW (225°)
];

export function buildObservatory(scene, textures, interactables, state, hooks) {
  const cx = -22;
  const cy = 6.55;
  const cz = -22;

  const group = new THREE.Group();
  group.position.set(cx, cy, cz);
  scene.add(group);

  const stoneMat = new THREE.MeshStandardMaterial({ map: textures.stone, roughness: 0.8 });
  const brassMat = new THREE.MeshStandardMaterial({ map: textures.brass, metalness: 0.82, roughness: 0.26 });
  const copperMat = new THREE.MeshStandardMaterial({ map: textures.copper, metalness: 0.52, roughness: 0.44 });

  // Stone rotunda walls with wide OPEN South-East archway facing the NW ramp
  const wallR = 8.1;
  for (let i = 0; i < 12; i++) {
    const a = (i / 12) * Math.PI * 2;
    // Open towards +X, +Z (angle ~ PI/4)
    const diff = Math.abs(Math.atan2(Math.sin(a - Math.PI / 4), Math.cos(a - Math.PI / 4)));
    if (diff < 0.62) continue;
    const wx = Math.cos(a) * wallR;
    const wz = Math.sin(a) * wallR;
    const wall = new THREE.Mesh(new THREE.BoxGeometry(0.85, 5.4, 4.3), stoneMat);
    wall.position.set(wx, 2.7, wz);
    wall.rotation.y = -a;
    wall.castShadow = true;
    wall.receiveShadow = true;
    group.add(wall);
    registerObstacle(cx + wx, cz + wz, 1.35);
  }

  // Copper Observatory Dome (open hemisphere rim so twilight stars shine in!)
  const domePivot = new THREE.Group();
  domePivot.position.y = 5.4;
  const dome = new THREE.Mesh(
    new THREE.SphereGeometry(wallR + 0.25, 24, 16, 0, Math.PI * 1.65, 0, Math.PI * 0.46),
    copperMat
  );
  dome.material = copperMat.clone();
  dome.material.side = THREE.DoubleSide;
  domePivot.add(dome);
  group.add(domePivot);

  // Sign facing South-East ramp
  const oSign = new THREE.Mesh(
    new THREE.BoxGeometry(4.8, 1.2, 0.24),
    new THREE.MeshStandardMaterial({ map: createPlaqueTexture('OBSERVATORY', 'CELESTIAL ASTROLABE') })
  );
  oSign.position.set(5.4, 5.8, 5.4);
  oSign.rotation.y = Math.PI / 4;
  group.add(oSign);

  // Central Astrolabe Pedestal
  const ped = new THREE.Mesh(new THREE.CylinderGeometry(1.1, 1.5, 1.4, 16), stoneMat);
  ped.position.set(0, 0.7, 0);
  group.add(ped);
  registerObstacle(cx, cz, 1.5);

  const compassRim = new THREE.Mesh(new THREE.TorusGeometry(3.65, 0.14, 10, 48), brassMat);
  compassRim.rotation.x = Math.PI / 2;
  compassRim.position.y = 3.2;
  group.add(compassRim);

  // Cardinal Compass Markers (N, E, S, W) as upright non-mirrored sprites
  for (const [label, angle] of [['N', 0], ['E', Math.PI / 2], ['S', Math.PI], ['W', -Math.PI / 2]]) {
    const sp = new THREE.Sprite(
      new THREE.SpriteMaterial({
        map: createPlaqueTexture(label, '', { width: 128, height: 128, bg: '#0f1c30' }),
        depthWrite: false,
      })
    );
    sp.scale.set(0.95, 0.95, 1);
    sp.position.set(Math.sin(angle) * 3.9, 3.72, -Math.cos(angle) * 3.9);
    group.add(sp);
  }

  // Scrambled initial ring positions: [W(6), SE(3), NE(1)]
  const ringSteps = [6, 3, 1];
  const ringRefs = [];

  for (let i = 0; i < 3; i++) {
    const spec = RING_SPECS[i];
    const pivot = new THREE.Group();
    pivot.position.y = 3.2 + (i - 1) * 0.18;

    const ring = new THREE.Mesh(new THREE.TorusGeometry(spec.radius, 0.11, 10, 40), brassMat);
    ring.rotation.x = Math.PI / 2;
    pivot.add(ring);

    const lensMat = new THREE.MeshStandardMaterial({
      color: spec.color,
      emissive: spec.color,
      emissiveIntensity: 1.2,
      roughness: 0.15,
    });
    const lens = new THREE.Mesh(new THREE.SphereGeometry(0.32, 14, 14), lensMat);
    lens.position.set(0, 0, -spec.radius); // step 0 = North (-Z)
    pivot.add(lens);

    group.add(pivot);
    const startAngle = -ringSteps[i] * (Math.PI / 4);
    pivot.rotation.y = startAngle;
    ringRefs.push({ pivot, lens, targetAngle: startAngle });
  }

  // Central Starlight Crystal Core & Beam
  const coreMat = new THREE.MeshStandardMaterial({
    color: 0x8cc8ff,
    emissive: 0x5cb3ff,
    emissiveIntensity: 0.35,
    roughness: 0.15,
  });
  const core = new THREE.Mesh(new THREE.OctahedronGeometry(0.68, 1), coreMat);
  core.position.y = 3.2;
  group.add(core);

  const beamMat = new THREE.MeshBasicMaterial({
    color: 0x99d6ff,
    transparent: true,
    opacity: 0.0,
    blending: THREE.AdditiveBlending,
    depthWrite: false,
  });
  const beam = new THREE.Mesh(new THREE.CylinderGeometry(0.35, 1.0, 14, 16, 1, true), beamMat);
  beam.position.y = 8.5;
  group.add(beam);

  const obsLight = new THREE.PointLight(0x5cb3ff, 10, 20, 1.5);
  obsLight.position.set(0, 4.6, 0);
  group.add(obsLight);

  // --- Front Control Console (facing SE ramp toward +X, +Z) ---
  const consoleGroup = new THREE.Group();
  consoleGroup.position.set(3.2, 0, 3.2);
  consoleGroup.rotation.y = Math.PI / 4; // local +Z faces outward toward SE player
  group.add(consoleGroup);

  const cBody = new THREE.Mesh(new THREE.BoxGeometry(5.6, 1.2, 1.2), stoneMat);
  cBody.position.y = 0.6;
  cBody.castShadow = true;
  consoleGroup.add(cBody);
  registerObstacle(cx + 3.2, cz + 3.2, 1.4);

  // Live Bearing Readout Plaque
  const readoutCanvas = document.createElement('canvas');
  readoutCanvas.width = 512;
  readoutCanvas.height = 160;
  const readoutTex = new THREE.CanvasTexture(readoutCanvas);
  readoutTex.colorSpace = THREE.SRGBColorSpace;
  const updateReadout = () => {
    const ctx = readoutCanvas.getContext('2d');
    ctx.fillStyle = '#0f1c30';
    ctx.fillRect(0, 0, 512, 160);
    ctx.strokeStyle = '#d8b05c';
    ctx.lineWidth = 8;
    ctx.strokeRect(6, 6, 500, 148);
    ctx.font = 'bold 24px Georgia';
    ctx.textAlign = 'center';
    const colors = ['#ff8570', '#70c2ff', '#5af0b8'];
    const labels = ['SOLAR', 'LUNAR', 'AETHER'];
    for (let i = 0; i < 3; i++) {
      const x = 92 + i * 164;
      ctx.fillStyle = colors[i];
      ctx.fillText(labels[i], x, 48);
      ctx.fillStyle = '#fff5df';
      ctx.font = 'bold 46px ui-monospace, monospace';
      ctx.fillText(COMPASS[ringSteps[i]], x, 108);
      ctx.font = 'bold 24px Georgia';
    }
    readoutTex.needsUpdate = true;
  };
  updateReadout();

  const readoutMesh = new THREE.Mesh(
    new THREE.PlaneGeometry(4.6, 1.42),
    new THREE.MeshBasicMaterial({ map: readoutTex })
  );
  readoutMesh.position.set(0, 2.05, 0.25);
  consoleGroup.add(readoutMesh);

  // 3 Brass Gear-Crank Wheels (each rotates its ring +45° clockwise)
  const wheelHits = [];
  for (let i = 0; i < 3; i++) {
    const wx = (i - 1) * 1.6;
    // Cloned material so hover highlights only this individual crank wheel
    const wheel = new THREE.Mesh(new THREE.TorusGeometry(0.4, 0.06, 8, 18), brassMat.clone());
    wheel.position.set(wx, 1.1, 0.68);
    consoleGroup.add(wheel);

    const gem = new THREE.Mesh(
      new THREE.SphereGeometry(0.14, 12, 12),
      new THREE.MeshStandardMaterial({ color: RING_SPECS[i].color, emissive: RING_SPECS[i].color, emissiveIntensity: 1.0 })
    );
    gem.position.set(wx, 1.1, 0.72);
    consoleGroup.add(gem);

    const hit = new THREE.Mesh(
      new THREE.BoxGeometry(1.15, 1.35, 1.0),
      new THREE.MeshBasicMaterial({ visible: false })
    );
    hit.position.set(wx, 1.05, 0.68);
    hit.userData.interactable = {
      id: `astrolabe-ring-${i}`,
      label: `Turn ${RING_SPECS[i].name} (${COMPASS[ringSteps[i]]})`,
      hint: 'Rotate +45° clockwise',
      highlightTarget: wheel,
      onInteract: () => {
        ringSteps[i] = (ringSteps[i] + 1) % 8;
        ringRefs[i].targetAngle -= Math.PI / 4;
        audio.playRatchet();
        updateReadout();
        hit.userData.interactable.label = `Turn ${RING_SPECS[i].name} (${COMPASS[ringSteps[i]]})`;
      },
    };
    consoleGroup.add(hit);
    interactables.push(hit);
    wheelHits.push(hit);
  }

  // Align Lenses Lever
  const lArm = new THREE.Mesh(new THREE.CylinderGeometry(0.05, 0.05, 0.95, 8), brassMat);
  lArm.position.set(2.4, 1.3, 0.35);
  lArm.rotation.x = 0.35;
  consoleGroup.add(lArm);
  const lKnob = new THREE.Mesh(
    new THREE.SphereGeometry(0.15, 12, 12),
    new THREE.MeshStandardMaterial({ color: 0x5cb3ff, emissive: 0x2c7be5, emissiveIntensity: 0.7 })
  );
  lKnob.position.set(2.4, 1.72, 0.52);
  consoleGroup.add(lKnob);

  const alignLenses = () => {
    audio.playLever();
    const ok = RING_SPECS.every((s, i) => ringSteps[i] === s.target);
    if (ok) {
      if (!state.puzzles.observatory) {
        state.puzzles.observatory = true;
        audio.playConduitSurge();
        hooks.onPuzzleSolved('observatory', 'Sapphire Celestial Conduit Restored! Starlight locks into the spire.');
      }
    } else {
      hooks.showToast(
        `Alignment mismatch (Solar:${COMPASS[ringSteps[0]]}, Lunar:${COMPASS[ringSteps[1]]}, Aether:${COMPASS[ringSteps[2]]}). Check the NE Lookout Spyglass!`
      );
    }
  };

  const lHit = new THREE.Mesh(
    new THREE.BoxGeometry(0.95, 1.6, 0.95),
    new THREE.MeshBasicMaterial({ visible: false })
  );
  lHit.position.set(2.4, 1.25, 0.4);
  lHit.userData.interactable = {
    id: 'observatory-align',
    label: 'Align Lenses Lever',
    hint: 'Engage starlight beam',
    highlightTarget: lKnob,
    onInteract: alignLenses,
  };
  consoleGroup.add(lHit);
  interactables.push(lHit);

  // --- North-East Artificer's Lookout Gazebo at (20, 5.5, -20) ---
  buildLookoutGazebo(scene, textures, interactables, state, hooks);

  return {
    ringSteps,
    setRingStep: (i, step) => {
      ringSteps[i] = ((step % 8) + 8) % 8;
      ringRefs[i].targetAngle = -ringSteps[i] * (Math.PI / 4);
      wheelHits[i].userData.interactable.label = `Turn ${RING_SPECS[i].name} (${COMPASS[ringSteps[i]]})`;
      updateReadout();
    },
    alignLenses,
    update: (t, dt) => {
      core.rotation.y += dt * (state.puzzles.observatory ? 2.5 : 0.7);
      coreMat.emissiveIntensity = state.puzzles.observatory ? 2.2 : 0.35 + Math.sin(t * 2.2) * 0.12;
      obsLight.intensity = state.puzzles.observatory ? 30 : 10;
      const targetOpacity = state.puzzles.observatory ? 0.55 : 0.0;
      beamMat.opacity += (targetOpacity - beamMat.opacity) * Math.min(1, dt * 2.5);
      if (state.puzzles.observatory) {
        domePivot.rotation.y += dt * 0.12;
      }
      for (const r of ringRefs) {
        r.pivot.rotation.y += (r.targetAngle - r.pivot.rotation.y) * Math.min(1, dt * 7);
      }
    },
  };
}

function buildLookoutGazebo(scene, textures, interactables, state, hooks) {
  const lx = 20;
  const lz = -20;
  const ly = getTerrainHeight(lx, lz, state);
  const g = new THREE.Group();
  g.position.set(lx, ly, lz);
  scene.add(g);

  const stoneMat = new THREE.MeshStandardMaterial({ map: textures.stone, roughness: 0.8 });
  const brassMat = new THREE.MeshStandardMaterial({ map: textures.brass, metalness: 0.82, roughness: 0.24 });
  const copperMat = new THREE.MeshStandardMaterial({ map: textures.copper, metalness: 0.5, roughness: 0.45 });

  // Hexagonal stone pergola columns & domed roof
  for (let i = 0; i < 6; i++) {
    const a = (i / 6) * Math.PI * 2;
    const px = Math.cos(a) * 5.2;
    const pz = Math.sin(a) * 5.2;
    const col = new THREE.Mesh(new THREE.CylinderGeometry(0.28, 0.34, 4.2, 8), stoneMat);
    col.position.set(px, 2.1, pz);
    col.castShadow = true;
    g.add(col);
    registerObstacle(lx + px, lz + pz, 0.55);
  }
  const roof = new THREE.Mesh(new THREE.ConeGeometry(6.0, 2.8, 6), copperMat);
  roof.position.y = 5.4;
  roof.castShadow = true;
  g.add(roof);

  // Brass Spyglass mounted on tripod facing NW across the island toward Observatory
  const spy = new THREE.Group();
  spy.position.set(-1.6, 0, -1.2);
  spy.rotation.y = Math.PI * 0.25;
  for (let i = 0; i < 3; i++) {
    const leg = new THREE.Mesh(new THREE.CylinderGeometry(0.04, 0.05, 1.55, 6), brassMat);
    const a = (i / 3) * Math.PI * 2;
    leg.position.set(Math.cos(a) * 0.32, 0.72, Math.sin(a) * 0.32);
    leg.rotation.z = Math.cos(a) * 0.24;
    leg.rotation.x = -Math.sin(a) * 0.24;
    spy.add(leg);
  }
  const tube = new THREE.Mesh(new THREE.CylinderGeometry(0.11, 0.07, 1.45, 14), brassMat);
  tube.position.set(0, 1.55, 0);
  tube.rotation.x = Math.PI / 2 - 0.32;
  spy.add(tube);

  const spyHit = new THREE.Mesh(
    new THREE.BoxGeometry(1.1, 1.9, 1.2),
    new THREE.MeshBasicMaterial({ visible: false })
  );
  spyHit.position.set(0, 1.2, 0);
  spyHit.userData.interactable = {
    id: 'lookout-spyglass',
    label: 'Brass Celestial Spyglass',
    hint: 'Observe planetary conjunction',
    highlightTarget: tube,
    onInteract: () => {
      audio.playRatchet();
      hooks.openSpyglass();
    },
  };
  spy.add(spyHit);
  interactables.push(spyHit);
  g.add(spy);
  registerObstacle(lx - 1.6, lz - 1.2, 0.65);

  // Journal Page IV on reading lectern
  addJournalLectern(scene, interactables, textures, state, {
    x: lx + 1.8,
    z: lz - 0.8,
    rotY: -0.6,
    pageId: 3,
    title: 'Conjunction of Aetherium',
  });
}
