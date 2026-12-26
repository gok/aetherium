# AGENTS.md — AETHERIUM: The Clockwork Isle

Comprehensive handoff guide for AI coding agents working on **AETHERIUM — The Clockwork Isle**.

## 1. Project Overview

- **What it is:** A *realMyst*-inspired 3D first-person steampunk winter adventure & puzzle game built on a **single shared Rust core**.
- **Stack:** Rust (`edition = 2021`), `wgpu 24.0` (WGSL), `winit 0.30`, `egui 0.31` / `egui-wgpu 0.31`, `glam 0.29`, `bytemuck 1.21`, `ab_glyph 0.2`, `rodio 0.20` (native audio), `web-sys 0.3` / `wasm-bindgen =0.2.130` (web audio, storage, canvas).
- **Targets:**
  - **Native macOS (Apple Metal):** `./run_metal.sh` builds and runs `Aetherium.app/Contents/MacOS/aetherium`.
  - **Web (WASM + WebGPU, WebGL fallback):** `./build_web.sh` emits `pkg/aetherium.js` and `pkg/aetherium_bg.wasm`, loaded by `index.html`.
- **Git & Deployment:**
  - Repository: `https://github.com/gok/aetherium` (`main` branch; prior baseline commit `f339abe`).
  - Live site: `https://aetherium-508.pages.dev/` (Cloudflare Pages **auto-deploys from GitHub `main`**).
  - **Critical:** Prebuilt `pkg/` artifacts **are committed to git** so Cloudflare Pages needs no Rust toolchain. Always re-run `./build_web.sh` and commit updated `pkg/` files whenever Rust or WGSL changes.
  - `legacy-threejs/` is a preserved historical Three.js version; do not modify it unless explicitly asked.
  - `target/` and `Aetherium.app/Contents/MacOS/aetherium` are gitignored.

---

## 2. Build, Test, Verification & Benchmark Commands

Always put Homebrew Rust/tools on `PATH`:

```sh
export PATH="/opt/homebrew/opt/rustup/bin:/opt/homebrew/bin:$PATH"
```

| Purpose | Command | Notes |
| --- | --- | --- |
| Unit tests | `cargo test --lib` | Baseline: **16 passed, 0 failed** (0 compiler warnings) |
| Native release build | `cargo build --release` | Sync manually with `cp target/release/aetherium Aetherium.app/Contents/MacOS/aetherium` |
| Build & launch Metal app | `./run_metal.sh` | Rebuilds release binary, copies into `Aetherium.app`, and runs |
| Realm reachability validator | `./target/release/aetherium --validate-realms` | BFS flood-fill checks every enabled interactable is reachable from spawn across all `RealmId::ALL` |
| Metal smoke test (validation) | `MTL_DEBUG_LAYER=1 METAL_DEVICE_WRAPPER_TYPE=1 ./target/release/aetherium --smoke-test` | Verifies 0 Metal API validation errors, draw count, and non-blank varied pixels across **both** realms |
| Headless GPU benchmark | `./target/release/aetherium --bench` | Reports `ms/frame`, `FPS`, and per-pass draw counts at `1920x1080` and `2560x1520` for **both** realms |
| Web WASM + bindings build | `./build_web.sh` | Runs `wasm32-unknown-unknown --release --lib` + `wasm-bindgen --target web --no-typescript` into `pkg/` |
| Local web preview | `python3 -m http.server 8123` | Serve repo root and open `http://localhost:8123/` |

### Current Verified Baseline (Multi-Realm Engine Split + Daily Mode + Solaris Sun-Atoll, Apple M1)
- `cargo test --lib`: **16/16 passed**, 0 warnings (includes `daily_seed_and_share_card_are_deterministic` and `all_realms_pass_bfs_reachability_and_build_frame`).
- Native release & WASM builds: **0 compiler warnings** (the pre-existing transitive `block v0.1.6` future-incompat notice from `wgpu`/`winit` is harmless and unrelated).
- Realm validation (`--validate-realms`):
  - `Clockwork Isle`: `reachable_cells=3379 | interactables=64 | draws=2076`
  - `Solaris Sun-Atoll`: `reachable_cells=3824 | interactables=55 | draws=287`
