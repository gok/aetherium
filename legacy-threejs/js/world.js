import * as THREE from 'three';
import { createPlaqueTexture } from './textures.js';

const obstacles = [];

export function clearObstacles() {
  obstacles.length = 0;
}

export function registerObstacle(x, z, radius) {
  obstacles.push({ x, z, radius });
}

// Helper: distance from point (x, z) to line segment (ax, az) -> (bx, bz)
function segmentProjection(x, z, ax, az, bx, bz) {
  const dx = bx - ax;
  const dz = bz - az;
  const lenSq = dx * dx + dz * dz || 1;
  const t = Math.max(0, Math.min(1, ((x - ax) * dx + (z - az) * dz) / lenSq));
  const px = ax + t * dx;
  const pz = az + t * dz;
  return { t, dist: Math.hypot(x - px, z - pz) };
}

// Authoritative terrain elevation — single source of truth for world & player
export function getTerrainHeight(x, z, state = null) {
  // Default ocean floor
  let h = -3.6;

  const smoothPlateau = (cx, cz, r, edge, height) => {
    const d = Math.hypot(x - cx, z - cz);
    if (d <= r) return height;
    if (d >= r + edge) return -3.6;
    const t = 1 - (d - r) / edge;
    const s = t * t * (3 - 2 * t);
    return -3.6 + (height + 3.6) * s;
  };

  // Central Clockwork Plaza
  h = Math.max(h, smoothPlateau(0, 0, 13.5, 4.5, 4.0));

  // Boiler Foundry Plateau (West)
  h = Math.max(h, smoothPlateau(-32, 4, 11.2, 4.8, 4.0));

  // Resonance Conservatory Plateau (East)
  h = Math.max(h, smoothPlateau(32, 4, 11.2, 4.8, 4.0));

  // Celestial Observatory Plateau (North-West)
  h = Math.max(h, smoothPlateau(-22, -22, 10.2, 5.2, 6.5));

  // Artificer's Lookout Terrace (North-East)
  h = Math.max(h, smoothPlateau(20, -20, 9.0, 4.8, 5.5));

  // North Sanctum Islet
  h = Math.max(h, smoothPlateau(0, -42, 10.8, 5.0, 4.0));

  // West Causeway
  if (x >= -24 && x <= -10 && z >= -1.2 && z <= 7.2) {
    h = Math.max(h, 4.0);
  }
  // East Causeway
  if (x >= 10 && x <= 24 && z >= -1.2 && z <= 7.2) {
    h = Math.max(h, 4.0);
  }

  // South Ramp (Arrival Pier z=22 y=1.6 -> Plaza z=12 y=4.0)
  if (x >= -3.8 && x <= 3.8 && z >= 11.0 && z <= 22.4) {
    const t = Math.max(0, Math.min(1, (22.0 - z) / 10.0));
    h = Math.max(h, 1.6 + t * 2.4);
  }

  // Arrival Pier (flat wooden deck)
  if (x >= -4.2 && x <= 4.2 && z >= 21.8 && z <= 38.2) {
    h = Math.max(h, 1.6);
  }

  // North-West diagonal ramp: (-9,-9) y=4.0 -> (-16,-16) y=6.5
  const nw = segmentProjection(x, z, -8.5, -8.5, -16.5, -16.5);
  if (nw.dist <= 3.5) {
    h = Math.max(h, 4.0 + nw.t * 2.5);
  }

  // North-East diagonal ramp: (9,-9) y=4.0 -> (15,-15) y=5.5
  const ne = segmentProjection(x, z, 8.5, -8.5, 15.2, -15.2);
  if (ne.dist <= 3.2) {
    h = Math.max(h, 4.0 + ne.t * 1.5);
  }

  // Carve North Chasm cleanly between plaza & sanctum so water is visible
  if (x > -8.5 && x < 8.5 && z < -14.2 && z > -32.2) {
    if (state && state.bridgeLowered && Math.abs(x) <= 3.4) {
      return 4.1;
    }
    const edgeX = Math.min(8.5 - Math.abs(x), 3.0) / 3.0;
    const edgeZ = Math.min(Math.abs(z - -14.2), Math.abs(z - -32.2), 2.5) / 2.5;
    const carve = Math.max(0, Math.min(1, Math.min(edgeX, edgeZ)));
    h = h * (1 - carve) + -3.2 * carve;
  }

  if (state && state.bridgeLowered && Math.abs(x) <= 3.4 && z <= -13.2 && z >= -34.0) {
    h = Math.max(h, 4.1);
  }

  return h;
}

