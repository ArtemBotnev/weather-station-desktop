use crate::app::settings::{AppSettings, PreferencesStore, ThemeMode};
use crate::data::weather_repository::WeatherStationRepository;
use std::collections::BTreeMap;
use weather_station_client::Device;

#[derive(Debug, Clone)]
pub struct AppState {
    pub settings: AppSettings,
    pub settings_store: PreferencesStore,
    pub repository: Option<WeatherStationRepository>,
    pub host_input: String,
    pub port_input: String,
    pub refresh_interval_input: String,
    pub selected_theme_mode: ThemeMode,
    pub is_settings_drawer_open: bool,
    pub locations: Vec<String>,
    pub selected_location: Option<String>,
    pub device_location_map: BTreeMap<String, Vec<Device>>,
    pub current_devices: Vec<Device>,
    pub device_measures: Vec<DeviceMeasuresState>,
    pub selected_device_page: usize,
    pub window_width: f32,
    pub is_loading_devices: bool,
    pub is_refreshing: bool,
    pub error: Option<String>,
}

impl Default for AppState {
    fn default() -> Self {
        let settings_store = PreferencesStore::default();
        let settings = settings_store.load();
        Self {
            host_input: settings.host.clone(),
            port_input: settings.port.clone(),
            refresh_interval_input: settings.refresh_interval_seconds.to_string(),
            selected_theme_mode: settings.theme_mode,
            is_settings_drawer_open: false,
            settings,
            settings_store,
            repository: None,
            locations: Vec::new(),
            selected_location: None,
            device_location_map: BTreeMap::new(),
            current_devices: Vec::new(),
            device_measures: Vec::new(),
            selected_device_page: 0,
            window_width: 800.0,
            is_loading_devices: false,
            is_refreshing: false,
            error: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceMeasuresState {
    pub device_name: String,
    pub measures: Vec<MeasureState>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MeasureState {
    pub title: String,
    pub place: String,
    pub value: String,
    pub time: String,
    pub value_min: String,
    pub value_average: String,
    pub value_max: String,
    pub time_min: String,
    pub time_max: String,
    pub show_daily_calculations: bool,
}
