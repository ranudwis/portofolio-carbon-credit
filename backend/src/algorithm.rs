//! Report calculation helpers.
//!
//! The algorithm assigned to a report decides how measured volume becomes
//! carbon credits. These functions are pure so both the seed and future report
//! endpoints compute the same numbers.

use std::collections::HashMap;

use rust_decimal::Decimal;

use crate::entity::data::Model as DataRow;
use crate::entity::data_history::{Data as DataValue, Model as DataHistory};
use crate::entity::project_component::Model as ProjectComponent;
use crate::entity::report::AlgorithmVersion;
use crate::entity::GeoPoint;

/// Convert a measured volume into carbon credits for the selected algorithm.
pub fn credits(version: AlgorithmVersion, volume: Decimal) -> Decimal {
    match version {
        AlgorithmVersion::DummySum => {
            // volume (m3) = biomass; carbon stock = biomass * 0.5; CO2 = carbon * 3.67
            volume * Decimal::new(5, 1) * Decimal::new(367, 2)
        }
    }
}

/// Return the latest `data_history` row for each `data` row created before
/// `cutoff`.
pub fn latest_histories_before<'a>(
    histories: &'a [DataHistory],
    cutoff: &str,
) -> HashMap<&'a str, &'a DataHistory> {
    let mut latest: HashMap<&'a str, &'a DataHistory> = HashMap::new();

    for history in histories {
        if history.created.as_str() >= cutoff {
            continue;
        }

        let replace = latest
            .get(history.data_id.as_str())
            .map_or(true, |current| history.created >= current.created);
        if replace {
            latest.insert(history.data_id.as_str(), history);
        }
    }

    latest
}

/// Sum volume per project component for `data` rows whose `effective_at` falls
/// in the inclusive date range `[period_start, period_end]`.
pub fn volume_by_component_for_period(
    data_rows: &[DataRow],
    histories: &[DataHistory],
    components: &[ProjectComponent],
    cutoff: &str,
    period_start: &str,
    period_end: &str,
) -> HashMap<String, Decimal> {
    let latest = latest_histories_before(histories, cutoff);
    let mut totals: HashMap<String, Decimal> = HashMap::new();

    for row in data_rows {
        let effective_date = row.effective_at.get(..10).unwrap_or(&row.effective_at);
        if effective_date < period_start || effective_date > period_end {
            continue;
        }

        let Some(history) = latest.get(row.id.as_str()) else {
            continue;
        };

        let DataValue::TreeVolume { volume, area } = &history.data;
        let Some(component) = component_for_area(area, components) else {
            continue;
        };

        *totals.entry(component.id.clone()).or_default() += *volume;
    }

    totals
}

fn component_for_area<'a>(
    area: &[GeoPoint],
    components: &'a [ProjectComponent],
) -> Option<&'a ProjectComponent> {
    let center = centroid(area)?;
    components
        .iter()
        .find(|component| point_in_polygon(center, &component.area))
}

fn centroid(points: &[GeoPoint]) -> Option<GeoPoint> {
    if points.is_empty() {
        return None;
    }

    let count = points.len() as f64;
    let lat = points.iter().map(|point| point.lat).sum::<f64>() / count;
    let lng = points.iter().map(|point| point.lng).sum::<f64>() / count;
    Some(GeoPoint { lat, lng })
}

/// Ray-casting point-in-polygon test. Polygon vertices may be open or closed.
pub fn point_in_polygon(point: GeoPoint, polygon: &[GeoPoint]) -> bool {
    if polygon.len() < 3 {
        return false;
    }

    let mut inside = false;
    let mut previous = polygon.len() - 1;

    for current in 0..polygon.len() {
        let a = polygon[current];
        let b = polygon[previous];
        let crosses = (a.lat > point.lat) != (b.lat > point.lat)
            && point.lng < (b.lng - a.lng) * (point.lat - a.lat) / (b.lat - a.lat) + a.lng;

        if crosses {
            inside = !inside;
        }

        previous = current;
    }

    inside
}