- Smoke test (`--smoke-test`):
  - `METAL_SMOKE_OK: Clockwork Isle | Apple M1 (Metal) | 2070 draws | 256x256 px | nonzero=65536/65536 varied=true`
  - `METAL_SMOKE_OK: Solaris Sun-Atoll | Apple M1 (Metal) | 287 draws | 256x256 px | nonzero=65536/65536 varied=true`
- Benchmark (`--bench`):
  - `Clockwork Isle` `1920x1080`: `14.18 ms/frame` (**70.5 FPS**) — `draws total=2076 shadow=804 opaque=795 trans=53 steam=213`
  - `Clockwork Isle` `2560x1520`: `16.31 ms/frame` (**61.3 FPS**) — `draws total=2076 shadow=804 opaque=781 trans=52 steam=210`
  - `Solaris Sun-Atoll` `1920x1080`: `10.21 ms/frame` (**98.0 FPS**) — `draws total=287 shadow=124 opaque=149 trans=3 steam=0`
  - `Solaris Sun-Atoll` `2560x1520`: `10.86 ms/frame` (**92.1 FPS**) — `draws total=287 shadow=124 opaque=149 trans=3 steam=0`
- WASM bundle size: `pkg/aetherium.js` `142K`, `pkg/aetherium_bg.wasm` `8.3M`.

### Quality Bar Before Committing
1. Maintain **0 compiler warnings** on **both** native (`cargo test --lib`, `cargo build --release`) and WASM (`./build_web.sh`).
2. Keep Metal validation smoke test (`--smoke-test`) at **0 validation errors**.
3. Check `--bench` after rendering/scene changes; keep total draws well below `MAX_DRAWS` (4096) and 1080p performance near or above **60 FPS** on Apple M1.
4. Sync `Aetherium.app/Contents/MacOS/aetherium` after native release builds.
5. Note on sandboxed agent environments: `cargo test`, `cargo build`, `./build_web.sh`, and `git commit` run sandboxed; Metal GPU execution (`--smoke-test`, `--bench`) and `git push origin main` typically require network/GPU access outside the sandbox.

---

## 3. Repository & Module Map

Total source size: ~17,951 lines across 11 Rust modules and 11 WGSL shaders.

