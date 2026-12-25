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
    PullMasterIgnition,
    ActivateLinkingEngine,
}

pub const VALVE_SPECS: [(&str, &str, [i32; 3], &str); 4] = [
    ("I - Main Intake", "I: MAIN", [3, 2, 0], "+3A +2B +0G"),
    ("II - Cross-Feed", "II: CROSS", [2, 3, 2], "+2A +3B +2G"),
    ("III - Condenser", "III: COND.", [1, 3, 3], "+1A +3B +3G"),
    ("IV - Bypass", "IV: BYPASS", [2, 1, 3], "+2A +1B +3G"),
];

pub const ORGAN_NOTES: [(&str, f32, f32); 5] = [
    ("C3", 130.81, 6.2),
    ("D3", 146.83, 5.5),
    ("E3", 164.81, 4.9),
    ("G3", 196.00, 4.3),
    ("C4", 261.63, 3.6),
];

pub const ORGAN_TARGET: [usize; 4] = [0, 3, 2, 4]; // C3 -> G3 -> E3 -> C4

pub const COMPASS_LABELS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
pub const ASTROLABE_NAMES: [&str; 3] = ["Outer Solar Ring", "Middle Lunar Ring", "Inner Aether Ring"];
pub const ASTROLABE_TARGETS: [usize; 3] = [2, 0, 5]; // E (90°), N (0°), SW (225°)

pub struct JournalPage {
    pub numeral: &'static str,
    pub title: &'static str,
    pub location: &'static str,
    pub prose: &'static [&'static str],
}

pub const JOURNAL_PAGES: [JournalPage; 4] = [
    JournalPage {
        numeral: "I",
        title: "A Letter to the Latecomer",
        location: "Arrival Pier — South Shore",
        prose: &[
            "If you have crossed the harbor mist to find this pier silent, know that I left Aetherium by choice — three years ago this very dusk, when the heavens paused above the North Sanctum and the Linking Engine breathed awake.",
            "My work holds the Clockwork Isle suspended at the edge of evening, waiting for hands steadier than mine. Before I stepped through the golden glass into an uncharted Age, I sealed the drawbridge and let the island's three copper veins slip into sleep.",
            "Should you wish to follow my lantern trail, wake the three beating hearts radiating from the Grand Orrery: West, where the Boiler Foundry's iron throat still smolders beneath the ash; East, where the Conservatory's glass dome remembers a four-note lullaby; and North-West, where the Observatory's brass rings await the sky's true bearing — seen clearest through the Lookout's brass glass.",
            "— Aldous Vance, Master Artificer",
        ],
    },
    JournalPage {
        numeral: "II",
        title: "The Forge's Quiet Covenant",
        location: "Boiler Foundry — West Plateau",
        prose: &[
            "The foundry hates greed and haste alike. In the winter before my departure, the gauges screamed until the rivets wept amber steam, and I swore the Guild's old covenant of equilibrium upon the iron.",
            "Three chambers drink from one copper throat — Alpha, Beta, and Gamma — and only when each breathes six bars alike will the amber vein ignite. Below six they sleep in cold rust; above seven the iron shrieks.",
            "Read the tallies stamped beneath the four iron wheels, and leave the tangled Cross-Feed sealed in silence. The three remaining gates alone hold the measure of six.",
        ],
    },
    JournalPage {
        numeral: "III",
        title: "Clara's Hymn Beneath the Glass",
        location: "Resonance Conservatory — East Plateau",
        prose: &[
            "My daughter Clara used to sit beneath the emerald ribs while sea wind braided through the brass pipes, humming the same four-note cadence at sunset until the gulls wheeled lower to listen.",
            "Sound is only clockwork written on the air. Before I locked the vault, I pressed her twilight hymn into wax upon the Brass Phonograph beside the console, so the dome would never quite forget her voice.",
            "Wind the Phonograph, or listen to memory: begin on the sea's deepest breath, leap a bright fifth to the gull's high cry, settle softly upon the warm third between them, and crown the fourth pipe an octave above the first. Then draw the brass lever and let the emerald dome remember.",
        ],
    },
    JournalPage {
        numeral: "IV",
        title: "Vance's Last Vigil",
        location: "Artificer's Lookout — NE Terrace",
        prose: &[
            "On my final evening, I climbed above the spray to this quiet gazebo with my Brass Spyglass. Clouds parted just long enough to show the three wanderers holding court over the Observatory dome.",
            "Peer through the Spyglass when the haze thins, and set the Observatory's rings to the heavens I beheld: let the outer Ruby Sun face where every dawn is born, anchor the middle Sapphire Moon to the unchanging pole, and turn the inner Emerald Aether toward the warm sea-winds between South and West.",
            "Pull the lever to catch the falling starlight — and when the North Chasm chains descend, cross swiftly. The dusk will not wait forever.",
        ],
    },
];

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
    pub foundry_solved: bool,
    pub conservatory_solved: bool,
    pub observatory_solved: bool,
    pub bridge_lowered: bool,
    pub bridge_angle: f32,
    pub awakened: bool,
    pub awakened_timer: f32,
    pub victory_shown: bool,
    pub collected_pages: [bool; 4],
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
    pub dirty_pipes: [bool; 4],
    pub dirty_astrolabe: bool,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            started: false,
            modal: ActiveModal::None,
            elapsed_sec: 0.0,
            total_time: 0.0,
            foundry_solved: false,
            conservatory_solved: false,
            observatory_solved: false,
            bridge_lowered: false,
            bridge_angle: 1.32,
            awakened: false,
            awakened_timer: 0.0,
            victory_shown: false,
            collected_pages: [false; 4],
            foundry_valves: [false; 4],
            organ_stops: [1, 0, 4, 2],
            organ_pulse: [0.0; 4],
            astrolabe_steps: [6, 3, 1],
            toast: None,
            melody_strip: None,
            pending_melody: None,
            muted: false,
            backend_name: String::new(),
            adapter_name: String::new(),
            dirty_gauges: true,
            dirty_pipes: [true; 4],
            dirty_astrolabe: true,
        }
    }
}

impl GameState {
    pub fn reset(&mut self) {
        let backend = self.backend_name.clone();
        let adapter = self.adapter_name.clone();
        let muted = self.muted;
        *self = Self::default();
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
    }

    pub fn pages_found_count(&self) -> usize {
        self.collected_pages.iter().filter(|&&b| b).count()
    }

    pub fn foundry_pressures(&self) -> [i32; 3] {
        let mut p = [0i32; 3];
        for (i, &open) in self.foundry_valves.iter().enumerate() {
            if open {
                p[0] += VALVE_SPECS[i].2[0];
                p[1] += VALVE_SPECS[i].2[1];
                p[2] += VALVE_SPECS[i].2[2];
            }
        }
        p
    }

    pub fn is_foundry_equilibrium(&self) -> bool {
        self.foundry_pressures() == [6, 6, 6]
    }

    pub fn is_organ_tuned(&self) -> bool {
        self.organ_stops == ORGAN_TARGET
    }

    pub fn is_astrolabe_aligned(&self) -> bool {
        self.astrolabe_steps == ASTROLABE_TARGETS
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
