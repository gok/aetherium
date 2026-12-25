import * as THREE from 'three';
import { createPlaqueTexture } from '../textures.js';
import { createGear, registerObstacle } from '../world.js';
import { audio } from '../audio.js';

export function buildSanctum(scene, textures, interactables, state, hooks) {
  const brassMat = new THREE.MeshStandardMaterial({ map: textures.brass, metalness: 0.84, roughness: 0.24 });
  const copperMat = new THREE.MeshStandardMaterial({ map: textures.copper, metalness: 0.55, roughness: 0.42 });
  const ironMat = new THREE.MeshStandardMaterial({ map: textures.iron, metalness: 0.72, roughness: 0.42 });
  const woodMat = new THREE.MeshStandardMaterial({ map: textures.wood, roughness: 0.72 });
  const stoneMat = new THREE.MeshStandardMaterial({ map: textures.stone, roughness: 0.82 });

  // --- Master Ignition Pedestal on North edge of Central Plaza (0, 4.05, -12.6) ---
  const pedGroup = new THREE.Group();
  pedGroup.position.set(0, 4.05, -12.6);
  scene.add(pedGroup);

  const ped = new THREE.Mesh(new THREE.BoxGeometry(2.8, 1.3, 1.2), new THREE.MeshStandardMaterial({ map: textures.stone, roughness: 0.72, metalness: 0.15 }));
  ped.position.y = 0.65;
  ped.castShadow = true;
  ped.receiveShadow = true;
  pedGroup.add(ped);
  registerObstacle(0, -12.6, 1.15);

  const pedTrim = new THREE.Mesh(new THREE.BoxGeometry(2.92, 0.12, 1.32), brassMat);
  pedTrim.position.y = 1.32;
  pedGroup.add(pedTrim);

  const masterPlaque = new THREE.Mesh(
    new THREE.PlaneGeometry(2.35, 0.66),
    new THREE.MeshBasicMaterial({ map: createPlaqueTexture('MASTER IGNITION', 'LOWER DRAWBRIDGE', { width: 448, height: 128 }) })
  );
  masterPlaque.position.set(0, 0.85, 0.62);
  pedGroup.add(masterPlaque);

  const pedFill = new THREE.PointLight(0xffcf88, 6, 8, 1.6);
  pedFill.position.set(0, 1.8, 1.8);
  pedGroup.add(pedFill);

  // 3 Status Gems matching the 3 conduits
  const socketColors = [
    { key: 'foundry', x: -0.7, color: 0xffb84d },
    { key: 'conservatory', x: 0, color: 0x3be0a4 },
    { key: 'observatory', x: 0.7, color: 0x5cb3ff },
  ];
  const socketMats = {};
  for (const s of socketColors) {
    const mat = new THREE.MeshStandardMaterial({ color: s.color, emissive: s.color, emissiveIntensity: 0.08 });
    const gem = new THREE.Mesh(new THREE.SphereGeometry(0.18, 12, 12), mat);
    gem.position.set(s.x, 1.46, 0.25);
    pedGroup.add(gem);
    socketMats[s.key] = mat;
  }

  // Master Ignition Lever
  const mPivot = new THREE.Group();
  mPivot.position.set(0, 1.3, -0.25);
  mPivot.rotation.x = 0.48;
  const mArm = new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.06, 1.15, 8), brassMat);
  mArm.position.y = 0.55;
  mPivot.add(mArm);
  const mKnob = new THREE.Mesh(
    new THREE.SphereGeometry(0.18, 12, 12),
    new THREE.MeshStandardMaterial({ color: 0xffe285, emissive: 0xffb84d, emissiveIntensity: 0.5 })
  );
  mKnob.position.y = 1.15;
  mPivot.add(mKnob);
  pedGroup.add(mPivot);

  const lowerBridge = () => {
    const missing = [];
    if (!state.puzzles.foundry) missing.push('Boiler Foundry');
    if (!state.puzzles.conservatory) missing.push('Conservatory');
    if (!state.puzzles.observatory) missing.push('Observatory');

    if (missing.length > 0) {
      audio.playErrorClunk();
      hooks.showToast(`Power insufficient! Still unpowered: ${missing.join(', ')}.`);
      return;
    }

    if (!state.bridgeLowered) {
      state.bridgeLowered = true;
      audio.playLever();
      audio.playBridgeRumble();
      hooks.showToast('All conduits engaged — The North Sanctum Drawbridge is lowering!');
      hooks.onBridgeLowered();
    } else {
      hooks.showToast('The North Sanctum Drawbridge is already lowered.');
    }
  };

  const mHit = new THREE.Mesh(
    new THREE.BoxGeometry(2.4, 2.3, 1.6),
    new THREE.MeshBasicMaterial({ visible: false })
  );
  mHit.position.set(0, 1.25, 0);
  mHit.userData.interactable = {
    id: 'master-ignition',
    label: 'Master Ignition Lever',
    hint: 'Engage drawbridge when all 3 conduits glow',
    highlightTarget: mKnob,
    onInteract: lowerBridge,
  };
  pedGroup.add(mHit);
  interactables.push(mHit);

  // --- Mechanical Drawbridge spanning Chasm (z = -13.6 -> -33.2) ---
  const bridgePivot = new THREE.Group();
  bridgePivot.position.set(0, 4.02, -13.6);
  // Initially raised nearly vertical (pointing up and slightly forward)
  let bridgeAngle = 1.32;
  bridgePivot.rotation.x = bridgeAngle;
  scene.add(bridgePivot);

  const deckLen = 20.2;
  const deck = new THREE.Mesh(new THREE.BoxGeometry(6.0, 0.44, deckLen), woodMat);
  deck.position.set(0, -0.1, -deckLen / 2);
  deck.castShadow = true;
  deck.receiveShadow = true;
  bridgePivot.add(deck);

  for (const sx of [-2.9, 2.9]) {
    const rail = new THREE.Mesh(new THREE.BoxGeometry(0.28, 0.9, deckLen), brassMat);
    rail.position.set(sx, 0.45, -deckLen / 2);
    rail.castShadow = true;
    bridgePivot.add(rail);
  }

  // Twin Drawbridge Gate Towers flanking south edge
  for (const sx of [-3.9, 3.9]) {
    const tower = new THREE.Mesh(new THREE.BoxGeometry(1.5, 9.5, 1.5), stoneMat);
    tower.position.set(sx, 8.6, -13.9);
    tower.castShadow = true;
    scene.add(tower);
    registerObstacle(sx, -13.9, 1.0);
    const cap = new THREE.Mesh(new THREE.ConeGeometry(1.25, 1.8, 4), copperMat);
    cap.position.set(sx, 14.2, -13.9);
    cap.rotation.y = Math.PI / 4;
    scene.add(cap);
  }

  // --- Chrono-Vault Sanctum Temple at (0, 4.05, -42) ---
  const sGroup = new THREE.Group();
  sGroup.position.set(0, 4.05, -42);
  scene.add(sGroup);

  // Grand domed colonnade (8 tall stone & brass pillars)
  for (let i = 0; i < 8; i++) {
    const a = (i / 8) * Math.PI * 2 + Math.PI / 8;
    const px = Math.cos(a) * 8.2;
    const pz = Math.sin(a) * 8.2;
    const pillar = new THREE.Mesh(new THREE.CylinderGeometry(0.55, 0.68, 9.2, 12), stoneMat);
    pillar.position.set(px, 4.6, pz);
    pillar.castShadow = true;
    sGroup.add(pillar);
    registerObstacle(px, -42 + pz, 0.95);
  }

  // Ornate brass dome
  const ringBase = new THREE.Mesh(new THREE.TorusGeometry(8.2, 0.42, 10, 32), brassMat);
  ringBase.rotation.x = Math.PI / 2;
  ringBase.position.y = 9.2;
  sGroup.add(ringBase);

  for (let i = 0; i < 8; i++) {
    const a = (i / 8) * Math.PI * 2;
    const rib = new THREE.Mesh(new THREE.TorusGeometry(8.2, 0.24, 8, 24, Math.PI), brassMat);
    rib.position.y = 9.2;
    rib.rotation.y = a;
    sGroup.add(rib);
  }

  // Stepped altar dais
  const dais = new THREE.Mesh(new THREE.CylinderGeometry(3.2, 3.8, 0.6, 16), brassMat);
  dais.position.y = 0.3;
  dais.receiveShadow = true;
  sGroup.add(dais);

  // Levitating Aetherium Linking Engine (Giant Gyroscope + Luminous Core)
  const enginePivot = new THREE.Group();
  enginePivot.position.set(0, 3.5, 0);
  sGroup.add(enginePivot);

  const gOuter = createGear(2.5, 0.22, 16, brassMat, 0.72);
  enginePivot.add(gOuter);
  const gMid = new THREE.Mesh(new THREE.TorusGeometry(1.75, 0.14, 12, 32), copperMat);
  enginePivot.add(gMid);
  const gInner = new THREE.Mesh(new THREE.TorusGeometry(1.2, 0.11, 12, 28), brassMat);
  enginePivot.add(gInner);

  const crystalMat = new THREE.MeshStandardMaterial({
    color: 0xfff0b8,
    emissive: 0xffc84a,
    emissiveIntensity: 1.5,
    metalness: 0.15,
    roughness: 0.1,
  });
  const crystal = new THREE.Mesh(new THREE.OctahedronGeometry(0.85, 1), crystalMat);
  enginePivot.add(crystal);

  const engineLight = new THREE.PointLight(0xffcf70, 22, 26, 1.4);
  engineLight.position.set(0, 3.5, 0);
  sGroup.add(engineLight);

  const sanctumSign = new THREE.Mesh(
    new THREE.BoxGeometry(4.8, 1.15, 0.22),
    new THREE.MeshStandardMaterial({ map: createPlaqueTexture('CHRONO-VAULT', 'LINKING ENGINE') })
  );
  sanctumSign.position.set(0, 8.2, 7.6);
  sGroup.add(sanctumSign);

  const activateEngine = () => {
    if (state.awakened) return;
    state.awakened = true;
    audio.playFinaleChord();
    hooks.onAwaken();
  };

  const eHit = new THREE.Mesh(
    new THREE.BoxGeometry(3.6, 4.4, 3.6),
    new THREE.MeshBasicMaterial({ visible: false })
  );
  eHit.position.set(0, 3.0, 0);
  eHit.userData.interactable = {
    id: 'linking-engine',
    label: 'Aetherium Linking Engine',
    hint: 'Awaken the Clockwork Isle',
    highlightTarget: crystal,
    onInteract: activateEngine,
  };
  sGroup.add(eHit);
  interactables.push(eHit);

  return {
    lowerBridge,
    activateEngine,
    update: (t, dt) => {
      // Update Master Pedestal conduit sockets
      for (const s of socketColors) {
        const lit = state.puzzles[s.key];
        socketMats[s.key].emissiveIntensity = lit ? 2.2 : 0.08;
      }

      // Animate Master Lever pull
      const targetLever = state.bridgeLowered ? -0.52 : 0.48;
      mPivot.rotation.x += (targetLever - mPivot.rotation.x) * Math.min(1, dt * 6);

      // Animate Drawbridge smoothly descending to 0 rad horizontal
      const targetAngle = state.bridgeLowered ? 0.0 : 1.32;
      if (Math.abs(bridgeAngle - targetAngle) > 0.002) {
        bridgeAngle += (targetAngle - bridgeAngle) * Math.min(1, dt * 1.4);
        bridgePivot.rotation.x = bridgeAngle;
      }

      // Animate Linking Engine Gyroscope
      const speed = state.awakened ? 3.8 : 0.7;
      gOuter.rotation.z += dt * 0.6 * speed;
      gMid.rotation.x += dt * 1.1 * speed;
      gMid.rotation.y += dt * 0.5 * speed;
      gInner.rotation.y -= dt * 1.4 * speed;
      crystal.rotation.y += dt * 1.6 * speed;
      enginePivot.position.y = 3.5 + Math.sin(t * (state.awakened ? 3.4 : 1.4)) * 0.22;
      crystalMat.emissiveIntensity = state.awakened ? 3.6 + Math.sin(t * 6) * 0.6 : 1.5;
      engineLight.intensity = state.awakened ? 50 : 22;
    },
  };
}
