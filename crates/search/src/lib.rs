use saskmap_common::PaginationParams;
use saskmap_data_models::{Coordinates, Place};
use saskmap_geo_core::haversine_distance;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub q: String,
    pub category: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub radius_meters: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub place: Place,
    pub score: f64,
    pub distance_meters: Option<f64>,
}

pub struct SearchIndex {
    places: Vec<Place>,
}

impl SearchIndex {
    pub fn new(places: Vec<Place>) -> Self {
        Self { places }
    }

    pub fn set_places(&mut self, places: Vec<Place>) {
        self.places = places;
    }

    pub fn search(&self, query: &SearchQuery, pagination: &PaginationParams) -> (Vec<SearchHit>, usize) {
        let q_clean = query.q.trim().to_lowercase();
        let query_tokens: Vec<&str> = q_clean.split_whitespace().collect();
        let center = match (query.lat, query.lon) {
            (Some(lat), Some(lon)) => Some(Coordinates::new(lat, lon)),
            _ => None,
        };

        let mut hits = Vec::new();

        for place in &self.places {
            if let Some(cat) = &query.category {
                if !place.category.eq_ignore_ascii_case(cat)
                    && place.subcategory.as_deref().map(|s| !s.eq_ignore_ascii_case(cat)).unwrap_or(true)
                {
                    continue;
                }
            }

            let dist = center.as_ref().map(|c| haversine_distance(c, &place.coordinates));
            if let (Some(d), Some(r)) = (dist, query.radius_meters) {
                if d > r {
                    continue;
                }
            }

            // Calculate textual relevance
            let name_lower = place.name.to_lowercase();
            let cat_lower = place.category.to_lowercase();
            let subcat_lower = place.subcategory.as_deref().unwrap_or("").to_lowercase();
            let addr_lower = place.address.as_deref().unwrap_or("").to_lowercase();

            let mut match_score = 0.0;

            if query_tokens.is_empty() {
                // If query is empty, e.g. browsing by category or nearby
                match_score = 1.0;
            } else {
                let mut matched_all = true;
                for &token in &query_tokens {
                    if name_lower.contains(token) {
                        if name_lower.starts_with(token) {
                            match_score += 4.0;
                        } else {
                            match_score += 2.5;
                        }
                    } else if addr_lower.contains(token) {
                        match_score += 2.0;
                    } else if cat_lower.contains(token) || subcat_lower.contains(token) {
                        match_score += 1.5;
                    } else if trigram_similarity(&name_lower, token) > 0.4 {
                        match_score += 1.0;
                    } else {
                        matched_all = false;
                        break;
                    }
                }

                if !matched_all {
                    continue;
                }
            }

            // Boost exact name match
            if name_lower == q_clean {
                match_score += 10.0;
            }

            // Factor in distance if available (closer places score higher)
            let final_score = if let Some(d) = dist {
                // Exponential decay with distance: e.g. within 1km decay is gentle
                let dist_factor = 1.0 / (1.0 + d / 2000.0);
                match_score * dist_factor
            } else {
                match_score
            };

            hits.push(SearchHit {
                place: place.clone(),
                score: final_score,
                distance_meters: dist,
            });
        }

        // Sort descending by score, or by distance if score is tied
        hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let total = hits.len();
        let offset = pagination.offset();
        let limit = pagination.limit();

        let paginated = if offset >= total {
            Vec::new()
        } else {
            hits.into_iter().skip(offset).take(limit).collect()
        };

        (paginated, total)
    }

