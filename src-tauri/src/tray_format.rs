use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrayConfig {
    pub enabled: bool,
    pub show_seconds: bool,
    pub use_12_hour: bool,
    pub format: TrayFormat,
    pub primary_zone_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrayFormat {
    /// "NY 2:30 PM"
    AbbreviationTime,
    /// "New York 2:30 PM"
    NameTime,
    /// "2:30 PM UTC-5"
    TimeOffset,
    /// "NY UTC-5"
    AbbreviationOffset,
}

impl TrayConfig {
    pub fn default() -> Self {
        TrayConfig {
            enabled: true,
            show_seconds: false,
            use_12_hour: true,
            format: TrayFormat::AbbreviationTime,
            primary_zone_id: None,
        }
    }
}

impl Default for TrayConfig {
    fn default() -> Self {
        Self::default()
    }
}

pub struct TrayText {
    pub tooltip: String,
    pub display_text: String,
}

pub fn format_time(hours: u32, minutes: u32, seconds: u32, use_12_hour: bool, show_seconds: bool) -> String {
    if use_12_hour {
        let (h, period) = if hours == 0 {
            (12, "AM")
        } else if hours < 12 {
            (hours, "AM")
        } else if hours == 12 {
            (12, "PM")
        } else {
            (hours - 12, "PM")
        };

        if show_seconds {
            format!("{:2}:{:02}:{:02} {}", h, minutes, seconds, period)
        } else {
            format!("{:2}:{:02} {}", h, minutes, period)
        }
    } else {
        if show_seconds {
            format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
        } else {
            format!("{:02}:{:02}", hours, minutes)
        }
    }
}

pub fn get_abbreviation(zone_name: &str) -> String {
    zone_name
        .split_whitespace()
        .map(|word| word.chars().next().unwrap_or(' '))
        .collect::<String>()
        .to_uppercase()
}

pub fn generate_tray_text(
    zone_name: &str,
    hours: u32,
    minutes: u32,
    seconds: u32,
    utc_offset: &str,
    config: &TrayConfig,
) -> TrayText {
    let time_str = format_time(hours, minutes, seconds, config.use_12_hour, config.show_seconds);

    let display_text = match &config.format {
        TrayFormat::AbbreviationTime => {
            let abbr = get_abbreviation(zone_name);
            format!("{} {}", abbr, time_str.trim())
        }
        TrayFormat::NameTime => {
            format!("{} {}", zone_name, time_str.trim())
        }
        TrayFormat::TimeOffset => {
            let offset = if utc_offset == "LOCAL" {
                "LOCAL".to_string()
            } else {
                format!("UTC{}", utc_offset)
            };
            format!("{} {}", time_str.trim(), offset)
        }
        TrayFormat::AbbreviationOffset => {
            let abbr = get_abbreviation(zone_name);
            let offset = if utc_offset == "LOCAL" {
                "LOCAL".to_string()
            } else {
                format!("UTC{}", utc_offset)
            };
            format!("{} {}", abbr, offset)
        }
    };

    let tooltip = if config.show_seconds {
        format!(
            "{}\n{}",
            zone_name,
            format_time(hours, minutes, seconds, config.use_12_hour, true)
        )
    } else {
        format!(
            "{}\n{} UTC{}",
            zone_name,
            format_time(hours, minutes, seconds, config.use_12_hour, false),
            utc_offset
        )
    };

    TrayText {
        tooltip,
        display_text,
    }
}