### Rust Modules (`src/`)
| File | Responsibility |
| --- | --- |
| `src/main.rs` | CLI dispatch: `--smoke-test`, `--bench`, `--validate-realms`, or `aetherium::run_native()` |
| `src/realm.rs` | Shared multi-realm contract: `RealmId`, `BiomeAtmosphere` (6 shader biome vectors), `RealmMapSpec`, `Realm` trait, and BFS `validate_realm_reachability` |
| `src/daily.rs` | Zero-crate UTC calendar math (`days_from_civil` / `civil_from_days`), `DailyChallenge` seed/rotation (`#001` = `2026-12-26`), `DailyStats` streak persistence (`aetherium_daily_v1`), and Wordle-style `format_share_card` |
| `src/realms/mod.rs` | Realm factory (`create_realm`) + automated BFS reachability & `build_frame` test across `RealmId::ALL` |
| `src/realms/clockwork_isle.rs` | `ClockworkIsleRealm` wrapping `WorldScene` & `world.rs` |
| `src/realms/solaris_atoll.rs` | `SolarisAtollRealm` — sunlit desert sandstone & turquoise-lagoon archipelago (Moorish arches, domes, Golden Sun Obelisk, 14 swaying palms, Solar Mirror Lighthouse, all 5 core puzzles + bonus relics/prisms) |
| `src/lib.rs` | `winit` `ApplicationHandler`, `GpuContext`, `Realm` orchestration + dynamic terrain/ocean mesh swap (`sync_realm_meshes`), input/mouse-look/touch/gamepad/zoom/photo-mode/Daguerreotype handling, `handle_action`, `tick()`, egui pass, save/load + daily stats, `--validate-realms`, `--smoke-test`, `--bench` |
| `src/gamepad.rs` | Zero-crate cross-platform gamepad support: direct Apple `GameController.framework` Objective-C binding on macOS + W3C HTML5 Gamepad API via `web-sys` on WASM (`trigger_rumble` via `vibrationActuator.playEffect("dual-rumble")`) |
| `src/state.rs` | `GameState`, `ActiveModal` (incl. `Settings`), `JournalTab` (incl. `Gallery`), `WeatherMode`, `RideState`, `Snowball`, `Daguerreotype`, `UserSettings`, `InteractAction`, deterministic seeded RNG, puzzle generators, `JOURNAL_PAGES` (8 entries), `CYLINDER_META`, `ORGAN_TIMBRES`, `LIGHTHOUSE_TINTS`, `RELIC_META`, `YULE_COLORS`/`YULE_PATTERNS`, Owl hints, `to_save_string` / `from_save_string` |
| `src/world.rs` | Single source of truth for terrain elevation (`get_terrain_height`, incl. SE Sea-Cave Grotto shelf & stair), collision/bounds (`is_walkable`), `SurfaceKind` (`Wood`, `IronGrate`, `SnowStone`), `get_region_name`, and core unit tests |
| `src/player.rs` | First-person `PlayerController` (movement, sprint, head bob, `shake_offset`, virtual thumbstick `touch_move`, `gamepad_move`/`gamepad_sprint`, `zoom_held`, ray-AABB picking/hover filtering `!item.enabled`) |
| `src/scene.rs` | `WorldScene`: obstacle/wall/interactable registration, `cableway_gondola_pos`, `skiff_cruise_pose`, dynamic label updates (`update_labels`), animations (`step_animations`), and full per-frame draw emission (`build_frame`) including Weather-Machine, Yule Train, Pneumatic Tube, Grotto, snowballs/splash, and wax cylinders |
| `src/renderer.rs` | `wgpu` rendering engine: pipeline creation, texture/mesh management (`MeshId::COUNT = 34`), instanced object storage buffer (`MAX_DRAWS = 4096`), multi-pass `encode_scene`/`render_scene` (shadow, depth/opaque, sky, water+translucent+lightning, half-res volumetric steam, half-res SSAO+bilateral blur, 2-octave bloom+FXAA+ACES/AgX composite) |
| `src/geometry.rs` | Procedural meshes: box, plane, cylinders, spheres, tori, gears (`Gear16`, `Gear12`), terrain, ocean grid (radial density warped), catenary cables, boulders, sea stacks, barrels, **14-whorl 3-level branching spruce trees** with 3 needle LODs, spiral light garlands, and 750-flake `Snowfield` |
| `src/textures.rs` | Procedural tileable PBR albedo + normal/cavity textures (`TexId::COUNT = 51`), mipmap + alpha-coverage mipmap builders, and dynamic canvas renderers using `ab_glyph`: Foundry pressure gauges, valve/pipe plaques, astrolabe readout, Chronometer analog dial, beacon seal medallions, vault seal glyphs, and brass signage plaques |
| `src/audio.rs` | Zero-asset procedural audio synthesis (`SAMPLE_RATE = 44100`): surface footsteps, mechanical/weather/camera/ride/snowball SFX, 14+ polyphonic carols/tunes (`MusicBox`, `PipeOrgan`, `TubularBells` + 3-tap hall reverb), free-play organ notes, and **3 seamless looping ambient beds** (`wind_surf`, `clockwork`, 16s exploration nocturne `bgm_sink`/`bgm_gain` with auto-ducking) |
| `src/ui.rs` | `egui` Victorian brass/mahogany UI: Title overlay (Continue/New Expedition), responsive desktop/mobile HUD, brass compass ribbon, shutter flash, ride status pill, Storm Lantern, Brass Monocle zoom bezel, Photo Mode + Daguerreotype snap hint, Journal (Map + Pages I–VIII + **Gallery**), Spyglass, Harbor Semaphore Telegraph, **Instrument Settings (`O`)**, Help, Victory |

