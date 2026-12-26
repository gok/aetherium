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
    CycleYuleDial(usize),
    InspectYuleBox,
    InteractClockworkOwl,
    SoundHarborWhistle,
    TipSnowmanHat,
    PullMasterIgnition,
    ActivateLinkingEngine,
}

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

pub const JOURNAL_PAGES: [JournalPageMeta; 6] = [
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
    pub collected_pages: [bool; 6],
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
            collected_pages: [false; 6],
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
            _ => Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        let backend = self.backend_name.clone();
        let adapter = self.adapter_name.clone();
        let muted = self.muted;
        let next_seed = runtime_entropy_seed()
            .wrapping_add(self.puzzle_seed.rotate_left(17) ^ 0x9E37_79B9_7F4A_7C15);
        *self = Self::with_seed(next_seed);
        self.started = true;
        self.backend_name = backend;
        self.adapter_name = adapter;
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
