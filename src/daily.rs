use crate::realm::RealmId;
use crate::state::GameState;

// 2026-12-26 as days since Unix epoch (1970-01-01)
const EPOCH_DAYS_DAY_1: i64 = days_from_civil(2026, 12, 26);

/// Howard Hinnant's exact civil-from-days formula (UTC proleptic Gregorian calendar).
pub const fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = m as u64;
    let d = d as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i64 - 719468
}

pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m, d)
}

pub fn daily_seed(year: i32, month: u32, day: u32) -> u64 {
    let mut z = (year as u64).wrapping_mul(10_000)
        + (month as u64).wrapping_mul(100)
        + day as u64;
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[derive(Debug, Clone)]
pub struct DailyChallenge {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub day_number: u32,
    pub date_str: String,
    pub seed: u64,
    pub realm_id: RealmId,
}

impl DailyChallenge {
    pub fn from_ymd(year: i32, month: u32, day: u32) -> Self {
        let days = days_from_civil(year, month, day);
        let day_number = (days - EPOCH_DAYS_DAY_1).max(0) as u32 + 1;
        let date_str = format!("{year:04}-{month:02}-{day:02}");
        let seed = daily_seed(year, month, day);
        let realm_id = RealmId::ALL[((day_number as usize) - 1) % RealmId::ALL.len()];
        Self {
            year,
            month,
            day,
            day_number,
            date_str,
            seed,
            realm_id,
        }
    }

    pub fn today_utc() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            let d = js_sys::Date::new_0();
            let year = d.get_utc_full_year() as i32;
            let month = d.get_utc_month() + 1;
            let day = d.get_utc_date();
            Self::from_ymd(year, month, day)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let days = secs.div_euclid(86_400);
            let (year, month, day) = civil_from_days(days);
            Self::from_ymd(year, month, day)
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DailyStats {
    pub last_completed_date: String,
    pub streak: u32,
    pub completed_count: u32,
    pub best_secs: Option<u32>,
}

impl DailyStats {
    fn parse_date_days(s: &str) -> Option<i64> {
        let mut parts = s.split('-');
        let y: i32 = parts.next()?.parse().ok()?;
        let m: u32 = parts.next()?.parse().ok()?;
        let d: u32 = parts.next()?.parse().ok()?;
        Some(days_from_civil(y, m, d))
    }

    pub fn record_completion(&mut self, date_str: &str, elapsed_secs: u32) {
        if self.last_completed_date != date_str {
            let prev_days = Self::parse_date_days(&self.last_completed_date);
            let cur_days = Self::parse_date_days(date_str);
            let is_consecutive = match (prev_days, cur_days) {
                (Some(p), Some(c)) => c == p + 1,
                _ => false,
            };
            self.streak = if is_consecutive { self.streak + 1 } else { 1 };
            self.last_completed_date = date_str.to_string();
            self.completed_count += 1;
        }
        self.best_secs = Some(match self.best_secs {
            Some(prev) => prev.min(elapsed_secs),
            None => elapsed_secs,
        });
    }

    pub fn to_storage_string(&self) -> String {
        format!(
            "v=1\nlast={}\nstreak={}\ncount={}\nbest={}\n",
            self.last_completed_date,
            self.streak,
            self.completed_count,
            self.best_secs.map(|s| s.to_string()).unwrap_or_default(),
        )
    }

    pub fn from_storage_string(raw: &str) -> Self {
        let mut stats = Self::default();
        for line in raw.lines() {
            if let Some((k, v)) = line.trim().split_once('=') {
                match k {
                    "last" => stats.last_completed_date = v.to_string(),
                    "streak" => {
                        if let Ok(n) = v.parse::<u32>() {
                            stats.streak = n;
                        }
                    }
                    "count" => {
                        if let Ok(n) = v.parse::<u32>() {
                            stats.completed_count = n;
                        }
                    }
                    "best" => {
                        if !v.is_empty() {
                            stats.best_secs = v.parse::<u32>().ok();
                        }
                    }
                    _ => {}
                }
            }
        }
        stats
    }
}

pub fn format_share_card(daily: Option<&DailyChallenge>, realm_id: RealmId, state: &GameState) -> String {
    let header = match daily {
        Some(d) => format!("AETHERIUM Daily #{:03} — {} {}", d.day_number, realm_id.title(), realm_id.emoji()),
        None => format!("AETHERIUM Expedition — {} {}", realm_id.title(), realm_id.emoji()),
    };
    let tiles = format!(
        "{}{}{}{} {}",
        if state.foundry_solved { "🟧" } else { "⬛" },
        if state.conservatory_solved { "🟩" } else { "⬛" },
        if state.observatory_solved { "🟦" } else { "⬛" },
        if state.chrono_solved { "🟪" } else { "⬛" },
        if state.awakened { "🔓" } else { "🔒" },
    );
    format!(
        "{header}\nTime: {} | Hints: {} | Relics: {}/5\n{tiles}\nhttps://aetherium-508.pages.dev/",
        state.format_time(),
        state.hints_used,
        state.relics_found_count(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_seed_and_share_card_are_deterministic() {
        let (y, m, d) = civil_from_days(days_from_civil(2026, 12, 26));
        assert_eq!((y, m, d), (2026, 12, 26));

        let d1 = DailyChallenge::from_ymd(2026, 12, 26);
        let d2 = DailyChallenge::from_ymd(2026, 12, 26);
        let d3 = DailyChallenge::from_ymd(2026, 12, 27);
        assert_eq!(d1.day_number, 1);
        assert_eq!(d1.seed, d2.seed);
        assert_ne!(d1.seed, d3.seed);
        assert_eq!(d3.day_number, 2);
        assert_ne!(d1.realm_id, d3.realm_id);

        let mut st = GameState::with_seed(d1.seed);
        st.foundry_solved = true;
        st.conservatory_solved = true;
        st.observatory_solved = true;
        st.chrono_solved = true;
        st.awakened = true;
        st.elapsed_sec = 522.0;
        let card = format_share_card(Some(&d1), d1.realm_id, &st);
        assert!(card.contains("AETHERIUM Daily #001"));
        assert!(card.contains("08:42"));
        assert!(card.contains("🟧🟩🟦🟪 🔓"));
        assert!(card.contains("https://aetherium-508.pages.dev/"));

        let mut stats = DailyStats::default();
        stats.record_completion("2026-12-26", 522);
        stats.record_completion("2026-12-27", 480);
        let rt = DailyStats::from_storage_string(&stats.to_storage_string());
        assert_eq!(rt.streak, 2);
        assert_eq!(rt.completed_count, 2);
        assert_eq!(rt.best_secs, Some(480));
    }
}