// Strict walkable envelope check for smooth player collision
export function isWalkable(x, z, state) {
  // Check circular/rectangular obstacle colliders first
  for (let i = 0; i < obstacles.length; i++) {
    const o = obstacles[i];
    if (Math.hypot(x - o.x, z - o.z) < o.radius) {
      return false;
    }
  }

  // Arrival pier
  if (Math.abs(x) <= 3.6 && z >= 21.8 && z <= 37.4) return true;
  // South ramp
  if (Math.abs(x) <= 3.4 && z >= 11.5 && z <= 22.4) return true;
  // Central Clockwork Plaza
  if (Math.hypot(x, z) <= 13.4) return true;
  // West causeway & Foundry plateau
  if (x >= -25.0 && x <= -9.5 && z >= -0.6 && z <= 6.6) return true;
  if (Math.hypot(x + 32, z - 4) <= 10.6) return true;
  // East causeway & Conservatory plateau
  if (x >= 9.5 && x <= 25.0 && z >= -0.6 && z <= 6.6) return true;
  if (Math.hypot(x - 32, z - 4) <= 10.6) return true;
  // NW ramp & Observatory plateau
  if (segmentProjection(x, z, -8.5, -8.5, -16.5, -16.5).dist <= 2.9) return true;
  if (Math.hypot(x + 22, z + 22) <= 9.6) return true;
  // NE ramp & Lookout terrace
  if (segmentProjection(x, z, 8.5, -8.5, 15.2, -15.2).dist <= 2.7) return true;
  if (Math.hypot(x - 20, z + 20) <= 8.5) return true;
  // Drawbridge (only when lowered)
  if (state.bridgeLowered && Math.abs(x) <= 2.9 && z <= -12.5 && z >= -34.2) return true;
  // North Sanctum Islet
  if (Math.hypot(x, z + 42) <= 10.2) return true;

  return false;
}

export function getRegionName(x, z) {
  if (z > 22) return 'Arrival Pier';
  if (z > 12 && Math.abs(x) < 5) return 'Harbor Ascent';
  if (Math.hypot(x + 32, z - 4) < 12) return 'Boiler Foundry';
  if (x < -11 && x > -23 && z > -2 && z < 8) return 'West Steam Causeway';
  if (Math.hypot(x - 32, z - 4) < 12) return 'Resonance Conservatory';
  if (x > 11 && x < 23 && z > -2 && z < 8) return 'East Harmonic Causeway';
  if (Math.hypot(x + 22, z + 22) < 11.5) return 'Celestial Observatory';
  if (Math.hypot(x - 20, z + 20) < 10.5) return "Artificer's Lookout";
  if (z < -31) return 'Chrono-Vault Sanctum';
  if (z < -13.5 && Math.abs(x) < 4) return 'Sanctum Drawbridge';
  return 'Central Clockwork Plaza';
}

// Reusable procedural toothed brass gear builder
export function createGear(radius, thickness, teeth, mat, innerHoleRatio = 0.42) {
  const shape = new THREE.Shape();
  const outer = radius;
  const inner = radius * 0.86;
  const step = (Math.PI * 2) / teeth;

  for (let i = 0; i < teeth; i++) {
    const a0 = i * step;
    const a1 = a0 + step * 0.22;
    const a2 = a0 + step * 0.5;
    const a3 = a0 + step * 0.72;
    if (i === 0) shape.moveTo(Math.cos(a0) * inner, Math.sin(a0) * inner);
    else shape.lineTo(Math.cos(a0) * inner, Math.sin(a0) * inner);
    shape.lineTo(Math.cos(a1) * outer, Math.sin(a1) * outer);
    shape.lineTo(Math.cos(a2) * outer, Math.sin(a2) * outer);
    shape.lineTo(Math.cos(a3) * inner, Math.sin(a3) * inner);
  }
  shape.closePath();

  const hole = new THREE.Path();
  const hr = radius * innerHoleRatio;
  hole.absarc(0, 0, hr, 0, Math.PI * 2, true);
  shape.holes.push(hole);

  const geo = new THREE.ExtrudeGeometry(shape, {
    depth: thickness,
    bevelEnabled: true,
    bevelThickness: thickness * 0.14,
    bevelSize: radius * 0.015,
    bevelSegments: 2,
  });
  geo.center();
  const group = new THREE.Group();
  const mesh = new THREE.Mesh(geo, mat);
  mesh.castShadow = true;
  mesh.receiveShadow = true;
  group.add(mesh);

  // Add inner hub & spokes
  const spokeCount = Math.min(6, Math.max(4, Math.floor(teeth / 3)));
  for (let i = 0; i < spokeCount; i++) {
    const sGeo = new THREE.BoxGeometry(radius * innerHoleRatio * 2.05, radius * 0.09, thickness * 0.75);
    const spoke = new THREE.Mesh(sGeo, mat);
    spoke.rotation.z = (i * Math.PI) / spokeCount;
    group.add(spoke);
  }
  const hub = new THREE.Mesh(new THREE.CylinderGeometry(radius * 0.14, radius * 0.14, thickness * 1.35, 16), mat);
  hub.rotation.x = Math.PI / 2;
  group.add(hub);
  return group;
}

// Reusable Victorian gas streetlamp
function addGasLamp(parent, x, z, brassMat, ironMat, glassMat, state, withLight = true) {
  const y = getTerrainHeight(x, z, state);
  const g = new THREE.Group();
  g.position.set(x, y, z);

  const base = new THREE.Mesh(new THREE.CylinderGeometry(0.18, 0.28, 0.4, 8), ironMat);
  base.position.y = 0.2;
  base.castShadow = true;
  g.add(base);

  const pole = new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.09, 3.2, 8), ironMat);
  pole.position.y = 1.9;
  pole.castShadow = true;
  g.add(pole);

  const collar = new THREE.Mesh(new THREE.CylinderGeometry(0.16, 0.12, 0.18, 8), brassMat);
  collar.position.y = 3.5;
  g.add(collar);

  const globe = new THREE.Mesh(new THREE.OctahedronGeometry(0.24, 1), glassMat);
  globe.position.y = 3.82;
  g.add(globe);

  const cap = new THREE.Mesh(new THREE.ConeGeometry(0.28, 0.28, 6), brassMat);
  cap.position.y = 4.15;
  g.add(cap);

  if (withLight) {
    const pt = new THREE.PointLight(0xffbe68, 9, 14, 1.8);
    pt.position.set(0, 3.85, 0);
    g.add(pt);
  }
  parent.add(g);
  registerObstacle(x, z, 0.42);
}

