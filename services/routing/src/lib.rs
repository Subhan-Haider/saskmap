use reqwest::Client;
use saskmap_common::SaskMapError;
use saskmap_data_models::{Coordinates, RouteResult};
use saskmap_geo_core::{RoutingGraph, TravelMode};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub struct RoutingService {
    client: Client,
    valhalla_url: Option<String>,
}

#[derive(Serialize)]
struct ValhallaRequest {
    locations: Vec<ValhallaLocation>,
    costing: String,
    directions_options: ValhallaDirectionsOptions,
}

#[derive(Serialize)]
struct ValhallaLocation {
    lat: f64,
    lon: f64,
}

#[derive(Serialize)]
struct ValhallaDirectionsOptions {
    units: String,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct ValhallaResponse {
    trip: Option<ValhallaTrip>,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct ValhallaTrip {
    summary: Option<ValhallaSummary>,
    legs: Option<Vec<ValhallaLeg>>,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct ValhallaSummary {
    length: f64,
    time: f64,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct ValhallaLeg {
    shape: Option<String>,
    maneuvers: Option<Vec<ValhallaManeuver>>,
}

#[allow(dead_code)]
#[derive(Deserialize)]
struct ValhallaManeuver {
    instruction: String,
    length: f64,
    time: f64,
}

impl RoutingService {
    pub fn new(valhalla_url: Option<String>) -> Self {
        Self {
            client: Client::builder()
                .user_agent("SaskMap/1.0 (saskatoon-routing)")
                .build()
                .unwrap_or_default(),
            valhalla_url,
        }
    }

    pub async fn route(
        &self,
        start: Coordinates,
        end: Coordinates,
        mode: &str,
        graph: &Arc<RoutingGraph>,
    ) -> Result<RouteResult, SaskMapError> {
        let travel_mode = TravelMode::from_str(mode);

        // Try Valhalla if configured
        if let Some(ref base) = self.valhalla_url {
            let costing = match travel_mode {
                TravelMode::Driving => "auto",
                TravelMode::Cycling => "bicycle",
                TravelMode::Walking => "pedestrian",
            };
            let body = ValhallaRequest {
                locations: vec![
                    ValhallaLocation { lat: start.lat, lon: start.lon },
                    ValhallaLocation { lat: end.lat, lon: end.lon },
                ],
                costing: costing.to_string(),
                directions_options: ValhallaDirectionsOptions {
                    units: "kilometers".to_string(),
                },
            };

            let url = format!("{}/route", base);
            if let Ok(resp) = self.client.post(&url).json(&body).send().await {
                if resp.status().is_success() {
                    if let Ok(valhalla_resp) = resp.json::<ValhallaResponse>().await {
                        if let Some(trip) = valhalla_resp.trip {
                            let summary = trip.summary.unwrap_or(ValhallaSummary { length: 0.0, time: 0.0 });
                            let mut steps = Vec::new();

                            if let Some(legs) = trip.legs {
                                for leg in legs {
                                    if let Some(maneuvers) = leg.maneuvers {
                                        for m in maneuvers {
                                            steps.push(saskmap_data_models::DirectionStep {
                                                instruction: m.instruction,
                                                distance_meters: m.length * 1000.0,
                                                duration_seconds: m.time,
                                                coordinates: start,
                                                maneuver: "turn".to_string(),
                                            });
                                        }
                                    }
                                }
                            }

                            return Ok(RouteResult {
                                distance_meters: summary.length * 1000.0,
                                duration_seconds: summary.time,
                                mode: mode.to_string(),
                                geometry: vec![start, end],
                                steps,
                                bbox: saskmap_geo_core::compute_bounding_box(&[start, end]),
                            });
                        }
                    }
                }
            }
        }

        // Native A* Saskatoon road network routing
        let result = graph.route(&start, &end, travel_mode)
            .ok_or_else(|| SaskMapError::NotFound("No route found between coordinates".to_string()))?;

        Ok(result)
    }
}
