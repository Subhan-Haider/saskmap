use reqwest::Client;
use saskmap_common::SaskMapError;
use saskmap_data_models::{Coordinates, GeocodeResult};
use saskmap_search::{SearchIndex, SearchQuery};
use serde::Deserialize;
use std::sync::Arc;

pub struct GeocoderService {
    client: Client,
    nominatim_url: Option<String>,
}

#[derive(Deserialize)]
struct NominatimItem {
    place_id: Option<i64>,
    lat: String,
    lon: String,
    display_name: String,
    #[serde(rename = "type")]
    item_type: Option<String>,
    importance: Option<f64>,
}

impl GeocoderService {
    pub fn new(nominatim_url: Option<String>) -> Self {
        Self {
            client: Client::builder()
                .user_agent("SaskMap/1.0 (saskatoon-mapping-platform)")
                .build()
                .unwrap_or_default(),
            nominatim_url,
        }
    }

    pub async fn geocode(
        &self,
        query: &str,
        search_index: &Arc<SearchIndex>,
    ) -> Result<Vec<GeocodeResult>, SaskMapError> {
        // If a self-hosted Nominatim endpoint is configured and active, query it
        if let Some(ref base) = self.nominatim_url {
            let url = format!("{}/search?q={}&format=json&countrycodes=ca&limit=10", base, urlencoding::encode(query));
            if let Ok(resp) = self.client.get(&url).send().await {
                if resp.status().is_success() {
                    if let Ok(items) = resp.json::<Vec<NominatimItem>>().await {
                        if !items.is_empty() {
                            let results = items.into_iter().map(|item| {
                                let lat: f64 = item.lat.parse().unwrap_or(0.0);
                                let lon: f64 = item.lon.parse().unwrap_or(0.0);
                                GeocodeResult {
                                    id: item.place_id.map(|i| i.to_string()).unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
                                    display_name: item.display_name,
                                    category: item.item_type.unwrap_or_else(|| "address".to_string()),
                                    coordinates: Coordinates::new(lat, lon),
                                    boundingbox: None,
                                    importance: item.importance.unwrap_or(0.5),
                                    place_id: item.place_id.map(|i| i.to_string()),
                                }
                            }).collect();
                            return Ok(results);
                        }
                    }
                }
            }
        }

        // Native Saskatoon geocoding fallback using search index
        let sq = SearchQuery {
            q: query.to_string(),
            category: None,
            lat: None,
            lon: None,
            radius_meters: None,
        };
        let (hits, _) = search_index.search(&sq, &saskmap_common::PaginationParams { page: Some(1), limit: Some(10) });

        let results = hits.into_iter().map(|hit| {
            GeocodeResult {
                id: hit.place.id.clone(),
                display_name: format!("{}, {}", hit.place.name, hit.place.address.as_deref().unwrap_or("Saskatoon, SK")),
                category: hit.place.category,
                coordinates: hit.place.coordinates,
                boundingbox: None,
                importance: (hit.score / 10.0).clamp(0.1, 1.0),
                place_id: Some(hit.place.id),
            }
        }).collect();

        Ok(results)
    }

    pub async fn reverse_geocode(
        &self,
        lat: f64,
        lon: f64,
        search_index: &Arc<SearchIndex>,
    ) -> Result<Option<GeocodeResult>, SaskMapError> {
        let center = Coordinates::new(lat, lon);
        let (hits, _) = search_index.nearby(center, 500.0, None, &saskmap_common::PaginationParams { page: Some(1), limit: Some(1) });
        if let Some(first) = hits.into_iter().next() {
            Ok(Some(GeocodeResult {
                id: first.place.id.clone(),
                display_name: format!("{}, {}", first.place.name, first.place.address.as_deref().unwrap_or("Saskatoon, SK")),
                category: first.place.category,
                coordinates: first.place.coordinates,
                boundingbox: None,
                importance: 0.9,
                place_id: Some(first.place.id),
            }))
        } else {
            Ok(Some(GeocodeResult {
                id: format!("loc_{}_{}", lat, lon),
                display_name: format!("{:.5}, {:.5}, Saskatoon, SK", lat, lon),
                category: "coordinate".to_string(),
                coordinates: center,
                boundingbox: None,
                importance: 0.5,
                place_id: None,
            }))
        }
    }
}
