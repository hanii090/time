use crate::calendar::CalendarEvent;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Event cache manager for storing/retrieving cached calendar events
pub struct EventCacheManager {
    cache_dir: PathBuf,
}

impl EventCacheManager {
    pub fn new() -> Self {
        let cache_dir = if let Some(home) = dirs::home_dir() {
            home.join(".cache").join("time-app")
        } else {
            PathBuf::from("./cache")
        };
        fs::create_dir_all(&cache_dir).ok();
        
        EventCacheManager { cache_dir }
    }
    
    fn get_cache_file(&self, source_id: &str) -> PathBuf {
        self.cache_dir.join(format!("{}_events.json", source_id))
    }
    
    pub fn save_events(&self, source_id: &str, events: &[CalendarEvent]) -> Result<(), String> {
        let path = self.get_cache_file(source_id);
        let json = serde_json::to_string_pretty(events)
            .map_err(|e| format!("Failed to serialize events: {}", e))?;
        fs::write(&path, json)
            .map_err(|e| format!("Failed to write cache: {}", e))?;
        Ok(())
    }
    
    pub fn load_events(&self, source_id: &str) -> Result<Vec<CalendarEvent>, String> {
        let path = self.get_cache_file(source_id);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let contents = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read cache: {}", e))?;
        serde_json::from_str(&contents)
            .map_err(|e| format!("Failed to parse cache: {}", e))
    }
    
    pub fn clear_events(&self, source_id: &str) -> Result<(), String> {
        let path = self.get_cache_file(source_id);
        if path.exists() {
            fs::remove_file(&path)
                .map_err(|e| format!("Failed to clear cache: {}", e))?;
        }
        Ok(())
    }
}

/// Load cached events from disk (called from notifications)
pub fn load_cached_events(source_id: &str) -> Result<Vec<CalendarEvent>, String> {
    let cache_manager = EventCacheManager::new();
    cache_manager.load_events(source_id)
}

/// Trait for calendar providers
#[async_trait::async_trait]
pub trait CalendarProvider: Send + Sync {
    async fn fetch_events(
        &self,
        access_token: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<Vec<CalendarEvent>, String>;

    fn get_provider_name(&self) -> &str;
}

/// Microsoft Graph API calendar provider
pub struct MicrosoftGraphProvider;

impl MicrosoftGraphProvider {
    const GRAPH_API_URL: &'static str = "https://graph.microsoft.com/v1.0";

