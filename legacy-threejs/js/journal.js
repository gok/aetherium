export const JOURNAL_PAGES = [
  {
    id: 0,
    numeral: 'I',
    title: 'Arrival on the Clockwork Isle',
    location: 'Arrival Pier — South Shore',
    prose: [
      'Whoever reads these notes: welcome to Aetherium, crown jewel of the Guild of Artificers. For three centuries the Linking Engine inside the North Sanctum bridged distant worlds, powered by three copper conduits radiating from the Central Orrery Spire.',
      'Before I departed, a great storm threw the island’s mechanisms out of harmony. To lower the North Chasm drawbridge, you must restore all three conduits:',
      'West — The Boiler Foundry (Amber Steam Conduit). East — The Resonance Conservatory (Emerald Harmonic Conduit). North-West — The Celestial Observatory (Sapphire Conduit).',
    ],
    diagram: `
      <svg viewBox="0 0 220 200">
        <rect width="220" height="200" rx="8" fill="#1e2a36"/>
        <path d="M110 22 L110 176 M34 100 L186 100" stroke="#7a6239" stroke-width="1.5" stroke-dasharray="4 4"/>
        <circle cx="110" cy="100" r="24" fill="#3a2815" stroke="#e5b865" stroke-width="2.5"/>
        <text x="110" y="104" text-anchor="middle" fill="#f2d68d" font-size="9" font-family="Georgia">ORRERY</text>
        <circle cx="110" cy="36" r="18" fill="#3d3018" stroke="#ffe085" stroke-width="2"/>
        <text x="110" y="39" text-anchor="middle" fill="#ffe8a3" font-size="8" font-family="Georgia">SANCTUM</text>
        <circle cx="42" cy="100" r="18" fill="#3f2718" stroke="#f5a623" stroke-width="2"/>
        <text x="42" y="103" text-anchor="middle" fill="#ffd280" font-size="7.5" font-family="Georgia">STEAM</text>
        <circle cx="178" cy="100" r="18" fill="#17382e" stroke="#3be0a4" stroke-width="2"/>
        <text x="178" y="103" text-anchor="middle" fill="#9cf5d2" font-size="7" font-family="Georgia">ORGAN</text>
        <circle cx="62" cy="52" r="15" fill="#182b47" stroke="#5cb3ff" stroke-width="2"/>
        <text x="62" y="55" text-anchor="middle" fill="#a8d6ff" font-size="6.5" font-family="Georgia">STARS</text>
        <circle cx="158" cy="52" r="13" fill="#2d261a" stroke="#cbb07c" stroke-width="1.5"/>
        <text x="158" y="55" text-anchor="middle" fill="#e6cfa0" font-size="6" font-family="Georgia">LOOK</text>
        <rect x="98" y="152" width="24" height="28" fill="#4a311d" stroke="#c89b44" stroke-width="1.5"/>
        <text x="110" y="169" text-anchor="middle" fill="#f2d68d" font-size="7" font-family="Georgia">PIER</text>
      </svg>`,
  },
  {
    id: 1,
    numeral: 'II',
    title: 'Law of the Six-Bar Equilibrium',
    location: 'Boiler Foundry — West Plateau',
    prose: [
      'Our great brass manifold distributes pressurized steam to three chambers: Alpha (α), Beta (β), and Gamma (γ). Each chamber ruptures above 7 bar and stalls below 6. Only exact harmony at 6 bar — Alpha 6, Beta 6, Gamma 6 — awakens the Amber Conduit.',
      'Each handwheel feeds coupled pipes: Valve I (+3α, +2β), Valve II (+2α, +3β, +2γ), Valve III (+1α, +3β, +3γ), and Valve IV (+2α, +1β, +3γ).',
      'Artificer’s Note: Leave the Cross-Feed (Valve II) sealed shut, and let the other three carry the full flow.',
    ],
    diagram: `
      <svg viewBox="0 0 220 190">
        <rect width="220" height="190" rx="8" fill="#26180f" stroke="#a67930" stroke-width="2"/>
        <text x="110" y="26" text-anchor="middle" fill="#f2d389" font-size="11" font-family="Georgia">MANIFOLD MATRIX</text>
        <g font-family="monospace" font-size="10" fill="#e9d9b4">
          <text x="20" y="56">VALVE</text><text x="86" y="56" fill="#ffbe66">α</text><text x="122" y="56" fill="#ffbe66">β</text><text x="158" y="56" fill="#ffbe66">γ</text><text x="182" y="56">SET</text>
          <line x1="16" y1="64" x2="204" y2="64" stroke="#8a642c"/>
          <text x="20" y="86">I   Main</text><text x="84" y="86">+3</text><text x="120" y="86">+2</text><text x="156" y="86">+0</text><text x="180" y="86" fill="#49e69a">ON</text>
          <text x="20" y="108">II  Cross</text><text x="84" y="108">+2</text><text x="120" y="108">+3</text><text x="156" y="108">+2</text><text x="178" y="108" fill="#ff786b">OFF</text>
          <text x="20" y="130">III Cond.</text><text x="84" y="130">+1</text><text x="120" y="130">+3</text><text x="156" y="130">+3</text><text x="180" y="130" fill="#49e69a">ON</text>
          <text x="20" y="152">IV  Byp.</text><text x="84" y="152">+2</text><text x="120" y="152">+1</text><text x="156" y="152">+3</text><text x="180" y="152" fill="#49e69a">ON</text>
          <line x1="16" y1="162" x2="204" y2="162" stroke="#d9aa52"/>
          <text x="20" y="179" fill="#49e69a">TOTAL:</text><text x="86" y="179" fill="#49e69a">6</text><text x="122" y="179" fill="#49e69a">6</text><text x="158" y="179" fill="#49e69a">6</text>
        </g>
      </svg>`,
  },
  {
    id: 2,
    numeral: 'III',
    title: 'The Aetherial Chord',
    location: 'Resonance Conservatory — East Plateau',
    prose: [
      'Sound is merely clockwork in the air. The Conservatory’s four monumental brass organ pipes awaken the Emerald Conduit only when tuned to the Guild’s sacred four-note cadence.',
      'Listen to the Brass Phonograph beside the console, or read the tuning ledger inscribed below: Pipe I at C3, Pipe II at G3, Pipe III at E3, and Pipe IV at C4.',
      'Once all four stops are set, pull the Sound the Organ lever to send the harmonic surge down the eastern causeway.',
    ],
    diagram: `
      <svg viewBox="0 0 220 185">
        <rect width="220" height="185" rx="8" fill="#132620" stroke="#3be0a4" stroke-width="2"/>
        <text x="110" y="25" text-anchor="middle" fill="#a8ffe0" font-size="11" font-family="Georgia">AETHERIAL CHORD</text>
        <g stroke="#e3b659" stroke-width="2">
          <rect x="36" y="48" width="24" height="92" rx="4" fill="#c99a42"/>
          <rect x="80" y="68" width="24" height="72" rx="4" fill="#c99a42"/>
          <rect x="124" y="60" width="24" height="80" rx="4" fill="#c99a42"/>
          <rect x="168" y="84" width="24" height="56" rx="4" fill="#c99a42"/>
        </g>
        <g font-family="monospace" font-size="11" text-anchor="middle" fill="#fff2d0">
          <text x="48" y="160">I: C3</text>
          <text x="92" y="160">II: G3</text>
          <text x="136" y="160">III: E3</text>
          <text x="180" y="160">IV: C4</text>
        </g>
        <text x="110" y="176" text-anchor="middle" fill="#63e8b7" font-size="8.5" font-family="Georgia">Order: Root → Fifth → Third → Octave</text>
      </svg>`,
  },
  {
    id: 3,
    numeral: 'IV',
    title: 'The Conjunction of Aetherium',
    location: 'Artificer’s Lookout — NE Terrace',
    prose: [
      'From this high gazebo above the sea mist, the three celestial wanderers line up over the Observatory dome at twilight. I calibrated the Brass Spyglass to preserve their true bearings for future keepers.',
      'When turning the Observatory Astrolabe wheels, set the Outer Solar Ring (Ruby) to EAST (90°), the Middle Lunar Ring (Sapphire) to NORTH (0°), and the Inner Aether Ring (Emerald) to SOUTH-WEST (225°).',
      'Then pull the Align Lenses lever to catch the starlight beam and ignite the final Sapphire Conduit.',
    ],
    diagram: `
      <svg viewBox="0 0 220 190">
        <rect width="220" height="190" rx="8" fill="#101c30" stroke="#5cb3ff" stroke-width="2"/>
        <circle cx="110" cy="96" r="66" fill="none" stroke="#c89b44" stroke-width="2.5"/>
        <circle cx="110" cy="96" r="48" fill="none" stroke="#5cb3ff" stroke-width="2"/>
        <circle cx="110" cy="96" r="30" fill="none" stroke="#3be0a4" stroke-width="2"/>
        <text x="110" y="24" text-anchor="middle" fill="#e6cf98" font-size="10" font-family="monospace">N (0°)</text>
        <text x="192" y="100" text-anchor="middle" fill="#ff9e85" font-size="10" font-family="monospace">E (90°)</text>
        <text x="110" y="176" text-anchor="middle" fill="#9fb0c9" font-size="9" font-family="monospace">S</text>
        <text x="28" y="100" text-anchor="middle" fill="#9fb0c9" font-size="9" font-family="monospace">W</text>
        <circle cx="176" cy="96" r="7" fill="#ff5f45" stroke="#fff" stroke-width="1"/>
        <text x="155" y="84" text-anchor="middle" fill="#ff9e85" font-size="8" font-family="Georgia">SOLAR</text>
        <circle cx="110" cy="48" r="7" fill="#5cb3ff" stroke="#fff" stroke-width="1"/>
        <text x="110" y="64" text-anchor="middle" fill="#9bd0ff" font-size="8" font-family="Georgia">LUNAR</text>
        <circle cx="88" cy="117" r="7" fill="#3be0a4" stroke="#fff" stroke-width="1"/>
        <text x="58" y="146" text-anchor="middle" fill="#70f5c4" font-size="8" font-family="Georgia">AETHER SW</text>
      </svg>`,
  },
];

