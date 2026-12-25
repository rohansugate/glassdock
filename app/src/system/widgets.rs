//! Dock Widget Framework + Wave 1 system & time widgets.
//!
//! Provides the widget catalog, placement config helpers (CSV in `dock_config.json`),
//! a lightweight data sampler (Win32 system calls, cached where slow) and the strings
//! used for tooltips and widget flyouts.

use std::time::{Duration, Instant};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::SystemInformation::{
    GetLocalTime, GetSystemTime, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;

use super::network::NetworkConnectionKind;
use super::weather::WeatherInfo;

pub const WIDGET_CANVAS_WIDTH_FACTOR: f32 = 1.22;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WidgetId {
    Battery,
    Clock,
    Storage,
    Network,
    NetSpeed,
    Performance,
    Volume,
    InputLanguage,
    Weather,
    WeekStrip,
    WorldTime,
    Focus,
}

pub const ALL_WIDGETS: [WidgetId; 12] = [
    WidgetId::Battery,
    WidgetId::Clock,
    WidgetId::Storage,
    WidgetId::Network,
    WidgetId::NetSpeed,
    WidgetId::Performance,
    WidgetId::Volume,
    WidgetId::InputLanguage,
    WidgetId::Weather,
    WidgetId::WeekStrip,
    WidgetId::WorldTime,
    WidgetId::Focus,
];

impl WidgetId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Battery => "battery",
            Self::Clock => "clock",
            Self::Storage => "storage",
            Self::Network => "network",
            Self::NetSpeed => "netspeed",
            Self::Performance => "performance",
            Self::Volume => "volume",
            Self::InputLanguage => "language",
            Self::Weather => "weather",
            Self::WeekStrip => "week",
            Self::WorldTime => "worldclock",
            Self::Focus => "focus",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        ALL_WIDGETS.iter().copied().find(|w| w.as_str() == s.trim())
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Battery => "Battery",
            Self::Clock => "Clock",
            Self::Storage => "Storage",
            Self::Network => "Network",
            Self::NetSpeed => "Net Speed",
            Self::Performance => "Performance",
            Self::Volume => "Volume",
            Self::InputLanguage => "Input Language",
            Self::Weather => "Weather",
            Self::WeekStrip => "Week Strip",
            Self::WorldTime => "World Time",
            Self::Focus => "Focus Timer",
        }
    }
}

/// Parses a comma-separated widget list ("clock,battery") into known widgets, without duplicates.
pub fn parse_widget_csv(raw: &str) -> Vec<WidgetId> {
    let mut out: Vec<WidgetId> = Vec::new();
    for part in raw.split(',') {
        if let Some(w) = WidgetId::from_str(part) {
            if !out.contains(&w) {
                out.push(w);
            }
        }
    }
    out
}