### WGSL Shaders (`src/shaders/`)
| File | Lines | Purpose |
| --- | ---: | --- |
| `world.wgsl` | 803 | Primary PBR (Cook-Torrance GGX + multi-scattering + Poisson PCF shadow + sky IBL + 20 point lights), triplanar mapping, terrain slope/snow/caustics, unlit signage, volumetric light cones, parallax 14m steam grate shafts, camera-wrapped falling snowfield, and tree light-bulb strings |
| `water.wgsl` | 400 | 6-wave trochoidal Gerstner ocean, Beer-Lambert depth absorption, subsurface scattering, shallow caustics, analytical sky/cloud/reactive-aurora mirror, GGX sun/moon glints, 20 point light reflections, **live sweeping Lighthouse dual-beam reflection**, and shoreline/crest foam |
| `foliage.wgsl` | 372 | Swaying spruce boughs with alpha-cutout fronds, subsurface backlighting, snow caps, and Solstice light-show bounce |
| `needle_hair.wgsl` | 329 | High-density swaying 3D pine needle strands with directional hair specular and Solstice glow |
| `steam.wgsl` | 296 | Half-res depth-softened double-domain-warped volumetric steam puffs/jets with Beer-Lambert + Henyey-Greenstein Mie scattering |
| `sky.wgsl` | 247 | Twilight-to-dawn gradient sky, Milky Way ribbon, **reactive Yule aurora** (shifts palette to match active Solstice pattern), shooting stars, crisp crescent moon, 2-layer pinpoint stars, cirrus & 5-octave cumulus clouds |
| `post.wgsl` | 181 | Bright pass, separable Gaussian blur, steam blit, 5-tap HDR-safe FXAA, subtle CA, SSAO application, 2-octave bloom + anamorphic flare + sun god-rays, AgX-inspired highlight desaturation, ACES tonemap, split-tone, vignette, film grain |
| `ssao.wgsl` | 132 | Half-res SSAO + separable depth-aware bilateral blur |
| `lightning.wgsl` | 93 | Additive fractal plasma lightning ribbons between the North Chasm Tesla coils |
| `shadow.wgsl` | 68 | Directional shadow pass (supports `tree_sway` vertex offset when `params.w < -0.5`) |
| `shadow_foliage.wgsl` | 82 | Alpha-cutout shadow pass for swaying spruce fronds |

### Other Directories
- `index.html`: Responsive viewport / iOS Safari guards, loading overlay, ES module loader for `./pkg/aetherium.js`.
- `assets/`: App icons (`favicon.png`, `icon-256.png`, etc.).
- `Aetherium.app/`: macOS app bundle wrapper (executable inside is gitignored and refreshed by `./run_metal.sh`).
- `pkg/`: Prebuilt WASM web bundle (committed for Cloudflare Pages).

---

## 4. World Layout, Puzzles & Bonus Quests

Coordinate system: right-handed `Y`-up, `yaw = 0` faces **North (`-Z`)**, `+X` is **East**, `+Z` is **South**.

### Plateaus & Landmarks
| Region | Center `(x, z)` | Elevation `y` | Key Features |
| --- | --- | ---: | --- |
| Arrival Pier | `(0, 22..38)` | `1.6` | Spawn `(0, 35)`, Page I lectern, Harbor Semaphore Telegraph, Cargo Crane, Donkey Winch + **Harbor Steam Whistle**, Clockwork Snowman `(5.2, 20.6)`, Snowball pile `(2.6, 20.6)`, **Steam Skiff mooring bell** `(-2.85, 31.5)`, Wax Cylinder #0 |
| Lighthouse Trestle & Terrace | `(14.2, 27.5)` | `1.6→2.6` | Walkable east pier opening (`z=26..29`), **Page VII**, **Fresnel Lens Console** (4 colors), swinging **Bronze Harbor Bell**, Relic #0, Wax Cylinder #3 |
| Tidepool Sea-Cave Grotto | `(20.8, 35.8)` | `0.95` | SE descending basalt stair from Lighthouse (`(16.6, 30.8) → (19.4, 34.0)`), **Page VIII**, Sunken Brass Music Box, turquoise crystals |
| Central Clockwork Plaza | `(0, 0)` | `4.0` | Grand Orrery Spire, 4 Conduit Beacons + Seal medallions, **Grand Chronometer** `(6.8, 8.8)`, **Brass Phonograph** `(5.8, -2.0)` + Cylinder Rack, **Grand Yule Tree** `(-8.4, -2.4)` + **Clockwork Yule Train** + Clara's Keepsake Box, **Weather-Machine** `(-9.2, -6.2)`, **Pneumatic Mail Station** `(9.4, -5.8)`, **Brass Clockwork Owl** `(-4.2, 10.6)`, **Brass Sky Mortar** `(3.8, 10.6)`, 4 parallax steam grates, Walking-Beam Engine, Master Ignition Lever `(0, -12.6)`, twin Tesla coils |
| Boiler Foundry | `(-32, 4)` | `4.0` | 4 iron valves, 3 analog gauges, bleed lever, Page III lectern (for Conservatory!), molten copper trough, Relic #1, Wax Cylinder #1 |
| Resonance Conservatory | `(32, 4)` | `4.0` | 4 brass organ pipes, acoustic rings, organ lever, **Organ Timbre Stop** `(31.4, -0.4)`, Page II lectern (for Foundry!), Relic #2 |
| Celestial Observatory | `(-22, -22)` | `6.5` | 3-ring astrolabe, rotating dome & telescope, **Aerial Cableway** West boarding `(-14.8, -18.8)`, Page V lectern (for Chronometer/Vault!), Relic #3 |
| Artificer's Lookout | `(20, -20)` | `5.5` | Gazebo, **Brass Spyglass** (shows live randomized astrolabe bearings), **Aerial Cableway** East boarding `(15.6, -18.4)`, Page IV lectern (for Observatory!), Relic #4, Wax Cylinder #2 |
| Chrono-Vault Sanctum | `(0, -42)` | `4.0` | Gated by drawbridge (`z=-14..-32`); 4 Vault Resonators sealing the **Aetherium Linking Engine** |

