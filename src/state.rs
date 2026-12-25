#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalTab {
    Map,
    Page(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    Journal { tab: JournalTab },
    Spyglass,
    Telegraph,
    Help,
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
    PullMasterIgnition,
    ActivateLinkingEngine,
}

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

pub const JOURNAL_PAGES: [JournalPageMeta; 5] = [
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
    pub collected_pages: [bool; 5],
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
    pub metalfx_label: String,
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
        Self {
            started: false,
            modal: ActiveModal::None,
            elapsed_sec: 0.0,
            total_time: 0.0,
            puzzle_seed: seed,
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
            collected_pages: [false; 5],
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
            metalfx_label: String::new(),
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
        match idx {
            0 => vec![
                "If you have crossed the harbor mist to find this pier silent, know that I left Aetherium by choice — three years ago this very dusk, when the heavens paused above the North Sanctum and the Linking Engine breathed awake.".into(),
                "My work holds the Clockwork Isle suspended at the edge of evening, waiting for hands steadier than mine. Before I stepped through the golden glass, I sealed the drawbridge and scattered my notes across every pavilion so no careless stranger could force the four conduits awake.".into(),
                "Check the Harbor Semaphore on this pier and the Brass Phonograph in Central Plaza. Search the Conservatory for word of the Foundry, inspect the Foundry for Clara's cadence, climb the Lookout for the stars' true bearing, and read my final leaf inside the Observatory.".into(),
                "— Aldous Vance, Master Artificer".into(),
            ],
            1 => vec![
                "The foundry hates greed and haste alike. In the winter before my departure, the gauges screamed until the rivets wept amber steam, and I swore the Guild's old covenant of equilibrium upon the iron.".into(),
                format!("Three chambers drink from one copper throat — Alpha, Beta, and Gamma — and only when each breathes exactly {bar_word} bars alike ({} BAR) will the amber vein ignite. I hid this leaf beneath the Conservatory glass so the forge itself would keep no easy answer.", self.foundry_target),
                "Read the tallies stamped beneath the four iron wheels in the Boiler Foundry. One unique combination balances all three gauges to the Guild's covenant.".into(),
            ],
            2 => vec![
                "My daughter Clara used to sit beneath the Conservatory's emerald ribs while sea wind braided through the brass pipes, humming the same four-note cadence at sunset until the gulls wheeled lower to listen.".into(),
                "Sound is only clockwork written on the air. I left this leaf inside the roaring Foundry and placed the Brass Phonograph in Central Plaza so the glass dome would never whisper her song aloud.".into(),
                format!(
                    "Set the four Conservatory pipes in order: begin on {}, move to {}, then {}, and finish on {}. Then draw the brass lever beside the organ.",
                    ORGAN_POETIC[self.organ_target[0]],
                    ORGAN_POETIC[self.organ_target[1]],
                    ORGAN_POETIC[self.organ_target[2]],
                    ORGAN_POETIC[self.organ_target[3]],
                ),
            ],
            3 => vec![
                "On my final evening, I climbed above the spray to this quiet gazebo with my Brass Spyglass. Clouds parted just long enough to show the three wanderers holding court over the Observatory dome.".into(),
                format!(
                    "Peer through the Spyglass when the haze thins, and turn the Observatory's rings across the western ramp to match the sky I beheld: guide the outer Ruby Sun toward {}, anchor the middle Sapphire Moon to {}, and turn the inner Emerald Aether toward {}.",
                    COMPASS_POETIC[self.astrolabe_targets[0]].1,
                    COMPASS_POETIC[self.astrolabe_targets[1]].1,
                    COMPASS_POETIC[self.astrolabe_targets[2]].1,
                ),
                "Pull the lever to catch the falling starlight — and when the North Chasm chains descend, cross swiftly. The dusk will not wait forever.".into(),
            ],
            4 => vec![
                "The Grand Chronometer in Central Plaza keeps more than hours: its brass escapement locks the fourth violet conduit to the rhythm of the harbor watch and the moon's pull upon the bay.".into(),
                format!(
                    "Set its dial to match {}, and pair it with the exact watch hour and quarter-hour tapped out by the Harbor Semaphore Telegraph down on the Arrival Pier.",
                    CHRONO_TIDES[self.chrono_target_tide].1
                ),
                "Once all four conduits blaze around the Grand Orrery, pause before crossing the North Chasm: each awakened beacon reveals a glowing Roman numeral (I through IV) ordering the four Chrono-Vault seals that guard the Linking Engine.".into(),
            ],
            _ => Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        let backend = self.backend_name.clone();
        let adapter = self.adapter_name.clone();
        let mfx = self.metalfx_label.clone();
        let muted = self.muted;
        let next_seed = runtime_entropy_seed()
            .wrapping_add(self.puzzle_seed.rotate_left(17) ^ 0x9E37_79B9_7F4A_7C15);
        *self = Self::with_seed(next_seed);
        self.started = true;
        self.backend_name = backend;
        self.adapter_name = adapter;
        self.metalfx_label = mfx;
        self.muted = muted;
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

    pub fn beacon_seal_order(&self, conduit_id: usize) -> usize {
        self.vault_target
            .iter()
            .position(|&c| c == conduit_id)
            .unwrap_or(0)
    }

    pub fn pages_found_count(&self) -> usize {
        self.collected_pages.iter().filter(|&&b| b).count()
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
        let mut missing = Vec::new();
        if !self.foundry_solved {
            missing.push("Boiler Foundry");
        }
        if !self.conservatory_solved {
            missing.push("Conservatory");
        }
        if !self.observatory_solved {
            missing.push("Observatory");
        }
        if !self.chrono_solved {
            missing.push("Grand Chronometer");
        }
        if !missing.is_empty() {
            return Err(format!("The drawbridge chains refuse to stir — still dormant: {}.", missing.join(", ")));
        }
        self.bridge_lowered = true;
        Ok(())
    }

    pub fn format_time(&self) -> String {
        let sec = self.elapsed_sec.max(0.0) as u32;
        format!("{:02}:{:02}", sec / 60, sec % 60)
    }
}