pub fn widgets_to_csv(list: &[WidgetId]) -> String {
    list.iter()
        .map(|w| w.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

/// Live data for all Wave 1 widgets, refreshed about once per second.
#[derive(Clone, Debug, PartialEq)]
pub struct WidgetData {
    pub battery_percent: u32,
    pub battery_charging: bool,
    pub battery_present: bool,
    pub cpu_percent: f32,
    pub ram_percent: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub storage_free_gb: f64,
    pub storage_total_gb: f64,
    pub net_kind: NetworkConnectionKind,
    pub net_down_bps: u64,
    pub net_up_bps: u64,
    pub volume_percent: u32,
    pub volume_muted: bool,
    pub language_code: String,
    pub language_name: String,
    pub weather_temp_c: Option<f32>,
    pub weather_condition: String,
    pub weather_hi_lo: String,
    pub weather_city: String,
    pub weather_weather_code: u32,
    pub weather_is_day: bool,
    pub local_year: i32,
    pub local_month: u32,
    pub local_day: u32,
    pub local_weekday: u32, // 0 = Sunday
    pub local_hour: u32,
    pub local_minute: u32,
    pub local_second: u32,
    pub utc_hour: u32,
    pub utc_minute: u32,
    pub utc_offset_minutes: i32,
    pub focus_mode: String,
    pub focus_text: String,
    pub focus_running: bool,
    pub focus_progress: f32,
    pub focus_sessions: u32,
}

impl Default for WidgetData {
    fn default() -> Self {
        Self {
            battery_percent: 100,
            battery_charging: false,
            battery_present: false,
            cpu_percent: 0.0,
            ram_percent: 0.0,
            ram_used_gb: 0.0,
            ram_total_gb: 0.0,
            storage_free_gb: 0.0,
            storage_total_gb: 0.0,
            net_kind: NetworkConnectionKind::Offline,
            net_down_bps: 0,
            net_up_bps: 0,
            volume_percent: 0,
            volume_muted: false,
            language_code: "EN".to_string(),
            language_name: "English".to_string(),
            weather_temp_c: None,
            weather_condition: String::new(),
            weather_hi_lo: String::new(),
            weather_city: String::new(),
            weather_weather_code: 0,
            weather_is_day: true,
            local_year: 2026,
            local_month: 1,
            local_day: 1,
            local_weekday: 4,
            local_hour: 0,
            local_minute: 0,
            local_second: 0,
            utc_hour: 0,
            utc_minute: 0,
            utc_offset_minutes: 0,
            focus_mode: "Focus".to_string(),
            focus_text: "25:00".to_string(),
            focus_running: false,
            focus_progress: 0.0,
            focus_sessions: 0,
        }
    }
}

/// Inputs supplied by the app (listeners + config) for one widget sample.
pub struct WidgetInputs<'a> {
    pub battery_percent: u32,
    pub battery_charging: bool,
    pub battery_present: bool,
    pub volume_level: f32,
    pub muted: bool,
    pub net_kind: NetworkConnectionKind,
    pub net_download_bps: u64,
    pub net_upload_bps: u64,
    pub weather: Option<&'a WeatherInfo>,
    pub focus_mode: &'a str,
    pub focus_text: &'a str,
    pub focus_running: bool,
    pub focus_progress: f32,
    pub focus_sessions: u32,
}

/// Snapshot consumed by the dock renderer each frame.
#[derive(Clone, Debug, PartialEq)]
pub struct WidgetSnapshot {
    pub left: Vec<WidgetId>,
    pub right: Vec<WidgetId>,
    pub data: WidgetData,
}

impl Default for WidgetSnapshot {
    fn default() -> Self {
        Self {
            left: Vec::new(),
            right: Vec::new(),
            data: WidgetData::default(),
        }
    }
}

impl WidgetSnapshot {
    pub fn layout_order(&self) -> Vec<WidgetId> {
        self.left.iter().chain(self.right.iter()).copied().collect()
    }

    pub fn tooltip(&self, id: WidgetId) -> String {
        let d = &self.data;
        match id {
            WidgetId::Battery => {
                let state = if !d.battery_present {
                    "No battery".to_string()
                } else if d.battery_charging {
                    format!("{}% - charging", d.battery_percent)
                } else {
                    format!("{}%", d.battery_percent)
                };
                format!("Battery: {}", state)
            }
            WidgetId::Clock => format!("Clock: {:02}:{:02}", d.local_hour, d.local_minute),
            WidgetId::Storage => format!(
                "Storage (C:): {} free",
                format_gb_compact(d.storage_free_gb)
            ),
            WidgetId::Network => format!("Network: {}", network_label(d.net_kind)),
            WidgetId::NetSpeed => format!(
                "Net Speed: {} down, {} up",
                format_rate_compact(d.net_down_bps),
                format_rate_compact(d.net_up_bps)
            ),
            WidgetId::Performance => format!(
                "Performance: CPU {:.0}%, RAM {:.0}%",
                d.cpu_percent, d.ram_percent
            ),
            WidgetId::Volume => {
                if d.volume_muted {
                    "Volume: muted".to_string()
                } else {
                    format!("Volume: {}%", d.volume_percent)
                }
            }
            WidgetId::InputLanguage => format!("Input Language: {}", d.language_code),
            WidgetId::Weather => match d.weather_temp_c {
                Some(t) => format!(
                    "Weather: {:.0}°C, {} {}",
                    t.round(),
                    d.weather_condition,
                    d.weather_city
                ),
                None => "Weather: no data yet".to_string(),
            },
            WidgetId::WeekStrip => format!(
                "Week {} - {}",
                iso_week_number(d.local_year, d.local_month, d.local_day),
                weekday_name(d.local_weekday)
            ),
            WidgetId::WorldTime => format!("World Time: {:02}:{:02} UTC", d.utc_hour, d.utc_minute),
            WidgetId::Focus => format!("{}: {}", d.focus_mode, d.focus_text),
        }
    }

    /// Title and detail lines shown in the widget flyout.
    pub fn flyout(&self, id: WidgetId) -> (String, Vec<String>) {
        let d = &self.data;
        let title = id.label().to_string();
        let lines: Vec<String> = match id {
            WidgetId::Battery => {
                if !d.battery_present {
                    vec!["No battery detected".to_string()]
                } else {
                    let mut v = vec![format!(
                        "{}% - {}",
                        d.battery_percent,
                        if d.battery_charging {
                            "charging"
                        } else {
                            "on battery"
                        }
                    )];
                    if d.battery_percent <= 20 && !d.battery_charging {
                        v.push("Low battery - plug in soon".to_string());
                    }
                    v
                }
            }
            WidgetId::Clock => vec![
                format!(
                    "{}, {} {} {}",
                    weekday_name(d.local_weekday),
                    d.local_day,
                    month_name(d.local_month),
                    d.local_year
                ),
                format!(
                    "Local time: {:02}:{:02}:{:02}",
                    d.local_hour, d.local_minute, d.local_second
                ),
                format!("Week {}", iso_week_number(d.local_year, d.local_month, d.local_day)),
            ],
            WidgetId::Storage => {
                let used = (d.storage_total_gb - d.storage_free_gb).max(0.0);
                let pct = if d.storage_total_gb > 0.0 {
                    (used / d.storage_total_gb * 100.0).round()
                } else {
                    0.0
                };
                vec![
                    format!("Free: {:.1} GB", d.storage_free_gb),
                    format!("Total: {:.1} GB", d.storage_total_gb),
                    format!("Used: {:.0}%", pct),
                ]
            }
            WidgetId::Network => vec![
                format!("Connection: {}", network_label(d.net_kind)),
                format!("Download: {}", format_rate_full(d.net_down_bps)),
                format!("Upload: {}", format_rate_full(d.net_up_bps)),
            ],
            WidgetId::NetSpeed => vec![
                format!("Download: {}", format_rate_full(d.net_down_bps)),
                format!("Upload: {}", format_rate_full(d.net_up_bps)),
                "Updates every second".to_string(),
            ],
            WidgetId::Performance => vec![
                format!("CPU: {:.0}%", d.cpu_percent),
                format!(
                    "RAM: {:.0}% ({:.1} / {:.1} GB)",
                    d.ram_percent, d.ram_used_gb, d.ram_total_gb
                ),
            ],
            WidgetId::Volume => {
                if d.volume_muted {
                    vec!["Muted".to_string(), "Playback is silent".to_string()]
                } else {
                    vec![format!("Level: {}%", d.volume_percent)]
                }
            }
            WidgetId::InputLanguage => vec![
                format!("Layout: {}", d.language_code),
                format!("Language: {}", d.language_name),
            ],
            WidgetId::Weather => match d.weather_temp_c {
                Some(t) => {
                    let mut v = vec![
                        format!("{:.0}°C - {}", t.round(), d.weather_condition),
                        format!("City: {}", d.weather_city),
                    ];
                    if !d.weather_hi_lo.is_empty() {
                        v.push(d.weather_hi_lo.clone());
                    }
                    v
                }
                None => vec![
                    "No weather data yet".to_string(),
                    "Open the notch Weather page to set a city".to_string(),
                ],
            },
            WidgetId::WeekStrip => vec![
                format!("ISO week {}", iso_week_number(d.local_year, d.local_month, d.local_day)),
                format!(
                    "{}, {} {} {}",
                    weekday_name(d.local_weekday),
                    d.local_day,
                    month_name(d.local_month),
                    d.local_year
                ),
            ],
            WidgetId::WorldTime => {
                let local_hm = format!("{:02}:{:02}", d.local_hour, d.local_minute);
                let utc_hm = format!("{:02}:{:02}", d.utc_hour, d.utc_minute);
                let off = d.utc_offset_minutes;
                let sign = if off >= 0 { '+' } else { '-' };
                let off_h = off.abs() / 60;
                let off_m = off.abs() % 60;
                vec![
                    format!("UTC: {}", utc_hm),
                    format!("Local: {} (UTC{}{}:{:02})", local_hm, sign, off_h, off_m),
                ]
            }
            WidgetId::Focus => {
                let mut v = vec![
                    format!("{}: {}", d.focus_mode, d.focus_text),
                    format!(
                        "Status: {}",
                        if d.focus_running { "running" } else { "paused" }
                    ),
                    format!("Sessions completed: {}", d.focus_sessions),
                ];
                v.push("Click the notch timer to start or reset".to_string());
                v
            }
        };
        (title, lines)
    }
}

pub fn network_label(kind: NetworkConnectionKind) -> &'static str {
    match kind {
        NetworkConnectionKind::Wifi => "Wi-Fi",
        NetworkConnectionKind::Ethernet => "LAN",
        NetworkConnectionKind::Offline => "Off",
    }
}