### Puzzle Design (Randomized Per Seed)
All puzzles are generated deterministically by `GameState::with_seed(seed)` and verified uniquely solvable in `world::tests::randomized_puzzles_are_uniquely_solvable_and_varied`. **Clues are intentionally cross-pollinated away from their machines** with poetic *Myst*-style wording:
1. **Boiler Foundry (Amber conduit):** 4 valves affect chambers Alpha/Beta/Gamma; balance all 3 to `foundry_target` (`5`, `6`, or `7`). Clue in **Page II** (Conservatory).
2. **Resonance Conservatory (Emerald conduit):** Match 4 organ pipe pitches (`C3, D3, E3, G3, C4`). Clue in **Page III** (Foundry) + **Brass Phonograph** (Central Plaza).
3. **Celestial Observatory (Sapphire conduit):** Rotate 3 concentric astrolabe rings to 8 compass bearings. Clue in **Page IV** + **Brass Spyglass** (Lookout).
4. **Grand Chronometer (Violet conduit):** Match hour (`1..=12`), quarter (`00/15/30/45`), and moon tide (`NEW/WAX/FULL/WANE`). Hour/minute shown on **Harbor Semaphore Telegraph** (Arrival Pier); tide clue in **Page V** (Observatory).
   - **Important:** `render_chronometer_dial_rgba` maps hour `1..=12` using `hour % 12` (so `12` points straight up to `XII`, `1` to `I`, `2` to `II`). A prior off-by-one bug (`saturating_sub(1)`) was fixed in `74c0cc4` and is guarded by `textures::tests::chronometer_hour_hand_points_to_exact_hour`.
5. **Chrono-Vault Seals (Sanctum):** Lower drawbridge after all 4 conduits burn; read the Roman numeral medallions (`I–IV`) on the 4 Plaza Orrery beacons to order the 4 Vault Resonators and unseal the Linking Engine.
6. **The Whispering Pines (Bonus Yule Puzzle):** 4 coastal sentinel evergreen trees blink distinct pulse counts (`1..4`) in target jewel colors (`YULE_COLORS`). Match the 4 Glass Prisms around the Grand Clockwork Yule Tree to unlock **Clara's Keepsake Box** (**Page VI**) and toggle **5 island-wide Solstice Light Show patterns** (which also shift the northern sky & ocean aurora!).
7. **Five Lost Clockwork Relics (Bonus Collector Quest):** 5 gilded gears hidden at the outer corners (`RELIC_META`). Each found relic orbits the Grand Orrery and emits a harmonic ripple ring; finding all 5 arms the **Brass Sky Mortar** to launch Solstice fireworks (and awards the `Master Artificer` badge on Victory).