    pub fn nearby(
        &self,
        center: Coordinates,
        radius_meters: f64,
        category: Option<&str>,
        pagination: &PaginationParams,
    ) -> (Vec<SearchHit>, usize) {
        let mut results = Vec::new();

        for place in &self.places {
            if let Some(cat) = category {
                if !place.category.eq_ignore_ascii_case(cat)
                    && place.subcategory.as_deref().map(|s| !s.eq_ignore_ascii_case(cat)).unwrap_or(true)
                {
                    continue;
                }
            }

            let d = haversine_distance(&center, &place.coordinates);
            if d <= radius_meters {
                results.push(SearchHit {
                    place: place.clone(),
                    score: 1.0 / (1.0 + d / 500.0),
                    distance_meters: Some(d),
                });
            }
        }

        results.sort_by(|a, b| {
            a.distance_meters
                .partial_cmp(&b.distance_meters)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let total = results.len();
        let offset = pagination.offset();
        let limit = pagination.limit();

        let paginated = if offset >= total {
            Vec::new()
        } else {
            results.into_iter().skip(offset).take(limit).collect()
        };

        (paginated, total)
    }
}

fn trigram_similarity(target: &str, query: &str) -> f64 {
    if query.len() < 3 || target.len() < 3 {
        return if target.contains(query) { 0.5 } else { 0.0 };
    }

    let q_trigrams: Vec<String> = query.as_bytes().windows(3).map(|w| String::from_utf8_lossy(w).to_string()).collect();
    let mut matches = 0;
    for tri in &q_trigrams {
        if target.contains(tri) {
            matches += 1;
        }
    }
    matches as f64 / q_trigrams.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn sample_places() -> Vec<Place> {
        vec![
            Place {
                id: "p1".to_string(),
                osm_id: 101,
                name: "Tim Hortons".to_string(),
                category: "amenity".to_string(),
                subcategory: Some("cafe".to_string()),
                coordinates: Coordinates::new(52.1332, -106.6700),
                address: Some("2nd Ave N, Saskatoon, SK".to_string()),
                phone: None,
                website: None,
                opening_hours: None,
                description: None,
                wheelchair: None,
                source: "OSM".to_string(),
                provenance: vec!["OSM".to_string()],
                last_updated: "2026-11-08".to_string(),
                tags: HashMap::new(),
            },
            Place {
                id: "p2".to_string(),
                osm_id: 102,
                name: "Broadway Pharmacy".to_string(),
                category: "healthcare".to_string(),
                subcategory: Some("pharmacy".to_string()),
                coordinates: Coordinates::new(52.1180, -106.6570),
                address: Some("Broadway Ave, Saskatoon, SK".to_string()),
                phone: None,
                website: None,
                opening_hours: None,
                description: None,
                wheelchair: None,
                source: "OSM".to_string(),
                provenance: vec!["OSM".to_string()],
                last_updated: "2026-11-08".to_string(),
                tags: HashMap::new(),
            },
        ]
    }

    #[test]
    fn test_search_by_name() {
        let index = SearchIndex::new(sample_places());
        let q = SearchQuery {
            q: "hortons".to_string(),
            category: None,
            lat: None,
            lon: None,
            radius_meters: None,
        };
        let (hits, total) = index.search(&q, &PaginationParams { page: Some(1), limit: Some(10) });
        assert_eq!(total, 1);
        assert_eq!(hits[0].place.name, "Tim Hortons");
    }

    #[test]
    fn test_search_category_filter() {
        let index = SearchIndex::new(sample_places());
        let q = SearchQuery {
            q: "".to_string(),
            category: Some("healthcare".to_string()),
            lat: None,
            lon: None,
            radius_meters: None,
        };
        let (hits, total) = index.search(&q, &PaginationParams { page: Some(1), limit: Some(10) });
        assert_eq!(total, 1);
        assert_eq!(hits[0].place.name, "Broadway Pharmacy");
    }

    #[test]
    fn test_nearby_search() {
        let index = SearchIndex::new(sample_places());
        let center = Coordinates::new(52.1330, -106.6705); // Very close to Tim Hortons
        let (hits, total) = index.nearby(center, 500.0, None, &PaginationParams { page: Some(1), limit: Some(10) });
        assert_eq!(total, 1);
        assert_eq!(hits[0].place.name, "Tim Hortons");
        assert!(hits[0].distance_meters.unwrap() < 100.0);
    }
}