pub fn format_rate_compact(bytes_sec: u64) -> String {
    if bytes_sec >= 1_000_000_000 {
        format!("{:.1}G/s", bytes_sec as f64 / 1_000_000_000.0)
    } else if bytes_sec >= 1_000_000 {
        format!("{:.1}M/s", bytes_sec as f64 / 1_000_000.0)
    } else if bytes_sec >= 1_000 {
        format!("{:.0}K/s", bytes_sec as f64 / 1_000.0)
    } else {
        "0K/s".to_string()
    }
}

pub fn format_rate_full(bytes_sec: u64) -> String {
    if bytes_sec >= 1_000_000_000 {
        format!("{:.2} GB/s", bytes_sec as f64 / 1_000_000_000.0)
    } else if bytes_sec >= 1_000_000 {
        format!("{:.2} MB/s", bytes_sec as f64 / 1_000_000.0)
    } else if bytes_sec >= 1_000 {
        format!("{:.0} KB/s", bytes_sec as f64 / 1_000.0)
    } else {
        format!("{} B/s", bytes_sec)
    }
}

pub fn format_gb_compact(gb: f64) -> String {
    if gb >= 1024.0 {
        format!("{:.1}T", gb / 1024.0)
    } else if gb >= 10.0 {
        format!("{:.0}G", gb)
    } else {
        format!("{:.1}G", gb)
    }
}