### Controls
- Move / Sprint: `WASD` or Arrow keys / `Shift` (mobile: left virtual brass thumbstick; gamepad: Left Stick / `RT`/`LB`/`L3`).
- Look: Click canvas for pointer lock, or drag on touch (mobile; gamepad: Right Stick). `Esc` / `B` frees cursor / closes modal / disembarks rides / exits photo mode.
- Interact: Left-click or `E` (mobile: tap object or hover tooltip; gamepad: `A`).
- Snowball Toss: `G` (gamepad: `RB`) — bonks Snowman hat, rings Harbor Bell, wakes Owl, splashes ocean!
- Free-Play Pipe Organ: `1–5` keys near Conservatory (or once solved); toggle timbre stop at the organ.
- Storm Lantern: `F` or top-right HUD button (gamepad: `X`).
- Brass Monocle Optical Zoom: Hold Right-Click or toggle `Z` (gamepad: `LT`).
- Scenic Photo Mode & Daguerreotype Camera: `P` to enter/exit, `Space` (or gamepad `A`/`X`) to snap plate into **Journal → Gallery**.
- Journal & Live Map / Gallery: `J` (gamepad: `Y`/`Start`, `LB`/`RB`/D-Pad tabs) · Settings: `O` · Help: `H` · Mute Audio: `M`.

---

## 5. Rendering Pipeline, Shader Invariants & GPU Budgets

### Multi-Pass Pipeline (`src/renderer.rs`)
1. **Shadow Pass** (`1536×1536`, `Depth32Float`) — `shadow.wgsl` + `shadow_foliage.wgsl`.
2. **Opaque & Sky Pass** (HDR target + full-res `Depth32Float`) — `world.wgsl`, `foliage.wgsl`, `needle_hair.wgsl`, then Early-Z `sky.wgsl`.
3. **Water, Translucent & Lightning Pass** (read-only depth lets `water.wgsl` compute pixel-accurate depth absorption & shoreline foam) — `water.wgsl`, translucent `world.wgsl` runs, `lightning.wgsl`.
4. **Half-Res Volumetric Steam Pass** — `steam.wgsl` → additive/alpha blit via `post.wgsl::fs_steam_blit`.
5. **Half-Res SSAO + Bilateral Blur** — `ssao.wgsl`.
6. **Bloom & Composite Pass** — bright pass, 2-octave Gaussian blur, FXAA, CA, SSAO, sun rays, AgX rolloff, ACES tonemap, split-tone, vignette, film grain (`post.wgsl`).
7. **egui Overlay Pass** — renders directly on top of the surface texture (`LoadOp::Load`).

### `FrameUniform` Side-Channels & Biome Atmosphere (Do NOT Change Struct Layout Casually!)
`FrameUniform` is mirrored identically across Rust and **all 9 WGSL shaders** defining it:
- `params`: `(time, dawn_blend, fog_density, exposure)`
- `sky_color.w`: `yule_aurora_mode` (`0.0` = classic aurora; `1.0..=5.0` = active Solstice pattern + 1)
- `fog_color.w`: `aurora_boost` (`0.0..=1.0`, scales northern aurora intensity in `sky.wgsl` and `water.wgsl`)
- `sun_dir.w`: `snow_intensity` (scales snowfall wind drift, fall speed, and flake size in `world.wgsl`)
- `ground_color.w`: `wave_chop` (scales Gerstner wave height in `water.wgsl`)
- `biome_sky_top`: `(zenith.rgb, star_density)` (`0` = day, `1` = twilight, `2` = space)
- `biome_sky_mid`: `(mid_sky.rgb, cloud_cover)`
- `biome_sky_hor`: `(horizon.rgb, aurora_enabled)` (`0` = off, `1` = on)
- `biome_water_deep`: `(deep_water.rgb, snow_cover)` (`0` = snow-free, `1` = winter snow blanket & roof caps)
- `biome_water_shallow`: `(shallow_water.rgb, wet_shore)` (`0` = dry, `1` = glossy wet tide-line & puddles)
- `biome_terrain_rock`: `(cliff_rock_tint.rgb, sand_tint_mix)` (`0` = winter turf, `1` = striated sandstone & desert sand)

