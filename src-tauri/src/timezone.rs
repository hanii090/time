use chrono::{DateTime, Local, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const ZONES_FILE: &str = "zones.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeZone {
    pub id: String,
    pub iana_name: String,
    pub display_name: String,
    pub order: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeInfo {
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
    pub date: String,
    pub is_daytime: bool,
    pub utc_offset: String,
}

pub struct TimeZoneManager {
    config_dir: PathBuf,
    zones: Vec<TimeZone>,
}

impl TimeZoneManager {
    pub fn new() -> Self {
        let config_dir = Self::get_config_dir();
        fs::create_dir_all(&config_dir).ok();

        let mut manager = TimeZoneManager {
            config_dir,
            zones: Vec::new(),
        };

        manager.load_zones();
        if manager.zones.is_empty() {
            manager.init_default_zones();
        }

        manager
    }

    fn get_config_dir() -> PathBuf {
        if let Some(home) = dirs_home() {
            home.join(".config").join("time-app")
        } else {
            PathBuf::from("./config")
        }
    }

    fn get_zones_file(&self) -> PathBuf {
        self.config_dir.join(ZONES_FILE)
    }

    fn load_zones(&mut self) {
        let path = self.get_zones_file();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(zones) = serde_json::from_str(&content) {
                self.zones = zones;
            }
        }
    }

    fn save_zones(&self) {
        let path = self.get_zones_file();
        if let Ok(json) = serde_json::to_string_pretty(&self.zones) {
            let _ = fs::write(&path, json);
        }
    }

    fn init_default_zones(&mut self) {
        let default_zones = vec![
            TimeZone {
                id: "1".to_string(),
                iana_name: "America/New_York".to_string(),
                display_name: "New York".to_string(),
                order: 0,
            },
            TimeZone {
                id: "2".to_string(),
                iana_name: "Europe/London".to_string(),
                display_name: "London".to_string(),
                order: 1,
            },
            TimeZone {
                id: "3".to_string(),
                iana_name: "Asia/Tokyo".to_string(),
                display_name: "Tokyo".to_string(),
                order: 2,
            },
            TimeZone {
                id: "4".to_string(),
                iana_name: "Australia/Sydney".to_string(),
                display_name: "Sydney".to_string(),
                order: 3,
            },
        ];

        self.zones = default_zones;
        self.save_zones();
    }

    pub fn get_all_zones(&self) -> Vec<TimeZone> {
        let mut zones = self.zones.clone();
        zones.sort_by_key(|z| z.order);
        zones
    }

    pub fn add_zone(&mut self, iana_name: String, display_name: String) -> Result<(), String> {
        // Validate IANA timezone name
        iana_name.parse::<Tz>().map_err(|_| "Invalid timezone name")?;

        let id = (self.zones.iter().map(|z| z.id.parse::<u32>().unwrap_or(0)).max().unwrap_or(0) + 1)
            .to_string();
        let order = self.zones.len();

        self.zones.push(TimeZone {
            id,
            iana_name,
            display_name,
            order,
        });

        self.save_zones();
        Ok(())
    }

    pub fn remove_zone(&mut self, zone_id: &str) -> Result<(), String> {
        self.zones.retain(|z| z.id != zone_id);
        // Rebuild order
        for (idx, zone) in self.zones.iter_mut().enumerate() {
            zone.order = idx;
        }
        self.save_zones();
        Ok(())
    }

    pub fn rename_zone(&mut self, zone_id: &str, new_name: String) -> Result<(), String> {
        if let Some(zone) = self.zones.iter_mut().find(|z| z.id == zone_id) {
            zone.display_name = new_name;
            self.save_zones();
            Ok(())
        } else {
            Err("Zone not found".to_string())
        }
    }

    pub fn reorder_zones(&mut self, zone_ids: Vec<String>) -> Result<(), String> {
        if zone_ids.len() != self.zones.len() {
            return Err("Invalid zone list".to_string());
        }

        let mut new_zones = Vec::new();
        for (order, zone_id) in zone_ids.iter().enumerate() {
            if let Some(mut zone) = self.zones.iter_mut().find(|z| z.id == zone_id).cloned() {
                zone.order = order;
                new_zones.push(zone);
            }
        }

        if new_zones.len() == self.zones.len() {
            self.zones = new_zones;
            self.save_zones();
            Ok(())
        } else {
            Err("Zone not found".to_string())
        }
    }

    pub fn get_time_for_zone(&self, zone_id: &str, time_offset_hours: i32) -> Result<TimeInfo, String> {
        let zone = self.zones.iter().find(|z| z.id == zone_id)
            .ok_or_else(|| "Zone not found".to_string())?;

        let tz: Tz = zone.iana_name.parse()
            .map_err(|_| "Invalid timezone".to_string())?;

        let now = Utc::now();
        let mut dt = now.with_timezone(&tz);

        // Apply time offset
        if time_offset_hours != 0 {
            dt = dt + chrono::Duration::hours(time_offset_hours as i64);
        }

        let hour = dt.hour();
        let is_daytime = hour >= 6 && hour < 18;

        let offset = tz.offset_utc(&dt.naive_utc());
        let offset_hours = offset.local_minus_utc() / 3600;
        let offset_minutes = (offset.local_minus_utc() % 3600) / 60;
        let utc_offset = if offset_hours >= 0 {
            if offset_minutes == 0 {
                format!("+{}", offset_hours)
            } else {
                format!("+{}:{:02}", offset_hours, offset_minutes)
            }
        } else {
            if offset_minutes == 0 {
                format!("{}", offset_hours)
            } else {
                format!("{}:{:02}", offset_hours, offset_minutes)
            }
        };

        Ok(TimeInfo {
            hours: hour,
            minutes: dt.minute(),
            seconds: dt.second(),
            date: dt.format("%a, %b %d").to_string(),
            is_daytime,
            utc_offset,
        })
    }

    pub fn get_local_time(&self, time_offset_hours: i32) -> TimeInfo {
        let now = Local::now();
        let mut dt = now;

        if time_offset_hours != 0 {
            dt = dt + chrono::Duration::hours(time_offset_hours as i64);
        }

        let hour = dt.hour();
        let is_daytime = hour >= 6 && hour < 18;

        TimeInfo {
            hours: hour,
            minutes: dt.minute(),
            seconds: dt.second(),
            date: dt.format("%a, %b %d").to_string(),
            is_daytime,
            utc_offset: "LOCAL".to_string(),
        }
    }
}

fn dirs_home() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var("USERPROFILE").ok().map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME").ok().map(PathBuf::from)
    }
}