// Reusable journal lectern builder
export function addJournalLectern(scene, interactables, textures, state, { x, z, rotY = 0, pageId, title }) {
  const y = getTerrainHeight(x, z, state);
  const g = new THREE.Group();
  g.position.set(x, y, z);
  g.rotation.y = rotY;

  const brassMat = new THREE.MeshStandardMaterial({ map: textures.brass, metalness: 0.78, roughness: 0.3 });
  const woodMat = new THREE.MeshStandardMaterial({ map: textures.wood, roughness: 0.75 });
  const glowMat = new THREE.MeshStandardMaterial({
    color: 0xf6e6bd,
    emissive: 0xffc966,
    emissiveIntensity: 0.48,
    roughness: 0.85,
  });

  const ped = new THREE.Mesh(new THREE.CylinderGeometry(0.12, 0.26, 1.05, 8), brassMat);
  ped.position.y = 0.52;
  ped.castShadow = true;
  g.add(ped);

  const board = new THREE.Mesh(new THREE.BoxGeometry(0.68, 0.06, 0.52), woodMat);
  board.position.set(0, 1.12, 0);
  board.rotation.x = 0.42;
  board.castShadow = true;
  g.add(board);

  const sheet = new THREE.Mesh(new THREE.BoxGeometry(0.5, 0.02, 0.38), glowMat);
  sheet.position.set(0, 1.17, 0);
  sheet.rotation.x = 0.42;
  g.add(sheet);

  // Subtle floating beacon diamond to catch player's eye
  const marker = new THREE.Mesh(
    new THREE.OctahedronGeometry(0.08, 0),
    new THREE.MeshBasicMaterial({ color: 0xffe28a })
  );
  marker.position.set(0, 1.58, 0);
  g.add(marker);

  // Generous invisible hitbox
  const hit = new THREE.Mesh(
    new THREE.BoxGeometry(0.95, 1.35, 0.95),
    new THREE.MeshBasicMaterial({ visible: false })
  );
  hit.position.y = 1.0;
  hit.userData.interactable = {
    id: `journal-page-${pageId}`,
    label: `Journal Page — ${title}`,
    hint: 'Read & collect page',
    highlightTarget: sheet,
    onInteract: () => {
      if (state.onCollectPage) state.onCollectPage(pageId, marker);
    },
  };
  g.add(hit);
  interactables.push(hit);

  scene.add(g);
  registerObstacle(x, z, 0.5);
  return { group: g, marker, sheet };
}