### `ObjectUniform.params.w` Shader Dispatch Flags (`src/renderer.rs`)
| Flag | `DrawCmd` Helper | Behavior |
| ---: | --- | --- |
| `-1.0` | `.tree_sway()` | Applies synchronized wind sway in `world.wgsl` and `shadow.wgsl` |
| `0.0` | default | Standard PBR |
| `1.0` | `.unlit()` | Emissive/unlit signage & glowing cores (no shadow cast) |
| `2.0` | `.terrain()` | Slope rock cliffs, turf, snow blanket, wet shoreline, shallow caustics |
| `3.0` | `.triplanar()` | World-space triplanar mapping (used on round walls, boulders, sea stacks) |
| `4.0` | `.volumetric()` | Soft translucent volumetric light cones (lighthouse, dawn column, star topper) |
| `5.0` | `DrawCmd::steam(...)` | Routed to dedicated half-res `steam.wgsl` pass |
| `6.0` | `.lightning()` | Routed to standalone additive `lightning.wgsl` pass |
| `7.0` | `.vent_shaft(hw, phase)` | Analytic 14m parallax boiler pit beneath floor grates |
| `8.0` | `DrawCmd::snowfield(...)` | Camera-wrapped 750-flake 3D falling snowfield (1 draw call) |
| `9.0` | `.light_string(phase)` | Procedural twinkling Christmas bulb strings swaying with trees |
| `10.0` | `.foliage()` | Routed to `foliage.wgsl` + `shadow_foliage.wgsl` |
| `11.0` | `.needle_hair()` | Routed to `needle_hair.wgsl` (3-tier distance LOD) |

### 20 Point Light Slots (`src/scene.rs`)
`wgpu` shaders loop over exactly `20` point lights (`pl_pos_range[20]`, `pl_col_int[20]`). **Slot `12` is read explicitly by `water.wgsl` for the live-tinted sweeping Lighthouse reflection — keep slot `12` as the Harbor Lighthouse!**
- `0..2`: Arrival Pier south, Arrival Pier north, Harbor Ascent
- `3..6`: Orrery Conduit Beacons (Foundry amber, Conservatory emerald, Observatory sapphire, **Chrono violet**)
- `7`: **Dynamic slot** — handheld Storm Lantern (when `lantern_on`) or Grand Clockwork Yule Tree Solstice light
- `8..9`: West & East Causeway Arches
- `10..11`: Boiler Foundry furnace & manifold spill
- `12`: **Harbor Lighthouse Fresnel Beacon** (tinted by `LIGHTHOUSE_TINTS`, flares on Harbor Whistle; mirrored in `water.wgsl`)
- `13..14`: Conservatory dome & interior
- `15..16`: Observatory dome & Lookout Gazebo
- `17`: Master Ignition pedestal & Tesla electric cyan flash
- `18`: Sanctum Linking Engine
- `19`: North Chasm Drawbridge

### Hard Shader Rules
- **NEVER add `discard;` to `src/shaders/world.wgsl` or `src/shaders/needle_hair.wgsl`** (breaks early-Z / causes severe tile-GPU perf regressions or WebGPU uniformity issues; `discard;` belongs only in `steam.wgsl`, `foliage.wgsl`, and `shadow_foliage.wgsl`).
- **Maintain strict WGSL uniform control flow** for texture derivatives (`textureSampleGrad` / `textureSampleLevel` inside branches where needed).
- When adding a new `TexId`, update **all three places**: the enum variant, `TexId::COUNT`, `TexId::all()`, and `generate_texture_set`.
- When adding a new `MeshId`, update `MeshId::COUNT` and mesh upload in `src/renderer.rs`.
- Keep tiny ornaments, baubles, and spark particles marked `.no_shadow()` so the shadow pass stays fast.

---

## 6. Audio & Cross-Platform Persistence

### Audio (`src/audio.rs`)
- Native uses `rodio 0.20` (`OutputStream`, detached `Sink` for SFX, dedicated `music_sink` for carols, infinite looping `wind_sink` and `mech_sink`).
- WASM uses `web_sys::AudioContext` unlocked on the **first user click/touch** (critical for iOS Safari!). Always call `web_sys::AudioScheduledSourceNode::stop(&src)` instead of deprecated `src.stop()` to avoid WASM warnings.
- Spatial ambient beds smoothly crossfade every frame via `AudioEngine::update_ambient(player_pos, conduits_lit, awakened, blizzard, dt, settings)` (with auto-ducking while carols play).
- All carols and SFX have automated finiteness/clipping/duration unit tests in `audio::tests`.

### Save / Load (`src/state.rs`, `src/lib.rs`)
- Format: simple versioned `key=value\n` text (`v=1`, `seed`, bitmasks `solved`/`pages`/`relics`/`valves`, dial arrays, `yule_pat`, `lh_tint`, `elapsed`). Zero extra crates.
- Storage key/path:
  - WASM: `window.localStorage` key `"aetherium_save_v1"`.
  - Native: `$HOME/.aetherium_save_v1`.