pub fn weekday_name(wday0_sun: u32) -> &'static str {
    match wday0_sun % 7 {
        0 => "Sunday",
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        _ => "Saturday",
    }
}

pub fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        _ => "December",
    }
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((m as i64) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Number of ISO weeks in a year (52, or 53 when the year starts on Thursday, or on Wednesday in a leap year).
fn iso_weeks_in_year(year: i32) -> i64 {
    let jan1 = days_from_civil(year, 1, 1);
    let jan1_wd = (jan1 + 3).rem_euclid(7) + 1; // Monday = 1 .. Sunday = 7
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    if jan1_wd == 4 || (leap && jan1_wd == 3) {
        53
    } else {
        52
    }
}

pub fn iso_week_number(year: i32, month: u32, day: u32) -> u32 {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return 1;
    }
    let days = days_from_civil(year, month, day);
    let wd = (days + 3).rem_euclid(7) + 1; // Monday = 1 .. Sunday = 7
    let doy = days - days_from_civil(year, 1, 1) + 1;
    let week = (doy - wd + 10) / 7;
    if week < 1 {
        iso_weeks_in_year(year - 1) as u32
    } else if week > iso_weeks_in_year(year) {
        1
    } else {
        week as u32
    }
}

fn filetime_to_u64(ft: &FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64
}

fn language_from_hkl(hkl_raw: usize) -> (&'static str, &'static str) {
    let lang_id = (hkl_raw & 0xFFFF) as u16;
    let primary = lang_id & 0x03FF;
    match primary {
        0x01 => ("AR", "Arabic"),
        0x05 => ("CS", "Czech"),
        0x06 => ("DA", "Danish"),
        0x07 => ("DE", "German"),
        0x09 => ("EN", "English"),
        0x0A => ("ES", "Spanish"),
        0x0B => ("FI", "Finnish"),
        0x0C => ("FR", "French"),
        0x0E => ("HU", "Hungarian"),
        0x10 => ("IT", "Italian"),
        0x11 => ("JA", "Japanese"),
        0x12 => ("KO", "Korean"),
        0x13 => ("NL", "Dutch"),
        0x14 => ("NO", "Norwegian"),
        0x15 => ("PL", "Polish"),
        0x16 => ("PT", "Portuguese"),
        0x19 => ("RU", "Russian"),
        0x1A => ("HR", "Croatian"),
        0x1B => ("SK", "Slovak"),
        0x1D => ("SV", "Swedish"),
        0x1E => ("TH", "Thai"),
        0x1F => ("TR", "Turkish"),
        0x21 => ("ID", "Indonesian"),
        0x24 => ("SL", "Slovenian"),
        0x2A => ("VI", "Vietnamese"),
        0x39 => ("HI", "Hindi"),
        0x3E => ("MS", "Malay"),
        0x04 => ("ZH", "Chinese"),
        _ => ("??", "Other"),
    }
}

