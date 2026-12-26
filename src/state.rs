#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherMode {
    Twilight = 0,
    Blizzard = 1,
    AuroraSurge = 2,
    GoldenMist = 3,
}

impl WeatherMode {
    pub const ALL: [WeatherMode; 4] = [
        Self::Twilight,
        Self::Blizzard,
        Self::AuroraSurge,
        Self::GoldenMist,
    ];

    pub fn from_idx(i: usize) -> Self {
        Self::ALL[i % 4]
    }

    pub fn next(self) -> Self {
        Self::from_idx((self as usize) + 1)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Twilight => "Starlit Twilight",
            Self::Blizzard => "Winter Blizzard",
            Self::AuroraSurge => "Aurora Surge",
            Self::GoldenMist => "Golden Sunrise Mist",
        }
    }

    pub fn snow_intensity(self) -> f32 {
        match self {
            Self::Twilight => 1.0,
            Self::Blizzard => 2.15,
            Self::AuroraSurge => 0.72,
            Self::GoldenMist => 0.55,
        }
    }

    pub fn wave_chop(self) -> f32 {
        match self {
            Self::Twilight => 1.0,
            Self::Blizzard => 1.55,
            Self::AuroraSurge => 0.85,
            Self::GoldenMist => 0.70,
        }
    }

    pub fn fog_density(self) -> f32 {
        match self {
            Self::Twilight => 0.0076,
            Self::Blizzard => 0.0132,
            Self::AuroraSurge => 0.0068,
            Self::GoldenMist => 0.0108,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RideState {
    Walking,
    Cableway { progress: f32, dir: f32 },
    SkiffCruise { progress: f32 },
}

#[derive(Debug, Clone, Copy)]
pub struct Snowball {
    pub pos: glam::Vec3,
    pub vel: glam::Vec3,
    pub age: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct SnowSplat {
    pub pos: glam::Vec3,
    pub normal: glam::Vec3,
    pub age: f32,
    pub radius: f32,
    pub seed: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct SnowParticle {
    pub pos: glam::Vec3,
    pub vel: glam::Vec3,
    pub age: f32,
    pub life: f32,
    pub size: f32,
}

#[derive(Debug, Clone)]
pub struct Daguerreotype {
    pub title: String,
    pub region: String,
    pub weather: &'static str,
    pub heading_label: &'static str,
    pub time_str: String,
    pub conduits: usize,
    pub seed: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct UserSettings {
    pub look_sens: f32,
    pub invert_y: bool,
    pub master_vol: f32,
    pub music_vol: f32,
    pub ambient_vol: f32,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            look_sens: 1.0,
            invert_y: false,
            master_vol: 0.85,
            music_vol: 0.70,
            ambient_vol: 0.80,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalTab {
    Map,
    Page(usize),
    Gallery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    Journal { tab: JournalTab },
    Spyglass,
    Telegraph,
    Help,
    Settings,
    Victory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractAction {
    CollectPage(usize),
    ToggleValve(usize),
    ResetValves,
    CycleOrganPipe(usize),
    PlayPhonograph,
    TestOrganChord,
    RotateAstrolabe(usize),
    AlignAstrolabe,
    OpenSpyglass,
    InspectTelegraph,
    CycleChronoHour,
    CycleChronoQuarter,
    CycleChronoTide,
    TestChronometer,
    CycleVaultSeal(usize),
    CycleYuleDial(usize),
    InspectYuleBox,
    InteractClockworkOwl,
    SoundHarborWhistle,
    TipSnowmanHat,
    CycleLighthouseTint,
    RingLighthouseBell,
    CollectRelic(usize),
    LaunchSolsticeFireworks,
    CycleWeather,
    BoardCableway(usize),
    BoardSteamSkiff,
    PlayGrottoMusicBox,
    ToggleYuleTrain,
    FirePneumaticTube,
    ThrowSnowball,
    CycleOrganTimbre,
    CollectCylinder(usize),
    CyclePhonographTrack,
    PullMasterIgnition,
    ActivateLinkingEngine,
}

pub const CYLINDER_META: [(&str, &str, [f32; 2]); 4] = [
    ("Clockwork Waltz", "Arrival Pier", [-2.1, 34.4]),
    ("O Holy Night", "Boiler Foundry", [-29.2, 7.2]),
    ("Solstice Lullaby", "Artificer's Lookout", [19.8, -23.8]),
    ("Keeper's Sea Shanty", "Harbor Lighthouse", [15.8, 30.8]),
];

pub const ORGAN_TIMBRES: [&str; 3] = ["Pipe Organ", "Music Box", "Tubular Bells"];

pub const LIGHTHOUSE_TINTS: [(&str, [f32; 3]); 4] = [
    ("Golden Amber", [1.0, 0.80, 0.40]),
    ("Emerald Harbor", [0.18, 0.94, 0.58]),
    ("Sapphire Aether", [0.28, 0.68, 1.0]),
    ("Solstice Crimson", [1.0, 0.24, 0.22]),
];

pub const RELIC_META: [(&str, &str, [f32; 2]); 5] = [
    ("Mariner's Escapement", "Harbor Lighthouse Terrace", [15.4, 24.4]),
    ("Crucible Mainspring", "Boiler Foundry", [-35.2, -2.8]),
    ("Harmonic Pinion", "Resonance Conservatory", [29.0, -0.8]),
    ("Sidereal Balance Wheel", "Celestial Observatory", [-25.8, -26.2]),
    ("Clara's Solstice Star-Gear", "Artificer's Lookout", [22.6, -17.4]),
];

pub const YULE_COLORS: [(&str, [f32; 3], f32); 5] = [
    ("Ruby", [1.00, 0.02, 0.01], 523.25),
    ("Emerald", [0.01, 0.96, 0.08], 587.33),
    ("Amber", [1.00, 0.50, 0.01], 659.25),
    ("Sapphire", [0.02, 0.24, 1.00], 783.99),
    ("Magenta", [0.96, 0.03, 0.66], 880.00),
];

pub const YULE_PATTERNS: [(&str, &str); 5] = [
    ("Solstice Aurora", "upward aurora waves of emerald, gold, and sapphire"),
    ("Jewel Chase", "rapid festive marquee chase racing along every strand"),
    ("Hearth & Holly", "warm ruby, holly emerald, and candlelight gold breathing in unison"),
    ("Starlight Frosted", "icy sapphire, glacial cyan, and silver frost sparkles"),
    ("Clockwork Symphony", "synchronized radial beat flashes sweeping outward from Central Plaza"),
];

pub const VALVE_NAMES: [(&str, &str); 4] = [
    ("I - Main Intake", "I: MAIN"),
    ("II - Cross-Feed", "II: CROSS"),
    ("III - Condenser", "III: COND."),
    ("IV - Bypass", "IV: BYPASS"),
];

pub const ORGAN_NOTES: [(&str, f32, f32); 5] = [
    ("C3", 130.81, 6.2),
    ("D3", 146.83, 5.5),
    ("E3", 164.81, 4.9),
    ("G3", 196.00, 4.3),
    ("C4", 261.63, 3.6),
];

pub const ORGAN_POETIC: [&str; 5] = [
    "the sea's deepest root (first and lowest pipe)",
    "a gentle second step above the tide",
    "the warm sunlit third",
    "the gull's bright fifth",
    "the high octave crown (tallest voice)",
];

pub const COMPASS_LABELS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
pub const COMPASS_POETIC: [(&str, &str); 8] = [
    ("Polar Anchor", "the unchanging northern pole"),
    ("Lookout Ridge", "the northeast ridge above the Lookout"),
    ("Dawn's Horizon", "where every dawn is born"),
    ("Harbor Channel", "the sunlit southeast channel"),
    ("Arrival Harbor", "the warm southern pier"),
    ("Seaward Trade", "the warm sea-winds between South and West"),
    ("Twilight Sea", "where twilight sinks into the western sea"),
    ("Misty Stacks", "the mist-veiled northwest stacks"),
];
pub const ASTROLABE_NAMES: [&str; 3] = ["Outer Solar Ring", "Middle Lunar Ring", "Inner Aether Ring"];

pub const CHRONO_QUARTERS: [&str; 4] = ["00", "15", "30", "45"];
pub const CHRONO_TIDES: [(&str, &str); 4] = [
    ("NEW", "the New Moon's dark ebb tide"),
    ("WAX", "the Waxing Crescent's rising flood tide"),
    ("FULL", "the Full Moon's bright spring tide"),
    ("WANE", "the Waning Moon's quiet neap tide"),
];
pub const CONDUIT_SYMBOLS: [(&str, &str, [f32; 3]); 4] = [
    ("STEAM", "Boiler Foundry", [1.0, 0.72, 0.30]),
    ("HARMONIC", "Conservatory", [0.23, 0.88, 0.64]),
    ("CELESTIAL", "Observatory", [0.36, 0.70, 1.0]),
    ("CHRONO", "Chronometer", [0.76, 0.48, 1.0]),
];

pub struct JournalPageMeta {
    pub numeral: &'static str,
    pub title: &'static str,
    pub location: &'static str,
}

pub const JOURNAL_PAGES: [JournalPageMeta; 8] = [
    JournalPageMeta {
        numeral: "I",
        title: "A Letter to the Latecomer",
        location: "Arrival Pier — South Shore",
    },
    JournalPageMeta {
        numeral: "II",
        title: "The Forge's Quiet Covenant",
        location: "Resonance Conservatory — East Plateau",
    },
    JournalPageMeta {
        numeral: "III",
        title: "Clara's Hymn Beneath the Glass",
        location: "Boiler Foundry — West Plateau",
    },
    JournalPageMeta {
        numeral: "IV",
        title: "Vance's Last Vigil",
        location: "Artificer's Lookout — NE Terrace",
    },
    JournalPageMeta {
        numeral: "V",
        title: "The Silent Chronometer",
        location: "Celestial Observatory — NW Plateau",
    },
    JournalPageMeta {
        numeral: "VI",
        title: "Clara's Solstice Postscript",
        location: "Grand Clockwork Yule Tree — Central Plaza",
    },
    JournalPageMeta {
        numeral: "VII",
        title: "Keeper's Log of the Fresnel Tower",
        location: "Harbor Lighthouse — East Islet",
    },
    JournalPageMeta {
        numeral: "VIII",
        title: "The Submerged Singing Vault",
        location: "Tidepool Sea-Cave Grotto — SE Shore",
    },
];

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn range(&mut self, n: usize) -> usize {
        if n <= 1 {
            0
        } else {
            (self.next_u64() as usize) % n
        }
    }

    fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = self.range(i + 1);
            slice.swap(i, j);
        }
    }
}

pub fn runtime_entropy_seed() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        let ms = js_sys::Date::now().to_bits();
        let r = (js_sys::Math::random() * 1.0e16_f64) as u64;
        ms.rotate_left(19) ^ r ^ 0xA5A5_5A5A_1234_5678
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::atomic::{AtomicU64, Ordering};
        use std::time::{SystemTime, UNIX_EPOCH};
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xCAFE_BABE_DEAD_BEEF);
        let c = COUNTER.fetch_add(1, Ordering::Relaxed);
        nanos ^ c.wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }
}

fn generate_foundry_puzzle(rng: &mut Rng) -> (i32, [[i32; 3]; 4]) {
    let target = 5 + rng.range(3) as i32; // 5, 6, or 7 bars
    let count_unique_solutions = |deltas: &[[i32; 3]; 4]| -> usize {
        let mut count = 0usize;
        for mask in 1u8..16 {
            let mut sum = [0i32; 3];
            for i in 0..4 {
                if (mask >> i) & 1 == 1 {
                    sum[0] += deltas[i][0];
                    sum[1] += deltas[i][1];
                    sum[2] += deltas[i][2];
                }
            }
            if sum == [target, target, target] {
                count += 1;
            }
        }
        count
    };

    for _ in 0..256 {
        let use_two = rng.range(3) == 0;
        let mut sol = [[0i32; 3]; 4];
        if use_two {
            // Two-valve solution summing to target on all three chambers
            let mut v0 = [0i32; 3];
            let mut v1 = [0i32; 3];
            for c in 0..3 {
                let a = 1 + rng.range((target - 1) as usize) as i32;
                v0[c] = a;
                v1[c] = target - a;
            }
            sol[0] = v0;
            sol[1] = v1;
            // Two distractors
            for k in 2..4 {
                for c in 0..3 {
                    sol[k][c] = rng.range(4) as i32;
                }
            }
        } else {
            // Three-valve solution summing to target on all three chambers
            for c in 0..3 {
                let max_a = (target - 2).max(1) as usize;
                let a = 1 + rng.range(max_a) as i32;
                let rem = (target - a).max(1);
                let b = if rem <= 1 { 0 } else { rng.range((rem) as usize) as i32 };
                let d = target - a - b;
                sol[0][c] = a;
                sol[1][c] = b;
                sol[2][c] = d;
            }
            // One distractor valve
            for c in 0..3 {
                sol[3][c] = 1 + rng.range(3) as i32;
            }
        }
        // Keep valve numbers compact and readable (0..=4 per chamber) and reject degenerate all-zero valves
        if sol.iter().any(|v| v.iter().all(|&x| x == 0) || v.iter().any(|&x| x > 4)) {
            continue;
        }
        // Reject identical valves
        let mut dup = false;
        for i in 0..4 {
            for j in (i + 1)..4 {
                if sol[i] == sol[j] {
                    dup = true;
                }
            }
        }
        if dup {
            continue;
        }
        if count_unique_solutions(&sol) == 1 {
            rng.shuffle(&mut sol);
            return (target, sol);
        }
    }

    // Guaranteed-unique fallback (shuffled classic 6-bar puzzle)
    let mut fallback = [[3, 2, 0], [2, 3, 2], [1, 3, 3], [2, 1, 3]];
    rng.shuffle(&mut fallback);
    (6, fallback)
}

fn generate_organ_puzzle(rng: &mut Rng) -> ([usize; 4], [usize; 4]) {
    let mut target = [0usize; 4];
    loop {
        for slot in &mut target {
            *slot = rng.range(ORGAN_NOTES.len());
        }
        let mut distinct = [false; 5];
        for &n in &target {
            distinct[n] = true;
        }
        let distinct_count = distinct.iter().filter(|&&b| b).count();
        let has_triple = (target[0] == target[1] && target[1] == target[2])
            || (target[1] == target[2] && target[2] == target[3]);
        if distinct_count >= 3 && !has_triple {
            break;
        }
    }
    let mut start = target;
    while start == target {
        for (i, s) in start.iter_mut().enumerate() {
            *s = (target[i] + 1 + rng.range(ORGAN_NOTES.len() - 1)) % ORGAN_NOTES.len();
        }
    }
    (target, start)
}

fn generate_astrolabe_puzzle(rng: &mut Rng) -> ([usize; 3], [usize; 3]) {
    let mut pool = [0usize, 1, 2, 3, 4, 5, 6, 7];
    rng.shuffle(&mut pool);
    let target = [pool[0], pool[1], pool[2]];
    let mut start = [0usize; 3];
    for i in 0..3 {
        start[i] = (target[i] + 2 + rng.range(5)) % 8;
    }
    (target, start)
}

fn generate_chrono_puzzle(rng: &mut Rng) -> ((usize, usize, usize), (usize, usize, usize)) {
    let th = 1 + rng.range(12);
    let tq = rng.range(4);
    let tt = rng.range(4);
    let sh = ((th - 1 + 3 + rng.range(7)) % 12) + 1;
    let sq = (tq + 1 + rng.range(3)) % 4;
    let st = (tt + 1 + rng.range(3)) % 4;
    ((th, tq, tt), (sh, sq, st))
}

fn generate_vault_puzzle(rng: &mut Rng) -> ([usize; 4], [usize; 4]) {
    let mut target = [0usize, 1, 2, 3];
    rng.shuffle(&mut target);
    let mut start = target;
    while start == target {
        for (i, s) in start.iter_mut().enumerate() {
            *s = (target[i] + 1 + rng.range(3)) % 4;
        }
    }
    (target, start)
}

fn generate_yule_puzzle(rng: &mut Rng) -> ([usize; 4], [usize; 4], [usize; 4]) {
    let mut color_pool = [0usize, 1, 2, 3, 4];
    rng.shuffle(&mut color_pool);
    let target = [color_pool[0], color_pool[1], color_pool[2], color_pool[3]];
    let mut sentinel_order = [0usize, 1, 2, 3];
    rng.shuffle(&mut sentinel_order);
    let mut start = target;
    while start == target {
        for (i, s) in start.iter_mut().enumerate() {
            *s = (target[i] + 1 + rng.range(4)) % 5;
        }
    }
    (target, sentinel_order, start)
}

#[derive(Debug, Clone)]
pub struct PendingMelody {
    pub timer: f32,
    pub next_step: usize,
    pub is_target_clue: bool,
    pub notes: [usize; 4],
    pub step_interval: f32,
    pub test_on_finish: bool,
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub started: bool,
    pub modal: ActiveModal,
    pub elapsed_sec: f32,
    pub total_time: f32,
    pub puzzle_seed: u64,
    pub realm_id: crate::realm::RealmId,
    pub is_daily: bool,
    pub daily_date: Option<String>,
    pub hints_used: usize,
    pub foundry_target: i32,
    pub foundry_valve_deltas: [[i32; 3]; 4],
    pub organ_target: [usize; 4],
    pub astrolabe_targets: [usize; 3],
    pub chrono_target_hour: usize,
    pub chrono_target_quarter: usize,
    pub chrono_target_tide: usize,
    pub chrono_hour: usize,
    pub chrono_quarter: usize,
    pub chrono_tide: usize,
    pub vault_target: [usize; 4],
    pub vault_seals: [usize; 4],
    pub yule_target: [usize; 4],
    pub yule_sentinel_order: [usize; 4],
    pub yule_dials: [usize; 4],
    pub yule_solved: bool,
    pub yule_pattern: usize,
    pub dawn_blend: f32,
    pub lantern_on: bool,
    pub owl_react_timer: f32,
    pub owl_nudge_idx: usize,
    pub whistle_timer: f32,
    pub snowman_tip_timer: f32,
    pub snowman_clicks: usize,
    pub valve_burst: [f32; 4],
    pub camera_shake: f32,
    pub collected_relics: [bool; 5],
    pub lighthouse_tint: usize,
    pub bell_swing_timer: f32,
    pub phono_spin_timer: f32,
    pub fireworks_timer: f32,
    pub fireworks_seed: f32,
    pub orrery_ripple_timer: f32,
    pub zoom_blend: f32,
    pub photo_mode: bool,
    pub has_saved_game: bool,
    pub gamepad_connected: bool,
    pub weather: WeatherMode,
    pub ride: RideState,
    pub collected_cylinders: [bool; 4],
    pub phono_track: usize,
    pub organ_timbre: usize,
    pub train_speed_mode: usize,
    pub train_angle: f32,
    pub pneumatic_timer: f32,
    pub snowballs: Vec<Snowball>,
    pub snow_splats: Vec<SnowSplat>,
    pub snow_particles: Vec<SnowParticle>,
    pub splash_pos: Option<(glam::Vec3, f32)>,
    pub shutter_flash: f32,
    pub gallery: Vec<Daguerreotype>,
    pub settings: UserSettings,
    pub foundry_solved: bool,
    pub conservatory_solved: bool,
    pub observatory_solved: bool,
    pub chrono_solved: bool,
    pub vault_unlocked: bool,
    pub bridge_lowered: bool,
    pub bridge_angle: f32,
    pub awakened: bool,
    pub awakened_timer: f32,
    pub victory_shown: bool,
    pub collected_pages: [bool; 8],
    pub foundry_valves: [bool; 4],
    pub organ_stops: [usize; 4],
    pub organ_pulse: [f32; 4],
    pub astrolabe_steps: [usize; 3],
    pub toast: Option<(String, f32)>,
    pub melody_strip: Option<(f32, i32)>,
    pub pending_melody: Option<PendingMelody>,
    pub muted: bool,
    pub backend_name: String,
    pub adapter_name: String,
    pub dirty_gauges: bool,
    pub dirty_valves: bool,
    pub dirty_pipes: [bool; 4],
    pub dirty_astrolabe: bool,
    pub dirty_chrono: bool,
    pub dirty_beacons: bool,
    pub dirty_vault: [bool; 4],
}

impl Default for GameState {
    fn default() -> Self {
        Self::with_seed(runtime_entropy_seed())
    }
}

impl GameState {
    pub fn with_seed(seed: u64) -> Self {
        let mut rng = Rng(seed);
        let (foundry_target, foundry_valve_deltas) = generate_foundry_puzzle(&mut rng);
        let (organ_target, organ_stops) = generate_organ_puzzle(&mut rng);
        let (astrolabe_targets, astrolabe_steps) = generate_astrolabe_puzzle(&mut rng);
        let ((chrono_target_hour, chrono_target_quarter, chrono_target_tide), (chrono_hour, chrono_quarter, chrono_tide)) =
            generate_chrono_puzzle(&mut rng);
        let (vault_target, vault_seals) = generate_vault_puzzle(&mut rng);
        let (yule_target, yule_sentinel_order, yule_dials) = generate_yule_puzzle(&mut rng);
        Self {
            started: false,
            modal: ActiveModal::None,
            elapsed_sec: 0.0,
            total_time: 0.0,
            puzzle_seed: seed,
            realm_id: crate::realm::RealmId::ClockworkIsle,
            is_daily: false,
            daily_date: None,
            hints_used: 0,
            foundry_target,
            foundry_valve_deltas,
            organ_target,
            astrolabe_targets,
            chrono_target_hour,
            chrono_target_quarter,
            chrono_target_tide,
            chrono_hour,
            chrono_quarter,
            chrono_tide,
            vault_target,
            vault_seals,
            yule_target,
            yule_sentinel_order,
            yule_dials,
            yule_solved: false,
            yule_pattern: 0,
            dawn_blend: 0.0,
            lantern_on: false,
            owl_react_timer: 0.0,
            owl_nudge_idx: 0,
            whistle_timer: 0.0,
            snowman_tip_timer: 0.0,
            snowman_clicks: 0,
            valve_burst: [0.0; 4],
            camera_shake: 0.0,
            collected_relics: [false; 5],
            lighthouse_tint: 0,
            bell_swing_timer: 0.0,
            phono_spin_timer: 0.0,
            fireworks_timer: 0.0,
            fireworks_seed: 1.0,
            orrery_ripple_timer: 0.0,
            zoom_blend: 0.0,
            photo_mode: false,
            has_saved_game: false,
            gamepad_connected: false,
            weather: WeatherMode::Twilight,
            ride: RideState::Walking,
            collected_cylinders: [false; 4],
            phono_track: 0,
            organ_timbre: 0,
            train_speed_mode: 1,
            train_angle: 0.0,
            pneumatic_timer: 0.0,
            snowballs: Vec::new(),
            snow_splats: Vec::new(),
            snow_particles: Vec::new(),
            splash_pos: None,
            shutter_flash: 0.0,
            gallery: Vec::new(),
            settings: UserSettings::default(),
            foundry_solved: false,
            conservatory_solved: false,
            observatory_solved: false,
            chrono_solved: false,
            vault_unlocked: false,
            bridge_lowered: false,
            bridge_angle: 1.32,
            awakened: false,
            awakened_timer: 0.0,
            victory_shown: false,
            collected_pages: [false; 8],
            foundry_valves: [false; 4],
            organ_stops,
            organ_pulse: [0.0; 4],
            astrolabe_steps,
            toast: None,
            melody_strip: None,
            pending_melody: None,
            muted: false,
            backend_name: String::new(),
            adapter_name: String::new(),
            dirty_gauges: true,
            dirty_valves: true,
            dirty_pipes: [true; 4],
            dirty_astrolabe: true,
            dirty_chrono: true,
            dirty_beacons: true,
            dirty_vault: [true; 4],
        }
    }

    pub fn valve_tally_str(deltas: [i32; 3]) -> String {
        format!("+{}A +{}B +{}G", deltas[0], deltas[1], deltas[2])
    }

    pub fn seed_code(&self) -> String {
        format!("{:04X}", (self.puzzle_seed ^ (self.puzzle_seed >> 32)) as u16)
    }

    pub fn journal_page_prose(&self, idx: usize) -> Vec<String> {
        let bar_word = match self.foundry_target {
            5 => "five",
            6 => "six",
            7 => "seven",
            n => return vec![format!("Target pressure: {n} bars.")],
        };
        if self.realm_id == crate::realm::RealmId::SolarisAtoll {
            return match idx {
                0 => vec![
                    "When the trade winds drop across Solaris Sun-Atoll, the lagoon lies like blown glass and the Golden Obelisk casts a razor shadow toward the northern Sun-Vault.".into(),
                    "Before we sailed beyond the reef, we split the four keys to the Sun-Bridge across the archipelago's sandstone terraces. Walk slowly, read the cairn scrolls, and let the wind chimes answer your steps.".into(),
                    "— The Solar Architects".into(),
                ],
                1 => vec![
                    "The Tidal Sluice Cistern keeps three stone basins fed from a single lagoon conduit.".into(),
                    format!("Balance Alpha, Beta, and Gamma alike to {bar_word} bars using the four bronze sluice wheels. Excess water spills into the oasis without harm — reset the spillway whenever you wish."),
                ],
                2 => vec![
                    "Beneath the whitewashed dome on the eastern cay hang four wind-chime tubes tuned to the harbor breeze.".into(),
                    format!(
                        "Strike them in the old mariners' cadence: {}, then {}, then {}, closing on {}. The Courtyard Phonograph holds the same four notes in wax.",
                        ORGAN_POETIC[self.organ_target[0]],
                        ORGAN_POETIC[self.organ_target[1]],
                        ORGAN_POETIC[self.organ_target[2]],
                        ORGAN_POETIC[self.organ_target[3]],
                    ),
                ],
                3 => vec![
                    "From the Palm Cliff Lookout, peer through the brass spyglass across the sunlit bay.".into(),
                    format!(
                        "On the NW Heliostat Mesa, turn the Ruby Sun toward {}, the Sapphire Moon toward {}, and the Emerald Aether toward {}. When all three mirrors align, the blue vein wakes.",
                        COMPASS_POETIC[self.astrolabe_targets[0]].1,
                        COMPASS_POETIC[self.astrolabe_targets[1]].1,
                        COMPASS_POETIC[self.astrolabe_targets[2]].1,
                    ),
                ],
                4 => vec![
                    "Beside the Sun-Dial Plaza stands the Tide Clock, locked to the harbor watch tapped out on the Pier's semaphore mast.".into(),
                    format!(
                        "Set the moon phase dial to {} and match the watch hour and quarter shown by the pier mast.",
                        CHRONO_TIDES[self.chrono_target_tide].1
                    ),
                    "Once all four obelisk plinths burn, read their Roman numerals before crossing the Golden Causeway Bridge.".into(),
                ],
                5 => vec![
                    "Four coastal palms blink quiet lantern pulses at the edges of the lagoon — match their count and jewel hues on the four Oasis Sun-Prisms to unseal the coffer.".into(),
                    "— Sun-Keeper's Postscript".into(),
                ],
                6 => vec![
                    "From Coral Beacon Islet, turn the Solar Fresnel Prism to sweep amber, emerald, sapphire, or crimson light across the turquoise lagoon.".into(),
                    "Five gilded clockwork relics rest at the five corners of the atoll. Return them to awaken the Solar Sky Mortar.".into(),
                    "— Reef Keeper's Log".into(),
                ],
                _ => Vec::new(),
            };
        }
        match idx {
            0 => vec![
                "If you have crossed the harbor mist to find this pier silent, know that I left Aetherium by choice — three winters ago this very dusk, when the heavens paused above the North Sanctum and the Linking Engine breathed awake.".into(),
                "My work holds the Clockwork Isle suspended at the edge of evening, waiting for hands steadier than mine. Before I stepped through the golden glass, I sealed the drawbridge and scattered five leaves across the isle's pavilions so no careless stranger could force the sleeping conduits awake.".into(),
                "— Aldous Vance, Master Artificer".into(),
                "P.S. — Even in winter, Clara would not leave the pines in darkness; she taught the coastal boughs a quiet count of their own.".into(),
            ],
            1 => vec![
                "The foundry hates greed and haste alike. In the winter before my departure, the gauges screamed until the rivets wept amber steam, and I swore the Guild's old covenant of equilibrium upon the iron.".into(),
                format!("Three chambers drink from one copper throat — Alpha, Beta, and Gamma — and only when each holds {bar_word} bars alike will the amber vein ignite. Four iron wheels divide the breath between them; haste breaks the balance."),
            ],
            2 => vec![
                "My daughter Clara used to sit beneath the Conservatory's emerald ribs while sea wind braided through the brass pipes, humming the same four-note cadence at sunset until the gulls wheeled lower to listen.".into(),
                "Sound is only clockwork written on the air. I keep her melody in wax beneath the open sky, lest the glass dome whisper it too freely.".into(),
                format!(
                    "She began always on {}, stepped to {}, lingered on {}, and closed on {} — four voices braided through the dome's brass.",
                    ORGAN_POETIC[self.organ_target[0]],
                    ORGAN_POETIC[self.organ_target[1]],
                    ORGAN_POETIC[self.organ_target[2]],
                    ORGAN_POETIC[self.organ_target[3]],
                ),
            ],
            3 => vec![
                "On my final evening, I climbed above the spray to this quiet gazebo with my brass lens. Clouds parted just long enough to show the three wanderers holding court over the northern dome.".into(),
                format!(
                    "Above the spray, three wanderers held court in twilight: the Ruby Sun turned toward {}, the Sapphire Moon anchored at {}, and the Emerald Aether resting over {}. Only when the dome mirrors their vigil will the blue vein answer.",
                    COMPASS_POETIC[self.astrolabe_targets[0]].1,
                    COMPASS_POETIC[self.astrolabe_targets[1]].1,
                    COMPASS_POETIC[self.astrolabe_targets[2]].1,
                ),
            ],
            4 => vec![
                "The Grand Chronometer in Central Plaza keeps more than hours: its brass escapement locks the fourth violet conduit to the rhythm of the harbor watch and the moon's pull upon the bay.".into(),
                format!(
                    "Its brass escapement waits for {}, married to the watch still tapped in rhythm down by the harbor timbers.",
                    CHRONO_TIDES[self.chrono_target_tide].1
                ),
                "When all four veins blaze around the Orrery, study the quiet marks that wake upon their pedestals before crossing the northern chasm.".into(),
            ],
            5 => vec![
                "If you are reading this folded card, you waited long enough in the winter dark to hear how the evergreens keep count.".into(),
                "Father built the great engines to hold time still, but I strung the boughs so the isle would never forget warmth. Even in a frozen dusk, small lights answer one another.".into(),
                "The four prisms still remember my winter song, traveler — turn them whenever you wish to change the dusk.".into(),
                "— Clara Vance, Solstice Eve".into(),
            ],
            6 => vec![
                "Every gale brings the same question across the surf: does a lantern guide the lost, or simply keep the watchman from forgetting the shore?".into(),
                "Before Aldous locked the northern glass, he swapped the prism wheel beneath this tower so colored beams could cut through the solstice aurora — amber, emerald, sapphire, and crimson at the turn of a dial.".into(),
                "And late one frostbitten night, I watched him hide five gilded clockwork relics across the five outer corners of the isle: here by the surf, deep in the foundry shadow, beneath the glass dome, behind the stargazer's wall, and overlooking the lookout rail. Bring them home to the Brass Sky Mortar if you ever wish to see the winter sky bloom.".into(),
                "— Harbor Keeper's Ledger".into(),
            ],
            7 => vec![
                "At low tide, descend the wet basalt steps southeast of the Fresnel tower and listen closely.".into(),
                "Beneath the sea-spray sleeps a hollowed cavern where turquoise crystals drink the reflected aurora and salt water echoes inside old copper sounding pipes. Aldous built a sunken brass music box here so the tide itself would never forget a lullaby.".into(),
                "Four wax cylinders still linger across the piers and pavilions — bring them to the Plaza Phonograph whenever you wish to wake a new winter melody.".into(),
                "— Found Sealed Inside a Brass Tide-Case".into(),
            ],
            _ => Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        let next_seed = runtime_entropy_seed()
            .wrapping_add(self.puzzle_seed.rotate_left(17) ^ 0x9E37_79B9_7F4A_7C15);
        self.reset_with(self.realm_id, next_seed, false, None);
    }

    pub fn reset_with(
        &mut self,
        realm_id: crate::realm::RealmId,
        seed: u64,
        is_daily: bool,
        daily_date: Option<String>,
    ) {
        let backend = self.backend_name.clone();
        let adapter = self.adapter_name.clone();
        let muted = self.muted;
        let gp_conn = self.gamepad_connected;
        let settings = self.settings;
        *self = Self::with_seed(seed);
        self.started = true;
        self.realm_id = realm_id;
        self.is_daily = is_daily;
        self.daily_date = daily_date;
        self.backend_name = backend;
        self.adapter_name = adapter;
        self.muted = muted;
        self.gamepad_connected = gp_conn;
        self.settings = settings;
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, duration: f32) {
        self.toast = Some((msg.into(), duration));
    }

    pub fn conduits_lit_count(&self) -> usize {
        usize::from(self.foundry_solved)
            + usize::from(self.conservatory_solved)
            + usize::from(self.observatory_solved)
            + usize::from(self.chrono_solved)
    }

    pub fn is_chrono_aligned(&self) -> bool {
        self.chrono_hour == self.chrono_target_hour
            && self.chrono_quarter == self.chrono_target_quarter
            && self.chrono_tide == self.chrono_target_tide
    }

    pub fn is_vault_aligned(&self) -> bool {
        self.vault_seals == self.vault_target
    }

    pub fn is_yule_aligned(&self) -> bool {
        self.yule_dials == self.yule_target
    }

    pub fn sentinel_tree_signal(&self, tree_idx: usize) -> Option<(usize, usize)> {
        self.yule_sentinel_order
            .iter()
            .position(|&ti| ti == tree_idx)
            .map(|slot| (slot + 1, self.yule_target[slot]))
    }

    pub fn owl_hint_message(&mut self) -> &'static str {
        if self.pages_found_count() == 0 {
            return "The brass owl blinks amber lenses south toward the weathered leaf resting on the Arrival Pier lectern.";
        }
        let mut unsolved = Vec::with_capacity(4);
        if !self.foundry_solved {
            unsolved.push("The brass owl hoots softly and turns its amber lenses westward toward the smoking foundry stacks.");
        }
        if !self.conservatory_solved {
            unsolved.push("A resonant chime ticks in its copper chest; its gaze drifts eastward toward the glass dome.");
        }
        if !self.observatory_solved {
            unsolved.push("The owl tilts its tufted head toward the starry northwest dome and the high lookout above the spray.");
        }
        if !self.chrono_solved {
            unsolved.push("Its escapement ticks in harbor rhythm — gazing first at the plaza clock, then south toward the pier mast.");
        }
        if !unsolved.is_empty() {
            let msg = unsolved[self.owl_nudge_idx % unsolved.len()];
            self.owl_nudge_idx = self.owl_nudge_idx.wrapping_add(1);
            return msg;
        }
        if !self.bridge_lowered {
            "The owl ruffles its copper wings eagerly and faces the northern drawbridge lever."
        } else if !self.vault_unlocked {
            "Four violet echoes tremble across the northern chasm; the owl glances back at the four pedestals circling the Orrery."
        } else if !self.awakened {
            "The clockwork owl spreads its brass wings toward the northern sanctum, where golden dawn waits to wake."
        } else if !self.yule_solved {
            "Even in morning light, the owl lingers on the great evergreen and its four quiet glass prisms."
        } else {
            "The brass owl chimes a gentle solstice lullaby, content beneath the dancing lights."
        }
    }

    pub fn beacon_seal_order(&self, conduit_id: usize) -> usize {
        self.vault_target
            .iter()
            .position(|&c| c == conduit_id)
            .unwrap_or(0)
    }

    pub fn pages_found_count(&self) -> usize {
        self.collected_pages[..5].iter().filter(|&&b| b).count()
    }

    pub fn bonus_pages_count(&self) -> usize {
        self.collected_pages[5..].iter().filter(|&&b| b).count()
    }

    pub fn relics_found_count(&self) -> usize {
        self.collected_relics.iter().filter(|&&b| b).count()
    }

    pub fn cylinders_found_count(&self) -> usize {
        self.collected_cylinders.iter().filter(|&&b| b).count()
    }

    pub fn to_save_string(&self) -> String {
        let bool_mask = |slice: &[bool]| -> u32 {
            slice.iter().enumerate().fold(0u32, |acc, (i, &b)| acc | ((b as u32) << i))
        };
        let solved = bool_mask(&[
            self.foundry_solved,
            self.conservatory_solved,
            self.observatory_solved,
            self.chrono_solved,
            self.vault_unlocked,
            self.bridge_lowered,
            self.awakened,
            self.yule_solved,
            self.lantern_on,
            self.victory_shown,
        ]);
        let csv = |vals: &[usize]| -> String {
            vals.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")
        };
        format!(
            "v=1\nseed={}\nrealm={}\ndaily={}\nhints={}\nsolved={}\npages={}\nrelics={}\ncylinders={}\nvalves={}\norgan={}\nastro={}\nchrono={},{},{}\nvault={}\nyule={}\nyule_pat={}\nlh_tint={}\nweather={}\ntimbre={}\ntrain={}\nsens={:.3}\ninvy={}\nmvol={:.3}\nmusvol={:.3}\nambvol={:.3}\nelapsed={:.2}\n",
            self.puzzle_seed,
            self.realm_id.id_str(),
            u8::from(self.is_daily),
            self.hints_used,
            solved,
            bool_mask(&self.collected_pages),
            bool_mask(&self.collected_relics),
            bool_mask(&self.collected_cylinders),
            bool_mask(&self.foundry_valves),
            csv(&self.organ_stops),
            csv(&self.astrolabe_steps),
            self.chrono_hour,
            self.chrono_quarter,
            self.chrono_tide,
            csv(&self.vault_seals),
            csv(&self.yule_dials),
            self.yule_pattern,
            self.lighthouse_tint,
            self.weather as usize,
            self.organ_timbre,
            self.train_speed_mode,
            self.settings.look_sens,
            u8::from(self.settings.invert_y),
            self.settings.master_vol,
            self.settings.music_vol,
            self.settings.ambient_vol,
            self.elapsed_sec.max(0.0),
        )
    }

    pub fn from_save_string(raw: &str) -> Option<Self> {
        let mut seed: Option<u64> = None;
        let mut pairs = Vec::new();
        for line in raw.lines() {
            let line = line.trim();
            if let Some((k, v)) = line.split_once('=') {
                if k == "seed" {
                    seed = v.parse::<u64>().ok();
                } else {
                    pairs.push((k, v));
                }
            }
        }
        let mut st = Self::with_seed(seed?);
        let parse_csv = |s: &str| -> Vec<usize> {
            s.split(',').filter_map(|p| p.parse::<usize>().ok()).collect()
        };
        for (k, v) in pairs {
            match k {
                "realm" => {
                    if let Some(rid) = crate::realm::RealmId::parse(v) {
                        st.realm_id = rid;
                    }
                }
                "daily" => {
                    st.is_daily = v == "1" || v == "true";
                }
                "hints" => {
                    if let Ok(n) = v.parse::<usize>() {
                        st.hints_used = n;
                    }
                }
                "solved" => {
                    if let Ok(m) = v.parse::<u32>() {
                        st.foundry_solved = (m & (1 << 0)) != 0;
                        st.conservatory_solved = (m & (1 << 1)) != 0;
                        st.observatory_solved = (m & (1 << 2)) != 0;
                        st.chrono_solved = (m & (1 << 3)) != 0;
                        st.vault_unlocked = (m & (1 << 4)) != 0;
                        st.bridge_lowered = (m & (1 << 5)) != 0;
                        st.awakened = (m & (1 << 6)) != 0;
                        st.yule_solved = (m & (1 << 7)) != 0;
                        st.lantern_on = (m & (1 << 8)) != 0;
                        st.victory_shown = (m & (1 << 9)) != 0;
                    }
                }
                "pages" => {
                    if let Ok(m) = v.parse::<u32>() {
                        for i in 0..st.collected_pages.len() {
                            st.collected_pages[i] = (m & (1 << i)) != 0;
                        }
                    }
                }
                "relics" => {
                    if let Ok(m) = v.parse::<u32>() {
                        for i in 0..st.collected_relics.len() {
                            st.collected_relics[i] = (m & (1 << i)) != 0;
                        }
                    }
                }
                "valves" => {
                    if let Ok(m) = v.parse::<u32>() {
                        for i in 0..4 {
                            st.foundry_valves[i] = (m & (1 << i)) != 0;
                        }
                    }
                }
                "organ" => {
                    for (i, n) in parse_csv(v).into_iter().take(4).enumerate() {
                        st.organ_stops[i] = n.min(ORGAN_NOTES.len() - 1);
                    }
                }
                "astro" => {
                    for (i, n) in parse_csv(v).into_iter().take(3).enumerate() {
                        st.astrolabe_steps[i] = n % 8;
                    }
                }
                "chrono" => {
                    let c = parse_csv(v);
                    if c.len() >= 3 {
                        st.chrono_hour = c[0].clamp(1, 12);
                        st.chrono_quarter = c[1] % 4;
                        st.chrono_tide = c[2] % 4;
                    }
                }
                "vault" => {
                    for (i, n) in parse_csv(v).into_iter().take(4).enumerate() {
                        st.vault_seals[i] = n % 4;
                    }
                }
                "yule" => {
                    for (i, n) in parse_csv(v).into_iter().take(4).enumerate() {
                        st.yule_dials[i] = n % 5;
                    }
                }
                "yule_pat" => {
                    if let Ok(n) = v.parse::<usize>() {
                        st.yule_pattern = n % YULE_PATTERNS.len();
                    }
                }
                "lh_tint" => {
                    if let Ok(n) = v.parse::<usize>() {
                        st.lighthouse_tint = n % LIGHTHOUSE_TINTS.len();
                    }
                }
                "cylinders" => {
                    if let Ok(m) = v.parse::<u32>() {
                        for i in 0..4 {
                            st.collected_cylinders[i] = (m & (1 << i)) != 0;
                        }
                    }
                }
                "weather" => {
                    if let Ok(n) = v.parse::<usize>() {
                        st.weather = WeatherMode::from_idx(n);
                    }
                }
                "timbre" => {
                    if let Ok(n) = v.parse::<usize>() {
                        st.organ_timbre = n % ORGAN_TIMBRES.len();
                    }
                }
                "train" => {
                    if let Ok(n) = v.parse::<usize>() {
                        st.train_speed_mode = n % 3;
                    }
                }
                "sens" => {
                    if let Ok(x) = v.parse::<f32>() {
                        st.settings.look_sens = x.clamp(0.35, 2.5);
                    }
                }
                "invy" => {
                    st.settings.invert_y = v == "1" || v == "true";
                }
                "mvol" => {
                    if let Ok(x) = v.parse::<f32>() {
                        st.settings.master_vol = x.clamp(0.0, 1.0);
                    }
                }
                "musvol" => {
                    if let Ok(x) = v.parse::<f32>() {
                        st.settings.music_vol = x.clamp(0.0, 1.0);
                    }
                }
                "ambvol" => {
                    if let Ok(x) = v.parse::<f32>() {
                        st.settings.ambient_vol = x.clamp(0.0, 1.0);
                    }
                }
                "elapsed" => {
                    if let Ok(e) = v.parse::<f32>() {
                        st.elapsed_sec = e.max(0.0);
                    }
                }
                _ => {}
            }
        }
        st.bridge_angle = if st.bridge_lowered { 0.0 } else { 1.32 };
        st.dawn_blend = if st.awakened {
            1.0
        } else {
            st.conduits_lit_count() as f32 * 0.045
        };
        st.dirty_gauges = true;
        st.dirty_valves = true;
        st.dirty_pipes = [true; 4];
        st.dirty_astrolabe = true;
        st.dirty_chrono = true;
        st.dirty_beacons = true;
        st.dirty_vault = [true; 4];
        Some(st)
    }

    pub fn foundry_pressures(&self) -> [i32; 3] {
        let mut p = [0i32; 3];
        for (i, &open) in self.foundry_valves.iter().enumerate() {
            if open {
                p[0] += self.foundry_valve_deltas[i][0];
                p[1] += self.foundry_valve_deltas[i][1];
                p[2] += self.foundry_valve_deltas[i][2];
            }
        }
        p
    }

    pub fn is_foundry_equilibrium(&self) -> bool {
        let t = self.foundry_target;
        self.foundry_pressures() == [t, t, t]
    }

    pub fn is_organ_tuned(&self) -> bool {
        self.organ_stops == self.organ_target
    }

    pub fn is_astrolabe_aligned(&self) -> bool {
        self.astrolabe_steps == self.astrolabe_targets
    }

    pub fn try_lower_bridge(&mut self) -> Result<(), String> {
        if !self.foundry_solved
            || !self.conservatory_solved
            || !self.observatory_solved
            || !self.chrono_solved
        {
            return Err("The iron chains strain and fall slack — not all the isle's conduits yet burn.".into());
        }
        self.bridge_lowered = true;
        Ok(())
    }

    pub fn format_time(&self) -> String {
        let sec = self.elapsed_sec.max(0.0) as u32;
        format!("{:02}:{:02}", sec / 60, sec % 60)
    }
}