export function buildWorld(scene, textures, interactables, state) {
  clearObstacles();

  const worldRefs = {
    gears: [],
    skiff: null,
    oceanGeo: null,
    oceanBaseY: null,
    skyMat: null,
    sunLight: null,
    hemiLight: null,
    beacons: {},
    conduits: { foundry: [], conservatory: [], observatory: [] },
    steamParticles: null,
    steamSeeds: [],
    moteParticles: null,
    moteBase: [],
    journalMarkers: [],
  };

  // --- Atmospheric Sky Dome (Twilight Golden Hour -> Auroral Dawn on Victory) ---
  const skyGeo = new THREE.SphereGeometry(190, 32, 24);
  const skyMat = new THREE.ShaderMaterial({
    side: THREE.BackSide,
    depthWrite: false,
    uniforms: {
      uTopColor: { value: new THREE.Color(0x0f1c33) },
      uMidColor: { value: new THREE.Color(0x314665) },
      uHorizonColor: { value: new THREE.Color(0xd18a52) },
      uDawn: { value: 0.0 },
      uTime: { value: 0.0 },
    },
    vertexShader: `
      varying vec3 vWorldPos;
      void main() {
        vec4 wp = modelMatrix * vec4(position, 1.0);
        vWorldPos = wp.xyz;
        gl_Position = projectionMatrix * viewMatrix * wp;
      }
    `,
    fragmentShader: `
      uniform vec3 uTopColor;
      uniform vec3 uMidColor;
      uniform vec3 uHorizonColor;
      uniform float uDawn;
      uniform float uTime;
      varying vec3 vWorldPos;
      float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123); }
      void main() {
        vec3 dir = normalize(vWorldPos);
        float h = clamp(dir.y, 0.0, 1.0);
        vec3 top = mix(uTopColor, vec3(0.18, 0.36, 0.62), uDawn);
        vec3 mid = mix(uMidColor, vec3(0.68, 0.48, 0.44), uDawn);
        vec3 hor = mix(uHorizonColor, vec3(1.0, 0.84, 0.52), uDawn);
        vec3 col = mix(hor, mid, smoothstep(0.0, 0.28, h));
        col = mix(col, top, smoothstep(0.24, 0.82, h));

        // Subtle stars in upper twilight sky
        if (h > 0.16) {
          vec2 uv = floor(dir.xz / (h + 0.25) * 140.0);
          float s = hash(uv);
          if (s > 0.9945) {
            float twinkle = 0.65 + 0.35 * sin(uTime * 2.5 + s * 200.0);
            col += vec3(1.0, 0.95, 0.84) * smoothstep(0.16, 0.55, h) * twinkle * (1.0 - uDawn * 0.7);
          }
        }
        // Setting sun glow disk to the West-North-West
        vec3 sunDir = normalize(vec3(-0.75, mix(0.14, 0.38, uDawn), -0.35));
        float sunAmt = max(dot(dir, sunDir), 0.0);
        col += vec3(1.0, 0.72, 0.38) * pow(sunAmt, 16.0) * 0.45;
        col += vec3(1.0, 0.95, 0.82) * pow(sunAmt, 220.0) * 1.1;
        gl_FragColor = vec4(col, 1.0);
      }
    `,
  });
  scene.add(new THREE.Mesh(skyGeo, skyMat));
  worldRefs.skyMat = skyMat;

  scene.fog = new THREE.FogExp2(0x283446, 0.0095);

  // --- Lighting ---
  const hemiLight = new THREE.HemisphereLight(0x88aadd, 0x4d3826, 0.85);
  scene.add(hemiLight);
  worldRefs.hemiLight = hemiLight;

  const sunLight = new THREE.DirectionalLight(0xffcf94, 2.2);
  sunLight.position.set(-48, 34, -22);
  sunLight.castShadow = true;
  sunLight.shadow.mapSize.set(2048, 2048);
  sunLight.shadow.camera.near = 5;
  sunLight.shadow.camera.far = 160;
  sunLight.shadow.camera.left = -58;
  sunLight.shadow.camera.right = 58;
  sunLight.shadow.camera.top = 58;
  sunLight.shadow.camera.bottom = -58;
  sunLight.shadow.bias = -0.0005;
  scene.add(sunLight);
  worldRefs.sunLight = sunLight;

  // Gentle rim bounce from East
  const rimLight = new THREE.DirectionalLight(0x6d93c4, 0.55);
  rimLight.position.set(45, 22, 35);
  scene.add(rimLight);

  // --- Shared Materials ---
  const brassMat = new THREE.MeshStandardMaterial({ map: textures.brass, metalness: 0.8, roughness: 0.28 });
  const copperMat = new THREE.MeshStandardMaterial({ map: textures.copper, metalness: 0.55, roughness: 0.45 });
  const ironMat = new THREE.MeshStandardMaterial({ map: textures.iron, metalness: 0.72, roughness: 0.42 });
  const stoneMat = new THREE.MeshStandardMaterial({ map: textures.stone, roughness: 0.82 });
  const cobbleMat = new THREE.MeshStandardMaterial({ map: textures.cobble, roughness: 0.85 });
  const woodMat = new THREE.MeshStandardMaterial({ map: textures.wood, roughness: 0.78 });
  const lampGlassMat = new THREE.MeshStandardMaterial({
    color: 0xffe4ad,
    emissive: 0xffa838,
    emissiveIntensity: 1.5,
    roughness: 0.2,
  });

  // --- Displaced Island Terrain Mesh ---
  const tGeo = new THREE.PlaneGeometry(140, 140, 140, 140);
  tGeo.rotateX(-Math.PI / 2);
  const posAttr = tGeo.attributes.position;
  for (let i = 0; i < posAttr.count; i++) {
    const vx = posAttr.getX(i);
    const vz = posAttr.getZ(i);
    posAttr.setY(i, getTerrainHeight(vx, vz, null));
  }
  tGeo.computeVertexNormals();
  const terrainMat = new THREE.MeshStandardMaterial({
    map: textures.turf,
    roughness: 0.92,
    metalness: 0.05,
  });
  const terrain = new THREE.Mesh(tGeo, terrainMat);
  terrain.receiveShadow = true;
  scene.add(terrain);

  // --- Animated Twilight Ocean ---
  const oceanGeo = new THREE.PlaneGeometry(340, 340, 48, 48);
  oceanGeo.rotateX(-Math.PI / 2);
  const oPos = oceanGeo.attributes.position;
  const oceanBaseY = new Float32Array(oPos.count);
  for (let i = 0; i < oPos.count; i++) oceanBaseY[i] = oPos.getY(i);
  const oceanMat = new THREE.MeshStandardMaterial({
    color: 0x163247,
    metalness: 0.55,
    roughness: 0.22,
    transparent: true,
    opacity: 0.9,
  });
  const ocean = new THREE.Mesh(oceanGeo, oceanMat);
  ocean.position.y = 0.0;
  ocean.receiveShadow = true;
  scene.add(ocean);
  worldRefs.oceanGeo = oceanGeo;
  worldRefs.oceanBaseY = oceanBaseY;

  // --- Paved Architectural Surfaces (aligned to getTerrainHeight) ---
  // Central Plaza Cobble Deck
  const plazaDisc = new THREE.Mesh(new THREE.CylinderGeometry(13.6, 14.3, 0.5, 8), cobbleMat);
  plazaDisc.position.set(0, 3.82, 0);
  plazaDisc.rotation.y = Math.PI / 8;
  plazaDisc.receiveShadow = true;
  scene.add(plazaDisc);

  // Foundry Plateau Deck
  const westDeck = new THREE.Mesh(new THREE.CylinderGeometry(11.1, 11.8, 0.5, 24), cobbleMat);
  westDeck.position.set(-32, 3.82, 4);
  westDeck.receiveShadow = true;
  scene.add(westDeck);

  // Conservatory Plateau Deck
  const eastDeck = new THREE.Mesh(new THREE.CylinderGeometry(11.1, 11.8, 0.5, 24), cobbleMat);
  eastDeck.position.set(32, 3.82, 4);
  eastDeck.receiveShadow = true;
  scene.add(eastDeck);

  // Observatory Plateau Deck
  const nwDeck = new THREE.Mesh(new THREE.CylinderGeometry(10.1, 10.9, 0.6, 24), stoneMat);
  nwDeck.position.set(-22, 6.26, -22);
  nwDeck.receiveShadow = true;
  scene.add(nwDeck);

  // Lookout Terrace Deck
  const neDeck = new THREE.Mesh(new THREE.CylinderGeometry(8.9, 9.6, 0.6, 12), stoneMat);
  neDeck.position.set(20, 5.26, -20);
  neDeck.receiveShadow = true;
  scene.add(neDeck);

  // Sanctum Islet Deck
  const nDeck = new THREE.Mesh(new THREE.CylinderGeometry(10.7, 11.5, 0.6, 16), cobbleMat);
  nDeck.position.set(0, 3.78, -42);
  nDeck.receiveShadow = true;
  scene.add(nDeck);

  // Causeway Stone Decks (West & East)
  const makeCauseway = (x1, z1, x2, z2, y, width) => {
    const len = Math.hypot(x2 - x1, z2 - z1);
    const mesh = new THREE.Mesh(new THREE.BoxGeometry(width, 0.8, len), stoneMat);
    mesh.position.set((x1 + x2) / 2, y - 0.32, (z1 + z2) / 2);
    mesh.rotation.y = Math.atan2(x2 - x1, z2 - z1);
    mesh.receiveShadow = true;
    mesh.castShadow = true;
    scene.add(mesh);
    // Low side brass curb rails
    for (const side of [-1, 1]) {
      const curb = new THREE.Mesh(new THREE.BoxGeometry(0.28, 0.52, len), brassMat);
      curb.position.set(side * (width / 2 - 0.14), 0.55, 0);
      mesh.add(curb);
    }
  };
  makeCauseway(-24, 3.0, -10.5, 3.0, 4.05, 6.8);
  makeCauseway(10.5, 3.0, 24, 3.0, 4.05, 6.8);

  // Sloped Stone Ramps
  const makeRamp = (x1, y1, z1, x2, y2, z2, width) => {
    const horiz = Math.hypot(x2 - x1, z2 - z1);
    const dy = y2 - y1;
    const len = Math.hypot(horiz, dy);
    const mesh = new THREE.Mesh(new THREE.BoxGeometry(width, 0.45, len + 0.6), stoneMat);
    mesh.position.set((x1 + x2) / 2, (y1 + y2) / 2 - 0.16, (z1 + z2) / 2);
    const yaw = Math.atan2(x2 - x1, z2 - z1);
    const pitch = -Math.atan2(dy, horiz);
    mesh.rotation.order = 'YXZ';
    mesh.rotation.y = yaw;
    mesh.rotation.x = pitch;
    mesh.receiveShadow = true;
    mesh.castShadow = true;
    scene.add(mesh);
  };
  makeRamp(0, 1.6, 22.0, 0, 4.05, 11.8, 6.6);
  makeRamp(-8.5, 4.05, -8.5, -16.5, 6.55, -16.5, 5.8);
  makeRamp(8.5, 4.05, -8.5, 15.2, 5.55, -15.2, 5.4);

  // --- Arrival Pier & Steam Skiff ---
  const pierDeck = new THREE.Mesh(new THREE.BoxGeometry(7.6, 0.36, 16.5), woodMat);
  pierDeck.position.set(0, 1.44, 30.0);
  pierDeck.receiveShadow = true;
  pierDeck.castShadow = true;
  scene.add(pierDeck);

  // Pier pilings & bollards
  for (let z = 23; z <= 37; z += 4.6) {
    for (const sx of [-3.4, 3.4]) {
      const piling = new THREE.Mesh(new THREE.CylinderGeometry(0.22, 0.26, 3.8, 10), woodMat);
      piling.position.set(sx, 0.1, z);
      scene.add(piling);
      const bollard = new THREE.Mesh(new THREE.CylinderGeometry(0.16, 0.2, 0.72, 8), ironMat);
      bollard.position.set(sx, 1.98, z);
      scene.add(bollard);
      registerObstacle(sx, z, 0.35);
    }
  }

  // Moored Brass-and-Wood Steam Skiff
  const skiff = new THREE.Group();
  skiff.position.set(-6.4, 0.35, 31.5);
  skiff.rotation.y = 0.22;
  const hull = new THREE.Mesh(new THREE.BoxGeometry(2.1, 0.85, 5.2), woodMat);
  hull.castShadow = true;
  skiff.add(hull);
  const prow = new THREE.Mesh(new THREE.ConeGeometry(1.48, 2.0, 4), brassMat);
  prow.rotation.x = -Math.PI / 2;
  prow.rotation.z = Math.PI / 4;
  prow.position.set(0, 0.05, -3.3);
  skiff.add(prow);
  const stack = new THREE.Mesh(new THREE.CylinderGeometry(0.22, 0.26, 2.2, 12), brassMat);
  stack.position.set(0, 1.3, 0.5);
  skiff.add(stack);
  const cabin = new THREE.Mesh(new THREE.BoxGeometry(1.4, 0.9, 1.8), copperMat);
  cabin.position.set(0, 0.75, 1.1);
  skiff.add(cabin);
  const skiffLamp = new THREE.Mesh(new THREE.SphereGeometry(0.18, 10, 10), lampGlassMat);
  skiffLamp.position.set(0, 1.45, 0.0);
  skiff.add(skiffLamp);
  scene.add(skiff);
  worldRefs.skiff = skiff;

  // Welcome Archway at head of Arrival Pier
  const archGroup = new THREE.Group();
  archGroup.position.set(0, 1.6, 22.2);
  for (const sx of [-3.3, 3.3]) {
    const p = new THREE.Mesh(new THREE.CylinderGeometry(0.24, 0.3, 4.6, 10), ironMat);
    p.position.set(sx, 2.3, 0);
    p.castShadow = true;
    archGroup.add(p);
  }
  const beam = new THREE.Mesh(new THREE.BoxGeometry(7.2, 0.42, 0.46), brassMat);
  beam.position.set(0, 4.5, 0);
  archGroup.add(beam);
  const signTex = createPlaqueTexture('AETHERIUM', 'THE CLOCKWORK ISLE');
  const signMesh = new THREE.Mesh(
    new THREE.BoxGeometry(3.8, 1.15, 0.16),
    new THREE.MeshStandardMaterial({ map: signTex, roughness: 0.45, metalness: 0.3 })
  );
  signMesh.position.set(0, 4.5, 0.22);
  archGroup.add(signMesh);
  scene.add(archGroup);

  // Journal Page I on Arrival Pier
  const j0 = addJournalLectern(scene, interactables, textures, state, {
    x: 2.3,
    z: 29.0,
    rotY: -0.35,
    pageId: 0,
    title: 'Arrival Notes',
  });
  worldRefs.journalMarkers.push(j0.marker);

  // --- Central Clockwork Plaza: Grand Orrery Spire ---
  const spire = new THREE.Group();
  spire.position.set(0, 4.05, 0);
  const pedBase = new THREE.Mesh(new THREE.CylinderGeometry(2.6, 3.2, 1.2, 8), stoneMat);
  pedBase.position.y = 0.6;
  pedBase.castShadow = true;
  pedBase.receiveShadow = true;
  spire.add(pedBase);

  const coreCol = new THREE.Mesh(new THREE.CylinderGeometry(1.1, 1.45, 7.6, 16), copperMat);
  coreCol.position.y = 4.5;
  coreCol.castShadow = true;
  spire.add(coreCol);

  const apexRing = new THREE.Mesh(new THREE.TorusGeometry(2.3, 0.16, 12, 32), brassMat);
  apexRing.position.y = 8.9;
  spire.add(apexRing);
  worldRefs.gears.push({ mesh: apexRing, axis: 'y', speed: 0.45 });

  const apexRing2 = new THREE.Mesh(new THREE.TorusGeometry(1.7, 0.12, 12, 28), brassMat);
  apexRing2.position.y = 8.9;
  spire.add(apexRing2);
  worldRefs.gears.push({ mesh: apexRing2, axis: 'x', speed: -0.6 });

  const apexOrb = new THREE.Mesh(
    new THREE.OctahedronGeometry(0.75, 1),
    new THREE.MeshStandardMaterial({
      color: 0xffe49e,
      emissive: 0xffb84d,
      emissiveIntensity: 0.9,
      metalness: 0.2,
      roughness: 0.15,
    })
  );
  apexOrb.position.y = 8.9;
  spire.add(apexOrb);
  worldRefs.apexOrb = apexOrb;
  worldRefs.gears.push({ mesh: apexOrb, axis: 'y', speed: 0.8 });

  // Interlocking decorative gears around spire
  const g1 = createGear(2.5, 0.28, 16, brassMat);
  g1.position.set(0, 3.6, 1.55);
  spire.add(g1);
  worldRefs.gears.push({ mesh: g1, axis: 'z', speed: 0.35 });

  const g2 = createGear(1.8, 0.24, 12, copperMat);
  g2.position.set(0, 3.6, -1.55);
  spire.add(g2);
  worldRefs.gears.push({ mesh: g2, axis: 'z', speed: -0.46 });

  const g3 = createGear(2.1, 0.25, 14, brassMat);
  g3.position.set(1.55, 5.4, 0);
  g3.rotation.y = Math.PI / 2;
  spire.add(g3);
  worldRefs.gears.push({ mesh: g3, axis: 'z', speed: 0.42 });

  const g4 = createGear(2.1, 0.25, 14, brassMat);
  g4.position.set(-1.55, 5.4, 0);
  g4.rotation.y = Math.PI / 2;
  spire.add(g4);
  worldRefs.gears.push({ mesh: g4, axis: 'z', speed: -0.42 });

  scene.add(spire);
  registerObstacle(0, 0, 3.15);

  // 3 Beacon Crystal Pillars around spire
  const beaconSpecs = [
    { key: 'foundry', x: -3.2, z: 1.5, color: 0xffb84d },
    { key: 'conservatory', x: 3.2, z: 1.5, color: 0x3be0a4 },
    { key: 'observatory', x: -2.0, z: -2.8, color: 0x5cb3ff },
  ];
  for (const b of beaconSpecs) {
    const col = new THREE.Mesh(new THREE.CylinderGeometry(0.32, 0.42, 2.3, 8), ironMat);
    col.position.set(b.x, 5.2, b.z);
    col.castShadow = true;
    scene.add(col);
    const mat = new THREE.MeshStandardMaterial({
      color: b.color,
      emissive: b.color,
      emissiveIntensity: 0.14,
      roughness: 0.2,
      metalness: 0.15,
    });
    const gem = new THREE.Mesh(new THREE.OctahedronGeometry(0.45, 0), mat);
    gem.position.set(b.x, 6.75, b.z);
    scene.add(gem);
    const pt = new THREE.PointLight(b.color, 0, 12, 1.5);
    pt.position.set(b.x, 6.85, b.z);
    scene.add(pt);
    worldRefs.beacons[b.key] = { gem, mat, light: pt, color: b.color };
    registerObstacle(b.x, b.z, 0.55);
  }

  // --- Physical Power Conduits (copper pipes + relay bulbs leading to spire) ---
  const buildConduitLine = (key, points, color) => {
    const curve = new THREE.CatmullRomCurve3(points.map((p) => new THREE.Vector3(p[0], p[1], p[2])));
    const pipeGeo = new THREE.TubeGeometry(curve, 24, 0.16, 8, false);
    const pipeMat = new THREE.MeshStandardMaterial({
      color: 0x8f5634,
      emissive: color,
      emissiveIntensity: 0.03,
      metalness: 0.68,
      roughness: 0.4,
    });
    const pipe = new THREE.Mesh(pipeGeo, pipeMat);
    scene.add(pipe);
    worldRefs.conduits[key].push({ mat: pipeMat, maxEmissive: 0.65 });

    // Glowing relay bulbs along pipe
    for (let t = 0.1; t <= 0.9; t += 0.2) {
      const pt = curve.getPoint(t);
      const bulbMat = new THREE.MeshStandardMaterial({
        color,
        emissive: color,
        emissiveIntensity: 0.08,
        roughness: 0.2,
      });
      const bulb = new THREE.Mesh(new THREE.SphereGeometry(0.22, 10, 10), bulbMat);
      bulb.position.copy(pt).add(new THREE.Vector3(0, 0.22, 0));
      scene.add(bulb);
      worldRefs.conduits[key].push({ mat: bulbMat, maxEmissive: 2.2 });
    }
  };

  buildConduitLine('foundry', [[-28, 4.28, 4], [-18, 4.28, 4], [-10, 4.28, 2.5], [-3.2, 4.45, 1.5]], 0xffb84d);
  buildConduitLine('conservatory', [[28, 4.28, 4], [18, 4.28, 4], [10, 4.28, 2.5], [3.2, 4.45, 1.5]], 0x3be0a4);
  buildConduitLine('observatory', [[-18.8, 6.85, -18.8], [-16.0, 6.72, -16.0], [-12.0, 5.45, -12.0], [-8.8, 4.45, -8.8], [-6.8, 4.3, -6.5], [-2.0, 4.45, -2.8]], 0x5cb3ff);

  // --- Gas Streetlamps along paths & landmarks ---
  const lampCoords = [
    [-3.1, 34, true], [3.1, 34, false],
    [-3.1, 25, false], [3.1, 25, true],
    [-3.4, 13.5, true], [3.4, 13.5, false],
    [-9.5, 5.8, true], [9.5, 5.8, true],
    [-21, 0.1, true], [21, 0.1, true],
    [-12.8, -8.8, true], [11.8, -11.8, true],
    [-3.8, -12.8, true], [3.8, -12.8, true],
    [-5.5, -34.5, true], [5.5, -34.5, true],
  ];
  for (const [lx, lz, hasLight] of lampCoords) {
    addGasLamp(scene, lx, lz, brassMat, ironMat, lampGlassMat, state, hasLight);
  }

  // --- Stylized Distant Steampunk Rock Spires (Atmosphere) ---
  const spireCoords = [
    [-58, -32, 9, 26], [62, -26, 11, 30], [-48, 36, 7, 18], [52, 34, 8, 22], [18, -68, 12, 34], [-26, -66, 10, 28],
  ];
  const rockMat = new THREE.MeshStandardMaterial({ color: 0x3b3d3c, roughness: 0.96 });
  for (const [rx, rz, rad, ht] of spireCoords) {
    const r = new THREE.Mesh(new THREE.ConeGeometry(rad, ht, 7), rockMat);
    r.position.set(rx, ht * 0.35 - 3, rz);
    r.rotation.y = rx * 0.2;
    scene.add(r);
  }

  // --- Particle System: Rising Steam Plumes (Foundry & Vents) ---
  const steamCount = 90;
  const steamPos = new Float32Array(steamCount * 3);
  const steamSeeds = [];
  const ventOrigins = [
    [-35, 13.5, 1.5],
    [-37, 14.0, 6.5],
    [-27, 4.8, 0.5],
    [-6.4, 2.7, 32.0], // moored skiff smokestack
  ];
  for (let i = 0; i < steamCount; i++) {
    const origin = ventOrigins[i % ventOrigins.length];
    steamSeeds.push({
      ox: origin[0],
      oy: origin[1],
      oz: origin[2],
      phase: Math.random(),
      speed: 0.12 + Math.random() * 0.14,
      drift: 0.6 + Math.random() * 1.1,
    });
    steamPos[i * 3] = origin[0];
    steamPos[i * 3 + 1] = origin[1];
    steamPos[i * 3 + 2] = origin[2];
  }
  const steamGeo = new THREE.BufferGeometry();
  steamGeo.setAttribute('position', new THREE.BufferAttribute(steamPos, 3));
  const steamMat = new THREE.PointsMaterial({
    map: textures.steamPuff,
    size: 3.4,
    transparent: true,
    opacity: 0.34,
    depthWrite: false,
    color: 0xe8dfd0,
  });
  const steamParticles = new THREE.Points(steamGeo, steamMat);
  scene.add(steamParticles);
  worldRefs.steamParticles = steamParticles;
  worldRefs.steamSeeds = steamSeeds;

  // --- Particle System: Golden Aether Motes floating over the island ---
  const moteCount = 140;
  const motePos = new Float32Array(moteCount * 3);
  const moteBase = [];
  for (let i = 0; i < moteCount; i++) {
    const mx = (Math.random() - 0.5) * 90;
    const my = 3.5 + Math.random() * 15;
    const mz = (Math.random() - 0.5) * 90 - 6;
    motePos[i * 3] = mx;
    motePos[i * 3 + 1] = my;
    motePos[i * 3 + 2] = mz;
    moteBase.push({ x: mx, y: my, z: mz, phase: Math.random() * Math.PI * 2 });
  }
  const moteGeo = new THREE.BufferGeometry();
  moteGeo.setAttribute('position', new THREE.BufferAttribute(motePos, 3));
  const moteMat = new THREE.PointsMaterial({
    map: textures.steamPuff,
    size: 0.65,
    transparent: true,
    opacity: 0.65,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    color: 0xffd780,
  });
  const moteParticles = new THREE.Points(moteGeo, moteMat);
  scene.add(moteParticles);
  worldRefs.moteParticles = moteParticles;
  worldRefs.moteBase = moteBase;

  return worldRefs;
}

