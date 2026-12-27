use chrono::{DateTime, Local, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const APP_VERSION: &str = "0.5.3";
pub const ROBLOX_PLACE_ID: &str = "606849621";
pub const DEFAULT_PITY_DELAY: f64 = 210.0;
pub const DEFAULT_MAX_PLAYERS: u32 = 25;
pub const MUFFIN_POLL_SECONDS: u64 = 5;
pub const CLIENT_CHECK_SECONDS: u64 = 2;
pub const AUTO_RETRY_SECONDS: f64 = 5.0;
pub const EARLY_EXIT_SECONDS: f64 = 60.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub setup_complete: bool,
    #[serde(default = "default_lang")]
    pub language: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub m3_expressive: bool,
    #[serde(default)]
    pub frosted_glass: bool,
    #[serde(default)]
    pub pity_cooldown_enabled: bool,
    #[serde(default = "default_pity_delay")]
    pub pity_delay: f64,
}

fn default_lang() -> String {
    "ru".to_string()
}

fn default_theme() -> String {
    "monochrome".to_string()
}

fn default_pity_delay() -> f64 {
    DEFAULT_PITY_DELAY
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            setup_complete: false,
            language: default_lang(),
            theme: default_theme(),
            m3_expressive: false,
            frosted_glass: false,
            pity_cooldown_enabled: false,
            pity_delay: DEFAULT_PITY_DELAY,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Robbery {
    pub name: String,
    pub marker: String,
    pub status_code: u8, // 1 = Open, 2 = In Robbery
    pub opening_time: String,
    pub job_id: String,
    pub source_id: String,
    pub total_players: Option<u32>,
    pub criminals: Option<u32>,
    pub cops: Option<u32>,
    #[allow(dead_code)]
    pub max_criminals: Option<u32>,
    pub server_full: bool,
    #[allow(dead_code)]
    pub timestamp: String,
    pub sort_ts: f64,
}

impl Robbery {
    pub fn joinable(&self) -> bool {
        !self.job_id.is_empty()
    }

    pub fn fallback_join_uri(&self) -> Option<String> {
        if self.job_id.is_empty() {
            return None;
        }
        Some(format!(
            "roblox://experiences/start?placeId={}&gameInstanceId={}",
            ROBLOX_PLACE_ID,
            urlencoding::encode(&self.job_id)
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinFilters {
    pub skip_full: bool,
    pub only_open: bool,
    pub player_count: bool,
    pub max_players: u32,
}

impl Default for JoinFilters {
    fn default() -> Self {
        Self {
            skip_full: false,
            only_open: false,
            player_count: false,
            max_players: DEFAULT_MAX_PLAYERS,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SessionTelemetry {
    pub launches: u32,
    pub last_launch_unix: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
}

pub fn robbery_name_by_id(id: &str) -> Option<&'static str> {
    match id {
        "1" => Some("Rising Bank"),
        "2" => Some("Jewelry Store"),
        "3" => Some("Museum"),
        "4" => Some("Power Plant"),
        "5" => Some("Passenger Train"),
        "6" => Some("Cargo Train"),
        "7" => Some("Cargo Ship"),
        "8" => Some("Cargo Plane"),
        "12" => Some("Bank Truck"),
        "14" => Some("Tomb"),
        "15" => Some("Casino"),
        "16" => Some("Mansion"),
        "17" => Some("Oil Rig"),
        _ => None,
    }
}

fn parse_u32(val: Option<&Value>) -> Option<u32> {
    let v = val?;
    if let Some(n) = v.as_u64() {
        return Some(n as u32);
    }
    if let Some(f) = v.as_f64() {
        return Some(f.max(0.0) as u32);
    }
    if let Some(s) = v.as_str() {
        return s.trim().parse::<u32>().ok();
    }
    None
}

pub fn is_server_full(criminals: Option<u32>, cops: Option<u32>) -> (bool, Option<u32>) {
    let Some(cops_n) = cops else {
        return (false, None);
    };
    let max_crim = 18u32.min(4 * (cops_n + 1));
    let full = criminals.map(|c| c >= max_crim).unwrap_or(false);
    (full, Some(max_crim))
}

fn muffin_status_code(val: Option<&Value>) -> u8 {
    let text = val
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if text.starts_with("open") {
        1
    } else if text == "in robbery" || text == "robbery in progress" {
        2
    } else {
        0
    }
}

pub fn parse_timestamp_sort(ts: &str) -> f64 {
    if ts.is_empty() {
        return 0.0;
    }
    if let Ok(num) = ts.parse::<f64>() {
        return num;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(ts) {
        return dt.timestamp() as f64 + (dt.timestamp_subsec_millis() as f64 / 1000.0);
    }
    0.0
}

pub fn format_opening_time(val: Option<&Value>) -> (String, String) {
    let Some(v) = val else {
        return ("—".to_string(), String::new());
    };
    if let Some(num) = v.as_f64() {
        let secs = num as i64;
        let formatted = Local
            .timestamp_opt(secs, 0)
            .single()
            .map(|dt| dt.format("%H:%M:%S").to_string())
            .unwrap_or_else(|| "—".to_string());
        return (formatted, secs.to_string());
    }
    let raw_str = if let Some(obj) = v.as_object() {
        obj.get("$date").and_then(|d| d.as_str()).unwrap_or("")
    } else {
        v.as_str().unwrap_or("")
    };
    let text = raw_str.trim();
    if text.is_empty() {
        return ("—".to_string(), String::new());
    }
    // Extract HH:MM:SS directly from ISO timestamp so clock matches provider.
    if let Some(pos) = text.find('T').or_else(|| text.find(' ')) {
        let rest = &text[pos + 1..];
        if rest.len() >= 8 && rest.as_bytes()[2] == b':' && rest.as_bytes()[5] == b':' {
            return (rest[..8].to_string(), text.to_string());
        }
    }
    if text.len() >= 8 && text.as_bytes()[2] == b':' && text.as_bytes()[5] == b':' {
        return (text[..8].to_string(), text.to_string());
    }
    ("—".to_string(), text.to_string())
}

/// Normalize MuffinHook `/export/servers` response (supports both new `Robberies`/`status` and legacy `RobberyData`/`Descs.Status`).
pub fn normalize_muffin_feed(data: &Value) -> Vec<Robbery> {
    let servers = if let Some(arr) = data.as_array() {
        arr
    } else if let Some(arr) = data.get("servers").and_then(|v| v.as_array()) {
        arr
    } else {
        return Vec::new();
    };

    let mut rows = Vec::with_capacity(servers.len() * 4);
    for server in servers {
        let Some(obj) = server.as_object() else {
            continue;
        };
        let info = obj.get("ServerInfo").and_then(|v| v.as_object());
        let job_id = info
            .and_then(|i| i.get("JobID"))
            .and_then(|v| v.as_str())
            .or_else(|| obj.get("jobId").and_then(|v| v.as_str()))
            .unwrap_or("")
            .to_string();

        let robberies = obj
            .get("Robberies")
            .and_then(|v| v.as_object())
            .or_else(|| obj.get("RobberyData").and_then(|v| v.as_object()));

        let (Some(rob_map), false) = (robberies, job_id.is_empty()) else {
            continue;
        };

        let criminals = parse_u32(info.and_then(|i| i.get("CrimCount")));
        let cops = parse_u32(info.and_then(|i| i.get("PoliceCount")));
        let total_players = match (criminals, cops) {
            (Some(c), Some(p)) => Some(c + p),
            _ => None,
        };
        let (server_full, max_criminals) = is_server_full(criminals, cops);
        let (opening_time, timestamp) = format_opening_time(obj.get("lastUpdated"));
        let sort_ts = parse_timestamp_sort(&timestamp);
        let source_id = obj
            .get("_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        for (robbery_id, entry) in rob_map {
            let Some(eobj) = entry.as_object() else {
                continue;
            };
            let raw_status = eobj.get("status").or_else(|| {
                eobj.get("Descs")
                    .and_then(|d| d.as_object())
                    .and_then(|d| d.get("Status"))
            });
            let code = muffin_status_code(raw_status);
            if code != 1 && code != 2 {
                continue;
            }
            let name = eobj
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .or_else(|| robbery_name_by_id(robbery_id).map(|s| s.to_string()))
                .unwrap_or_else(|| format!("Robbery {robbery_id}"));

            rows.push(Robbery {
                marker: name.clone(),
                name,
                status_code: code,
                opening_time: opening_time.clone(),
                job_id: job_id.clone(),
                source_id: source_id.clone(),
                total_players,
                criminals,
                cops,
                max_criminals,
                server_full,
                timestamp: timestamp.clone(),
                sort_ts,
            });
        }
    }

    // Sort newest first for clean dispatch scanning.
    rows.sort_by(|a, b| {
        b.sort_ts
            .partial_cmp(&a.sort_ts)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.name.cmp(&b.name))
    });
    rows
}

pub fn latest_for_marker<'a>(
    rows: &'a [Robbery],
    marker: &str,
    filters: &JoinFilters,
    exclude_job: &str,
) -> Option<&'a Robbery> {
    rows.iter()
        .filter(|row| {
            row.marker == marker
                && row.joinable()
                && (exclude_job.is_empty() || row.job_id != exclude_job)
                && !(filters.skip_full && row.server_full)
                && !(filters.only_open && row.status_code != 1)
                && !(filters.player_count
                    && row
                        .total_players
                        .map(|p| p > filters.max_players)
                        .unwrap_or(true))
        })
        .max_by(|a, b| {
            a.sort_ts
                .partial_cmp(&b.sort_ts)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_new_and_legacy_muffin_schemas() {
        let new_payload = json!([{
            "_id": "srv-1",
            "jobId": "job-1",
            "lastUpdated": "2026-12-27T10:20:30.100Z",
            "ServerInfo": {"CrimCount": 2, "PoliceCount": 1},
            "Robberies": {
                "4": {"id": 4, "status": "Open"},
                "3": {"id": 3, "status": "In Robbery"},
                "1": {"id": 1, "status": "Closed"}
            }
        }]);
        let rows = normalize_muffin_feed(&new_payload);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].opening_time, "10:20:30");
        assert_eq!(rows[0].total_players, Some(3));
        assert!(!rows[0].server_full);

        let legacy_payload = json!({"servers": [{
            "_id": "srv-2",
            "lastUpdated": "2026-11-22T12:34:56Z",
            "ServerInfo": {"JobID": "job-2", "CrimCount": 16, "PoliceCount": 3},
            "RobberyData": {"2": {"Descs": {"Status": "Open!"}}}
        }]});
        let legacy_rows = normalize_muffin_feed(&legacy_payload);
        assert_eq!(legacy_rows.len(), 1);
        assert_eq!(legacy_rows[0].name, "Jewelry Store");
        assert!(legacy_rows[0].server_full);
    }

    #[test]
    fn selects_newest_server_and_skips_excluded_job() {
        let payload = json!([
            {
                "_id": "s1",
                "lastUpdated": "2026-12-27T10:00:00Z",
                "ServerInfo": {"JobID": "old", "CrimCount": 2, "PoliceCount": 1},
                "Robberies": {"4": {"id": 4, "status": "Open"}}
            },
            {
                "_id": "s2",
                "lastUpdated": "2026-12-27T10:01:00Z",
                "ServerInfo": {"JobID": "new", "CrimCount": 2, "PoliceCount": 1},
                "Robberies": {"4": {"id": 4, "status": "Open"}}
            }
        ]);
        let rows = normalize_muffin_feed(&payload);
        let filters = JoinFilters::default();
        assert_eq!(
            latest_for_marker(&rows, "Power Plant", &filters, "")
                .unwrap()
                .job_id,
            "new"
        );
        assert_eq!(
            latest_for_marker(&rows, "Power Plant", &filters, "new")
                .unwrap()
                .job_id,
            "old"
        );
    }

    #[test]
    fn escapes_fallback_join_uri() {
        let row = Robbery {
            name: "Museum".into(),
            marker: "Museum".into(),
            status_code: 1,
            opening_time: "12:00:00".into(),
            job_id: "abc/123".into(),
            source_id: String::new(),
            total_players: Some(2),
            criminals: Some(1),
            cops: Some(1),
            max_criminals: Some(8),
            server_full: false,
            timestamp: String::new(),
            sort_ts: 0.0,
        };
        assert!(row
            .fallback_join_uri()
            .unwrap()
            .ends_with("gameInstanceId=abc%2F123"));
    }
}