- Never let save/load I/O panic — always ignore errors gracefully and return `Option<GameState>` (`None` on missing/corrupt data).
- Inside `App::tick()` while `self.gpu.as_mut()` is borrowed, call the free helper `save_state_to_storage(&self.state)` rather than `self.save_progress()` to avoid Rust borrow conflicts.

---

## 7. iOS Safari, Input & Responsive UI Gotchas

- **Never call `document.exitPointerLock()` unconditionally on iOS Safari** — it throws an uncaught `TypeError` and freezes modals. Always guard with `wasm_supports_pointer_lock()` in `src/lib.rs`.
- **DPR 3.0 iPhones:** `src/lib.rs` clamps the WebGPU/WebGL backing buffer to protect mobile GPU memory; always keep `wasm_viewport_size()`, forced `raw_input.screen_rect`, and `effective_ppp` aligned so egui hitboxes match the rendered canvas 1:1.
- **Modal cursor transitions:** Opening any modal releases pointer lock; closing restores it only on non-touch devices when appropriate (`sync_modal_transition_inner`). Always preserve `suppress_next_egui_release` so closing a modal never triggers an accidental world click.
- **Small screens / touch:** Keep modal close buttons at least `72×32` pt, wrap modal content in `ScrollArea`, and keep the brass compass ribbon below the mobile top HUD when `sw < 960.0`.
- **Perspective near plane:** Kept at `0.06` (not `0.15`) so walking up close to consoles/props doesn't clip faces.

---

## 8. Common Pitfalls & Lessons Learned

1. **Duplicate/unsealed wall collisions:** Every visual railing or curved pavilion wall needs matching `WallSegment` entries in `WorldScene::build_obstacles()` — verify openings and walls in `world::tests::railings_block_walking_through_while_entrances_stay_open` and `lighthouse_and_relics_are_walkable_and_reachable`.
2. **CPU/GPU tree wind sync:** If you adjust `tree_wind_world` in `world.wgsl`, mirror the exact same constants in `tree_wind_world_cpu` in `src/scene.rs` so star toppers and ornaments stay locked to swaying spruce tips.
3. **Float fallback warnings in `egui::Stroke::new`:** Always suffix literals (`1.5_f32`, `3.0_f32`, etc.) to avoid `float_literal_f32_fallback` warnings.
4. **MetalFX was evaluated and removed:** Do not re-add `wgpu` `STORAGE_BINDING` directly onto `Bgra8Unorm` textures (Metal/wgpu validation panic).
5. **Reusing `src/textures.rs` `plaque()` helper:** Its signature is `plaque(width, height, title, subtitle)` (using the brass/mahogany default palette).
6. **Water shader cost:** Adding heavy noise loops or per-pixel branches in `water.wgsl` noticeably impacts Apple M1 frame time (going from `13.80 ms` to `16.79 ms` at 1080p after adding reactive aurora mirror + lighthouse reflection). Profile with `--bench` before/after shader edits.
7. **Always inspect `git status -s` before committing:** Make sure only intended source files and rebuilt `pkg/` artifacts are staged.

---

## 9. Suggested Next Steps (Roadmap Ideas)

- **Further Water / Renderer Tuning (target 75+ FPS @ 1080p):** Continue trimming far-distance point-light loops in `water.wgsl` (currently **66.2 FPS** @ 1080p after real-branch LOD skips) and consider early-skipping ocean fragments occluded by terrain.
- **Mobile Touch Enhancements:** Optional dedicated on-screen Zoom / Lantern / Photo / Snowball pills for iOS Safari users who lack keyboard keys.
- **Screenshot / Automated Visual Regression Check:** Add an optional `--capture <path.png>` CLI mode reusing the headless Metal renderer in `src/lib.rs` so agents can inspect real rendered screenshots directly without opening a GUI window.
- **True GPU Daguerreotype Captures:** Read back actual framebuffer thumbnails into the Journal Gallery instead of procedural vector vignettes.
- **Reset-Save Confirmation Dialog:** Add an inline confirmation prompt before wiping progress on New Expedition / Reset Defaults.