export function updateWorld(refs, t, dt, state) {
  // Rotate interlocking clockwork gears (accelerate dramatically after victory!)
  const mult = state.awakened ? 4.2 : 1.0 + (state.puzzles.foundry ? 0.35 : 0) + (state.puzzles.conservatory ? 0.35 : 0) + (state.puzzles.observatory ? 0.35 : 0);
  for (const g of refs.gears) {
    g.mesh.rotation[g.axis] += g.speed * mult * dt;
  }

  // Bob moored steam skiff
  if (refs.skiff) {
    refs.skiff.position.y = 0.32 + Math.sin(t * 1.3) * 0.14;
    refs.skiff.rotation.z = Math.sin(t * 0.9) * 0.04;
    refs.skiff.rotation.x = Math.cos(t * 1.1) * 0.025;
  }

  // Subtle ocean ripple
  if (refs.oceanGeo) {
    const pos = refs.oceanGeo.attributes.position;
    for (let i = 0; i < pos.count; i++) {
      const ox = pos.getX(i);
      const oz = pos.getZ(i);
      pos.setY(i, Math.sin(ox * 0.06 + t * 1.1) * 0.18 + Math.cos(oz * 0.07 + t * 0.85) * 0.16);
    }
    pos.needsUpdate = true;
  }

  // Sky shader time & dawn awakening transition
  if (refs.skyMat) {
    refs.skyMat.uniforms.uTime.value = t;
    const targetDawn = state.awakened ? 1.0 : 0.0;
    refs.skyMat.uniforms.uDawn.value += (targetDawn - refs.skyMat.uniforms.uDawn.value) * Math.min(1, dt * 0.9);
  }
  if (refs.sunLight && state.awakened) {
    refs.sunLight.intensity += (3.1 - refs.sunLight.intensity) * Math.min(1, dt * 0.8);
  }

  // Bob journal diamond markers
  for (const m of refs.journalMarkers) {
    if (m.visible) {
      m.position.y = 1.56 + Math.sin(t * 2.6) * 0.1;
      m.rotation.y += dt * 1.8;
    }
  }

  // Animate beacons & conduits
  for (const key of ['foundry', 'conservatory', 'observatory']) {
    const lit = state.puzzles[key];
    const b = refs.beacons[key];
    if (b) {
      b.gem.rotation.y += dt * (lit ? 2.4 : 0.5);
      b.gem.position.y = 6.75 + Math.sin(t * (lit ? 3.2 : 1.1)) * 0.1;
      const targetE = lit ? 1.9 : 0.12;
      b.mat.emissiveIntensity += (targetE - b.mat.emissiveIntensity) * Math.min(1, dt * 3);
      b.light.intensity += ((lit ? 14 : 0) - b.light.intensity) * Math.min(1, dt * 3);
    }
    for (const c of refs.conduits[key]) {
      const target = lit ? c.maxEmissive : 0.05;
      c.mat.emissiveIntensity += (target - c.mat.emissiveIntensity) * Math.min(1, dt * 2.5);
    }
  }

  // Rising steam plumes
  if (refs.steamParticles) {
    const pos = refs.steamParticles.geometry.attributes.position;
    for (let i = 0; i < refs.steamSeeds.length; i++) {
      const s = refs.steamSeeds[i];
      const p = (s.phase + t * s.speed) % 1;
      pos.setXYZ(i, s.ox + p * s.drift * 2.2, s.oy + p * 8.5, s.oz + Math.sin(t + i) * p * 0.8);
    }
    pos.needsUpdate = true;
  }

  // Drifting golden aether motes (swirl upward during finale!)
  if (refs.moteParticles) {
    const pos = refs.moteParticles.geometry.attributes.position;
    for (let i = 0; i < refs.moteBase.length; i++) {
      const m = refs.moteBase[i];
      const extraY = state.awakened ? ((t * 3.5 + m.phase * 4) % 18) : Math.sin(t * 0.7 + m.phase) * 0.8;
      pos.setXYZ(i, m.x + Math.sin(t * 0.4 + m.phase) * 0.7, m.y + extraY, m.z + Math.cos(t * 0.35 + m.phase) * 0.7);
    }
    pos.needsUpdate = true;
  }
}