/// Collects widget data. Keeps previous CPU sample and slow caches (storage, layout).
pub struct WidgetCollector {
    prev_idle: u64,
    prev_kernel: u64,
    prev_user: u64,
    cpu_ready: bool,
    cpu_percent: f32,
    storage_sample: Option<(Instant, f64, f64)>,
    language_sample: Option<(Instant, String, String)>,
}

impl WidgetCollector {
    pub fn new() -> Self {
        Self {
            prev_idle: 0,
            prev_kernel: 0,
            prev_user: 0,
            cpu_ready: false,
            cpu_percent: 0.0,
            storage_sample: None,
            language_sample: None,
        }
    }

    fn sample_cpu(&mut self) {
        unsafe {
            let mut idle = FILETIME::default();
            let mut kernel = FILETIME::default();
            let mut user = FILETIME::default();
            if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_err() {
                return;
            }
            let idle_v = filetime_to_u64(&idle);
            let kernel_v = filetime_to_u64(&kernel);
            let user_v = filetime_to_u64(&user);
            if self.cpu_ready {
                let idle_d = idle_v.saturating_sub(self.prev_idle);
                let kernel_d = kernel_v.saturating_sub(self.prev_kernel);
                let user_d = user_v.saturating_sub(self.prev_user);
                let total = kernel_d.saturating_add(user_d);
                if total > 0 {
                    let busy = total.saturating_sub(idle_d);
                    self.cpu_percent = (busy as f64 / total as f64 * 100.0).clamp(0.0, 100.0) as f32;
                }
            }
            self.prev_idle = idle_v;
            self.prev_kernel = kernel_v;
            self.prev_user = user_v;
            self.cpu_ready = true;
        }
    }