export function renderIslandMapSVG(state, playerPos, playerYaw) {
  // World bounds mapped to SVG (x in [-48, 48], z in [-56, 44])
  const toX = (x) => ((x + 48) / 96) * 320;
  const toY = (z) => ((z + 56) / 100) * 330;

  const px = toX(playerPos.x);
  const py = toY(playerPos.z);
  // Facing direction in Three.js with yaw 0 facing -Z (north / up on map)
  const fx = -Math.sin(playerYaw);
  const fz = -Math.cos(playerYaw);
  const angleDeg = (Math.atan2(fz, fx) * 180) / Math.PI + 90;

  const fLit = state.puzzles.foundry;
  const cLit = state.puzzles.conservatory;
  const oLit = state.puzzles.observatory;
  const bLit = state.bridgeLowered;

  return `
  <svg viewBox="0 0 320 330" xmlns="http://www.w3.org/2000/svg">
    <defs>
      <radialGradient id="seaGrad" cx="50%" cy="50%" r="70%">
        <stop offset="0%" stop-color="#263f57"/>
        <stop offset="100%" stop-color="#111d29"/>
      </radialGradient>
    </defs>
    <rect width="320" height="330" fill="url(#seaGrad)"/>
    <!-- Compass grid -->
    <g stroke="rgba(220,190,120,0.12)" stroke-width="1">
      <line x1="160" y1="0" x2="160" y2="330"/>
      <line x1="0" y1="165" x2="320" y2="165"/>
      <circle cx="160" cy="185" r="120" fill="none"/>
    </g>

    <!-- Landmasses -->
    <g fill="#5b6347" stroke="#b99c68" stroke-width="1.5">
      <!-- Pier -->
      <rect x="${toX(-4)}" y="${toY(22)}" width="${toX(4) - toX(-4)}" height="${toY(38) - toY(22)}" fill="#6e4a2b"/>
      <!-- South ramp -->
      <rect x="${toX(-3.5)}" y="${toY(11)}" width="${toX(3.5) - toX(-3.5)}" height="${toY(22) - toY(11)}" fill="#7f7665"/>
      <!-- West causeway -->
      <rect x="${toX(-24)}" y="${toY(-1)}" width="${toX(-10) - toX(-24)}" height="${toY(7) - toY(-1)}" fill="#7f7665"/>
      <!-- East causeway -->
      <rect x="${toX(10)}" y="${toY(-1)}" width="${toX(24) - toX(10)}" height="${toY(7) - toY(-1)}" fill="#7f7665"/>
      <!-- NW ramp -->
      <line x1="${toX(-7)}" y1="${toY(-7)}" x2="${toX(-17)}" y2="${toY(-17)}" stroke="#7f7665" stroke-width="20"/>
      <!-- NE ramp -->
      <line x1="${toX(7)}" y1="${toY(-7)}" x2="${toX(16)}" y2="${toY(-16)}" stroke="#7f7665" stroke-width="18"/>
      <!-- Drawbridge -->
      <rect x="${toX(-3.2)}" y="${toY(-34)}" width="${toX(3.2) - toX(-3.2)}" height="${toY(-13) - toY(-34)}"
        fill="${bLit ? '#c89b44' : 'rgba(20,30,40,0.4)'}" stroke="${bLit ? '#ffe6a3' : '#7a6239'}"
        stroke-dasharray="${bLit ? 'none' : '4 3'}"/>
      <!-- Plateaus -->
      <circle cx="${toX(0)}" cy="${toY(0)}" r="45"/>
      <circle cx="${toX(-32)}" cy="${toY(4)}" r="36"/>
      <circle cx="${toX(32)}" cy="${toY(4)}" r="36"/>
      <circle cx="${toX(-22)}" cy="${toY(-22)}" r="33"/>
      <circle cx="${toX(20)}" cy="${toY(-20)}" r="28"/>
      <circle cx="${toX(0)}" cy="${toY(-42)}" r="34"/>
    </g>

    <!-- Power conduits -->
    <line x1="${toX(-32)}" y1="${toY(4)}" x2="${toX(0)}" y2="${toY(0)}" stroke="${fLit ? '#ffb84d' : '#523b26'}" stroke-width="${fLit ? 4 : 2}"/>
    <line x1="${toX(32)}" y1="${toY(4)}" x2="${toX(0)}" y2="${toY(0)}" stroke="${cLit ? '#3be0a4' : '#2e4a40'}" stroke-width="${cLit ? 4 : 2}"/>
    <line x1="${toX(-22)}" y1="${toY(-22)}" x2="${toX(0)}" y2="${toY(0)}" stroke="${oLit ? '#5cb3ff' : '#2e4054'}" stroke-width="${oLit ? 4 : 2}"/>

    <!-- Landmark icons -->
    <g font-family="Georgia, serif" font-size="8.5" text-anchor="middle" fill="#f6e5bf">
      <circle cx="${toX(0)}" cy="${toY(0)}" r="9" fill="#3a2815" stroke="#e4b767" stroke-width="2"/>
      <text x="${toX(0)}" y="${toY(0) + 20}">Central Plaza</text>

      <circle cx="${toX(-32)}" cy="${toY(4)}" r="8" fill="${fLit ? '#ffb84d' : '#593218'}" stroke="#fff2cf" stroke-width="1.5"/>
      <text x="${toX(-32)}" y="${toY(4) - 13}">Foundry</text>

      <circle cx="${toX(32)}" cy="${toY(4)}" r="8" fill="${cLit ? '#3be0a4' : '#1b473a'}" stroke="#fff2cf" stroke-width="1.5"/>
      <text x="${toX(32)}" y="${toY(4) - 13}">Conservatory</text>

      <circle cx="${toX(-22)}" cy="${toY(-22)}" r="8" fill="${oLit ? '#5cb3ff' : '#1d375c'}" stroke="#fff2cf" stroke-width="1.5"/>
      <text x="${toX(-22)}" y="${toY(-22) - 13}">Observatory</text>

      <circle cx="${toX(20)}" cy="${toY(-20)}" r="6" fill="#a88b58" stroke="#fff2cf" stroke-width="1.2"/>
      <text x="${toX(20)}" y="${toY(-20) - 11}">Lookout</text>

      <circle cx="${toX(0)}" cy="${toY(-42)}" r="8" fill="${bLit ? '#ffe285' : '#4a3d24'}" stroke="#fff2cf" stroke-width="1.5"/>
      <text x="${toX(0)}" y="${toY(-42) - 12}">Sanctum</text>

      <text x="${toX(0)}" y="${toY(34)}" font-size="8">Arrival Pier</text>
    </g>

    <!-- North arrow -->
    <text x="298" y="22" fill="#f0cf85" font-size="11" font-family="Georgia" font-weight="bold">N ↑</text>

    <!-- Live Player Marker -->
    <g transform="translate(${px}, ${py}) rotate(${angleDeg})">
      <polygon points="0,-8 5,6 0,3 -5,6" fill="#ff4757" stroke="#fff" stroke-width="1.2"/>
    </g>
  </svg>`;
}
