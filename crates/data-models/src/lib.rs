use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    pub lat: f64,
    pub lon: f64,
}

impl Coordinates {
    pub fn new(lat: f64, lon: f64) -> Self {
        Self { lat, lon }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoundingBox {
    pub min_lon: f64,
    pub min_lat: f64,
    pub max_lon: f64,
    pub max_lat: f64,
}

impl BoundingBox {
    pub fn saskatoon() -> Self {
        Self {
            min_lon: -106.82,
            min_lat: 52.05,
            max_lon: -106.50,
            max_lat: 52.22,
        }
    }

    pub fn contains(&self, coord: &Coordinates) -> bool {
        coord.lon >= self.min_lon
            && coord.lon <= self.max_lon
            && coord.lat >= self.min_lat
            && coord.lat <= self.max_lat
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Place {
    pub id: String,
    pub osm_id: i64,
    pub name: String,
    pub category: String,
    pub subcategory: Option<String>,
    pub coordinates: Coordinates,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub opening_hours: Option<String>,
    pub description: Option<String>,
    pub wheelchair: Option<String>,
    pub source: String,
    #[serde(default)]
    pub provenance: Vec<String>,
    pub last_updated: String,
    #[serde(default)]
    pub tags: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Building {
    pub id: String,
    pub osm_id: i64,
    pub name: Option<String>,
    pub building_type: String,
    pub height: Option<f64>,
    pub levels: Option<u32>,
    pub min_height: Option<f64>,
    pub min_level: Option<u32>,
    pub coordinates: Vec<Coordinates>,
    pub address: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Road {
    pub id: String,
    pub osm_id: i64,
    pub name: Option<String>,
    pub highway_type: String,
    pub oneway: bool,
    pub maxspeed: Option<u32>,
    pub surface: Option<String>,
    pub lanes: Option<u32>,
    pub coordinates: Vec<Coordinates>,
    pub length_meters: f64,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Park {
    pub id: String,
    pub osm_id: i64,
    pub name: Option<String>,
    pub leisure_type: String,
    pub coordinates: Vec<Coordinates>,
    pub area_sqm: Option<f64>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransitStop {
    pub id: String,
    pub osm_id: i64,
    pub name: String,
    pub stop_type: String,
    pub operator: Option<String>,
    pub coordinates: Coordinates,
    pub wheelchair: Option<String>,
    pub ref_code: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransitRoute {
    pub id: String,
    pub osm_id: i64,
    pub name: String,
    pub route_type: String,
    pub ref_code: Option<String>,
    pub operator: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectionStep {
    pub instruction: String,
    pub distance_meters: f64,
    pub duration_seconds: f64,
    pub coordinates: Coordinates,
    pub maneuver: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteResult {
    pub distance_meters: f64,
    pub duration_seconds: f64,
    pub mode: String,
    pub geometry: Vec<Coordinates>,
    pub steps: Vec<DirectionStep>,
    pub bbox: BoundingBox,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeocodeResult {
    pub id: String,
    pub display_name: String,
    pub category: String,
    pub coordinates: Coordinates,
    pub boundingbox: Option<[f64; 4]>,
    pub importance: f64,
    pub place_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSource {
    pub source_id: String,
    pub dataset_name: String,
    pub publisher: String,
    pub source_url: String,
    pub license: String,
    pub commercial_reuse: bool,
    pub redistribution: bool,
    pub attribution: String,
    pub records_imported: usize,
    pub last_sync: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportReport {
    pub timestamp: String,
    pub area: String,
    pub places_count: usize,
    pub buildings_count: usize,
    pub roads_count: usize,
    pub parks_count: usize,
    pub transit_stops_count: usize,
    pub elapsed_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSubmission {
    pub id: String,
    pub name: String,
    pub category: String,
    pub subcategory: Option<String>,
    pub coordinates: Coordinates,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub description: Option<String>,
    pub evidence: Option<String>,
    pub status: String, // "pending", "approved", "rejected"
    pub submitted_at: String,
    pub reviewer_notes: Option<String>,
}
