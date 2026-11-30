use crate::domain::use_case::time_from_timestamp;
use crate::presentation::state::{DeviceMeasuresState, MeasureState};
use weather_station_client::{Device, Measure, Measurement};

const DASH: &str = "-";
const DEFAULT_DEVICE_NAME_PREFIX: &str = "Device";
const VALUE_TITLE_SEPARATOR: &str = " ";

pub fn to_device_measures_state(
    device: &Device,
    measurement: Option<Measurement>,
) -> DeviceMeasuresState {
    let device_name = device
        .name
        .clone()
        .unwrap_or_else(|| format!("{DEFAULT_DEVICE_NAME_PREFIX} {}", device.id));

    let Some(measurement) = measurement else {
        return DeviceMeasuresState {
            device_name,
            measures: Vec::new(),
        };
    };

    let time = measurement.timestamp.as_deref().unwrap_or(DASH).to_owned();
    let measures = measurement
        .measures
        .into_iter()
        .map(|measure| to_measure_state(measure, &time))
        .collect();

    DeviceMeasuresState {
        device_name,
        measures,
    }
}

fn to_measure_state(measure: Measure, time: &str) -> MeasureState {
    let daily = measure.daily_calculation;
    MeasureState {
        title: format!(
            "{}{VALUE_TITLE_SEPARATOR}{}",
            measure.measure_name, measure.measure_unit
        ),
        place: measure.sensor_place,
        value: measure.measure_value.to_string(),
        time: time.to_owned(),
        value_min: daily
            .as_ref()
            .map(|calculation| calculation.min_value.to_string())
            .unwrap_or_else(|| DASH.to_owned()),
        value_average: daily
            .as_ref()
            .map(|calculation| calculation.average_value.to_string())
            .unwrap_or_else(|| DASH.to_owned()),
        value_max: daily
            .as_ref()
            .map(|calculation| calculation.max_value.to_string())
            .unwrap_or_else(|| DASH.to_owned()),
        time_min: daily
            .as_ref()
            .and_then(|calculation| calculation.min_value_time.as_deref())
            .and_then(time_from_timestamp)
            .unwrap_or_else(|| DASH.to_owned()),
        time_max: daily
            .as_ref()
            .and_then(|calculation| calculation.max_value_time.as_deref())
            .and_then(time_from_timestamp)
            .unwrap_or_else(|| DASH.to_owned()),
        show_daily_calculations: daily.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_measurement_to_card_states() {
        let device = Device {
            id: 1,
            device_type: None,
            name: Some("Outdoor device".to_owned()),
            location: Some("Garden".to_owned()),
        };
        let measurement = Measurement {
            timestamp: Some("2026-11-17T10:15:30.000+0300".to_owned()),
            time_zone_hours: 3,
            device: device.clone(),
            measures: vec![
                Measure {
                    sensor_id: "sensor-b".to_owned(),
                    sensor_name: Some("B sensor".to_owned()),
                    sensor_place: "first".to_owned(),
                    measure_name: "Pressure".to_owned(),
                    measure_value: 760.0,
                    measure_unit: "mmHg".to_owned(),
                    sensor_error: false,
                    daily_calculation: None,
                },
                Measure {
                    sensor_id: "sensor-a".to_owned(),
                    sensor_name: Some("A sensor".to_owned()),
                    sensor_place: "second".to_owned(),
                    measure_name: "Temperature".to_owned(),
                    measure_value: 18.5,
                    measure_unit: "C".to_owned(),
                    sensor_error: false,
                    daily_calculation: None,
                },
                Measure {
                    sensor_id: "sensor-a".to_owned(),
                    sensor_name: Some("A sensor".to_owned()),
                    sensor_place: "second".to_owned(),
                    measure_name: "Humidity".to_owned(),
                    measure_value: 72.0,
                    measure_unit: "%".to_owned(),
                    sensor_error: false,
                    daily_calculation: None,
                },
            ],
        };

        let state = to_device_measures_state(&device, Some(measurement));

        assert_eq!(state.device_name, "Outdoor device");
        assert_eq!(state.measures.len(), 3);
        assert_eq!(state.measures[0].place, "first");
        assert_eq!(state.measures[0].title, "Pressure mmHg");
        assert_eq!(state.measures[1].place, "second");
        assert_eq!(state.measures[1].title, "Temperature C");
        assert_eq!(state.measures[2].place, "second");
        assert_eq!(state.measures[2].title, "Humidity %");
    }
}