    pub async fn fetch_events(
        access_token: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<Vec<CalendarEvent>, String> {
        let client = reqwest::Client::new();
        
        let filter = format!(
            "start/dateTime ge '{}' and end/dateTime le '{}'",
            start_time.to_rfc3339(),
            end_time.to_rfc3339()
        );

        let url = format!(
            "{}/me/calendarview?$filter={}&$top=50",
            Self::GRAPH_API_URL,
            urlencoding::encode(&filter)
        );

        let response = client
            .get(&url)
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await
            .map_err(|e| format!("Failed to fetch events: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("API error: {}", response.status()));
        }

        let graph_response: MicrosoftGraphResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let events = graph_response
            .value
            .into_iter()
            .map(|event| CalendarEvent {
                id: event.id,
                title: event.subject,
                description: event.body_preview.unwrap_or_default(),
                start_time: event.start.date_time,
                end_time: event.end.date_time,
                timezone: event.start.time_zone.unwrap_or_else(|| "UTC".to_string()),
                is_all_day: event.is_all_day,
                calendar_id: "microsoft-graph".to_string(),
                calendar_name: "Microsoft Outlook".to_string(),
            })
            .collect();

        Ok(events)
    }
}

/// Google Calendar API provider
pub struct GoogleCalendarProvider;

impl GoogleCalendarProvider {
    const CALENDAR_API_URL: &'static str = "https://www.googleapis.com/calendar/v3";

    pub async fn fetch_events(
        access_token: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<Vec<CalendarEvent>, String> {
        let client = reqwest::Client::new();

        let url = format!(
            "{}/calendars/primary/events?timeMin={}&timeMax={}&maxResults=50&singleEvents=true",
            Self::CALENDAR_API_URL,
            urlencoding::encode(&start_time.to_rfc3339()),
            urlencoding::encode(&end_time.to_rfc3339())
        );

        let response = client
            .get(&url)
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await
            .map_err(|e| format!("Failed to fetch events: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("API error: {}", response.status()));
        }

        let google_response: GoogleCalendarResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let events = google_response
            .items
            .unwrap_or_default()
            .into_iter()
            .map(|event| {
                let (start_time, timezone) = if let Some(start) = &event.start {
                    (
                        start.date_time.clone().unwrap_or_else(|| start.date.clone().unwrap_or_default()),
                        start.time_zone.clone().unwrap_or_else(|| "UTC".to_string()),
                    )
                } else {
                    ("".to_string(), "UTC".to_string())
                };

                let end_time = if let Some(end) = &event.end {
                    end.date_time.clone().unwrap_or_else(|| end.date.clone().unwrap_or_default())
                } else {
                    "".to_string()
                };

                CalendarEvent {
                    id: event.id,
                    title: event.summary.unwrap_or_else(|| "(No title)".to_string()),
                    description: event.description.unwrap_or_default(),
                    start_time,
                    end_time,
                    timezone,
                    is_all_day: event.start.as_ref().map(|s| s.date.is_some()).unwrap_or(false),
                    calendar_id: "google-calendar".to_string(),
                    calendar_name: "Google Calendar".to_string(),
                }
            })
            .collect();

        Ok(events)
    }
}

/// Local ICS file provider
pub struct LocalIcsProvider;

impl LocalIcsProvider {
    pub fn load_from_file(file_path: &str) -> Result<Vec<CalendarEvent>, String> {
        use std::fs;

        let content = fs::read_to_string(file_path)
            .map_err(|e| format!("Failed to read ICS file: {}", e))?;

        Self::parse_ics(&content)
    }

    fn parse_ics(content: &str) -> Result<Vec<CalendarEvent>, String> {
        // Simple ICS parser - for production, use a proper library
        let mut events = Vec::new();
        let mut current_event: Option<IcsEvent> = None;

        for line in content.lines() {
            if line.starts_with("BEGIN:VEVENT") {
                current_event = Some(IcsEvent::default());
            } else if line.starts_with("END:VEVENT") {
                if let Some(event) = current_event.take() {
                    if !event.summary.is_empty() {
                        events.push(CalendarEvent {
                            id: uuid::Uuid::new_v4().to_string(),
                            title: event.summary,
                            description: event.description,
                            start_time: event.dtstart,
                            end_time: event.dtend,
                            timezone: "UTC".to_string(),
                            is_all_day: false,
                            calendar_id: "local-ics".to_string(),
                            calendar_name: "Local Calendar".to_string(),
                        });
                    }
                }
            } else if let Some(ref mut event) = current_event {
                if let Some(summary) = line.strip_prefix("SUMMARY:") {
                    event.summary = summary.to_string();
                } else if let Some(desc) = line.strip_prefix("DESCRIPTION:") {
                    event.description = desc.to_string();
                } else if let Some(start) = line.strip_prefix("DTSTART") {
                    event.dtstart = Self::parse_date(start);
                } else if let Some(end) = line.strip_prefix("DTEND") {
                    event.dtend = Self::parse_date(end);
                }
            }
        }

        Ok(events)
    }

    fn parse_date(date_str: &str) -> String {
        // Simple date parser - handles DTSTART:20240101T120000Z format
        if let Some(date_part) = date_str.split(':').last() {
            date_part.to_string()
        } else {
            Utc::now().to_rfc3339()
        }
    }
}

#[derive(Default)]
struct IcsEvent {
    summary: String,
    description: String,
    dtstart: String,
    dtend: String,
}

// Microsoft Graph API response structures
#[derive(Debug, Deserialize)]
struct MicrosoftGraphResponse {
    value: Vec<MicrosoftGraphEvent>,
}

#[derive(Debug, Deserialize)]
struct MicrosoftGraphEvent {
    id: String,
    subject: String,
    #[serde(default)]
    body_preview: Option<String>,
    start: MicrosoftDateTime,
    end: MicrosoftDateTime,
    #[serde(default)]
    is_all_day: bool,
}

#[derive(Debug, Deserialize)]
struct MicrosoftDateTime {
    #[serde(rename = "dateTime")]
    date_time: String,
    #[serde(rename = "timeZone")]
    time_zone: Option<String>,
}

// Google Calendar API response structures
#[derive(Debug, Deserialize)]
struct GoogleCalendarResponse {
    items: Option<Vec<GoogleCalendarEvent>>,
}

#[derive(Debug, Deserialize)]
struct GoogleCalendarEvent {
    id: String,
    summary: Option<String>,
    description: Option<String>,
    start: Option<GoogleDateTime>,
    end: Option<GoogleDateTime>,
}

#[derive(Debug, Deserialize)]
struct GoogleDateTime {
    #[serde(rename = "dateTime")]
    date_time: Option<String>,
    date: Option<String>,
    #[serde(rename = "timeZone")]
    time_zone: Option<String>,
}