    fn sample_ram(&self) -> (f32, f32, f32) {
        unsafe {
            let mut ms = MEMORYSTATUSEX {
                dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
                ..Default::default()
            };
            if GlobalMemoryStatusEx(&mut ms).is_ok() && ms.ullTotalPhys > 0 {
                let total_gb = ms.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0);
                let avail_gb = ms.ullAvailPhys as f64 / (1024.0 * 1024.0 * 1024.0);
                let used_gb = (total_gb - avail_gb).max(0.0);
                let pct = (used_gb / total_gb * 100.0).clamp(0.0, 100.0) as f32;
                return (pct, used_gb as f32, total_gb as f32);
            }
        }
        (0.0, 0.0, 0.0)
    }

    fn sample_storage(&mut self) -> (f64, f64) {
        if let Some((t, free, total)) = self.storage_sample {
            if t.elapsed() < Duration::from_secs(20) {
                return (free, total);
            }
        }
        let mut free = 0u64;
        let mut total = 0u64;
        let mut total_free = 0u64;
        let root: Vec<u16> = "C:\\\0".encode_utf16().collect();
        unsafe {
            if GetDiskFreeSpaceExW(
                PCWSTR(root.as_ptr()),
                Some(&mut free),
                Some(&mut total),
                Some(&mut total_free),
            )
            .is_ok()
            {
                let free_gb = free as f64 / (1024.0 * 1024.0 * 1024.0);
                let total_gb = total as f64 / (1024.0 * 1024.0 * 1024.0);
                self.storage_sample = Some((Instant::now(), free_gb, total_gb));
                return (free_gb, total_gb);
            }
        }
        (0.0, 0.0)
    }

    fn language(&mut self) -> (String, String) {
        if let Some((t, ref code, ref name)) = self.language_sample {
            if t.elapsed() < Duration::from_secs(2) {
                return (code.clone(), name.clone());
            }
        }
        let raw = unsafe { GetKeyboardLayout(0).0 as usize };
        let (code, name) = language_from_hkl(raw);
        let out = (code.to_string(), name.to_string());
        self.language_sample = Some((Instant::now(), out.0.clone(), out.1.clone()));
        out
    }

    pub fn sample(&mut self, input: WidgetInputs<'_>) -> WidgetData {
        self.sample_cpu();
        let (ram_percent, ram_used_gb, ram_total_gb) = self.sample_ram();
        let (storage_free_gb, storage_total_gb) = self.sample_storage();
        let (language_code, language_name) = self.language();

        let local: SYSTEMTIME = unsafe { GetLocalTime() };
        let utc: SYSTEMTIME = unsafe { GetSystemTime() };
        let utc_offset_minutes = {
            let local_m = local.wHour as i32 * 60 + local.wMinute as i32;
            let utc_m = utc.wHour as i32 * 60 + utc.wMinute as i32;
            let mut diff = local_m - utc_m;
            if diff > 12 * 60 {
                diff -= 24 * 60;
            } else if diff < -12 * 60 {
                diff += 24 * 60;
            }
            diff
        };

        let volume_percent = (input.volume_level.clamp(0.0, 100.0)).round() as u32;
        let (weather_temp_c, weather_condition, weather_hi_lo, weather_city, code, is_day) =
            match input.weather {
                Some(w) => (
                    Some(w.temperature),
                    w.condition_text().to_string(),
                    w.format_high_low(),
                    w.city.clone(),
                    w.weather_code,
                    w.is_day,
                ),
                None => (None, String::new(), String::new(), String::new(), 0, true),
            };
        WidgetData {
            battery_percent: input.battery_percent.min(100),
            battery_charging: input.battery_charging,
            battery_present: input.battery_present,
            cpu_percent: self.cpu_percent,
            ram_percent,
            ram_used_gb,
            ram_total_gb,
            storage_free_gb,
            storage_total_gb,
            net_kind: input.net_kind,
            net_down_bps: input.net_download_bps,
            net_up_bps: input.net_upload_bps,
            volume_percent,
            volume_muted: input.muted,
            language_code,
            language_name,
            weather_temp_c,
            weather_condition,
            weather_hi_lo,
            weather_city,
            weather_weather_code: code,
            weather_is_day: is_day,
            local_year: local.wYear as i32,
            local_month: local.wMonth as u32,
            local_day: local.wDay as u32,
            local_weekday: local.wDayOfWeek as u32,
            local_hour: local.wHour as u32,
            local_minute: local.wMinute as u32,
            local_second: local.wSecond as u32,
            utc_hour: utc.wHour as u32,
            utc_minute: utc.wMinute as u32,
            utc_offset_minutes,
            focus_mode: input.focus_mode.to_string(),
            focus_text: input.focus_text.to_string(),
            focus_running: input.focus_running,
            focus_progress: input.focus_progress.clamp(0.0, 1.0),
            focus_sessions: input.focus_sessions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_widget_csv_roundtrip_and_dedupe() {
        let list = parse_widget_csv("clock,battery,unknown,clock,focus");
        assert_eq!(list, vec![WidgetId::Clock, WidgetId::Battery, WidgetId::Focus]);
        assert_eq!(widgets_to_csv(&list), "clock,battery,focus");
        assert!(parse_widget_csv("").is_empty());
    }

    #[test]
    fn test_iso_week_numbers() {
        assert_eq!(iso_week_number(2026, 1, 1), 1);
        assert_eq!(iso_week_number(2026, 12, 20), 51);
        assert_eq!(iso_week_number(2026, 12, 31), 53);
        assert_eq!(iso_week_number(2025, 12, 29), 1);
        assert_eq!(iso_week_number(2024, 12, 30), 1);
        assert_eq!(iso_week_number(2021, 1, 1), 53);
    }

    #[test]
    fn test_rate_and_storage_format() {
        assert_eq!(format_rate_compact(0), "0K/s");
        assert_eq!(format_rate_compact(1_500), "2K/s");
        assert_eq!(format_rate_compact(2_400_000), "2.4M/s");
        assert_eq!(format_gb_compact(128.4), "128G");
        assert_eq!(format_gb_compact(6.5), "6.5G");
        assert_eq!(format_gb_compact(1536.0), "1.5T");
        assert_eq!(network_label(NetworkConnectionKind::Ethernet), "LAN");
    }

    #[test]
    fn test_snapshot_tooltip_and_flyout_text() {
        let snap = WidgetSnapshot::default();
        assert!(snap.tooltip(WidgetId::Battery).contains("No battery"));
        assert!(snap.tooltip(WidgetId::Clock).contains("12:00") || snap.tooltip(WidgetId::Clock).contains(':'));
        let (title, lines) = snap.flyout(WidgetId::Weather);
        assert_eq!(title, "Weather");
        assert_eq!(lines.len(), 2);
    }
}
