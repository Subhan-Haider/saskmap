use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use saskmap_common::{ApiResponse, PaginationParams};
use saskmap_data_models::{
    BoundingBox, Building, Category, Coordinates, DataSource, GeocodeResult, Park, Place, Road,
    RouteResult, TransitRoute, TransitStop, UserSubmission,
};
use saskmap_geocoder::GeocoderService;
use saskmap_geo_core::RoutingGraph;
use saskmap_routing::RoutingService;
use saskmap_search::{SearchIndex, SearchQuery};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub places: Arc<RwLock<Vec<Place>>>,
    pub buildings: Arc<Vec<Building>>,
    pub roads: Arc<Vec<Road>>,
    pub parks: Arc<Vec<Park>>,
    pub transit_stops: Arc<Vec<TransitStop>>,
    pub search_index: Arc<RwLock<SearchIndex>>,
    pub routing_graph: Arc<RoutingGraph>,
    pub geocoder: Arc<GeocoderService>,
    pub router: Arc<RoutingService>,
    pub submissions: Arc<RwLock<Vec<UserSubmission>>>,
    pub data_dir: PathBuf,
}

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/health", get(health_check))
        .route("/version", get(version_check))
        .route("/api/v1/health", get(health_check))
        .route("/api/v1/version", get(version_check))
        .route("/api/v1/categories", get(get_categories))
        .route("/api/v1/places", get(get_places))
        .route("/api/v1/places/:id", get(get_place_by_id))
        .route("/api/v1/search", get(search_places))
        .route("/api/v1/nearby", get(nearby_places))
        .route("/api/v1/geocode", get(geocode))
        .route("/api/v1/reverse-geocode", get(reverse_geocode))
        .route("/api/v1/buildings", get(get_buildings))
        .route("/api/v1/roads", get(get_roads))
        .route("/api/v1/parks", get(get_parks))
        .route("/api/v1/transit/stops", get(get_transit_stops))
        .route("/api/v1/transit/routes", get(get_transit_routes))
        .route("/api/v1/directions", get(get_directions))
        .route("/api/v1/layers/:layer_name", get(get_geojson_layer))
        .route("/api/v1/styles/:style_name", get(get_style))
        .route("/tiles/metadata.json", get(get_tile_metadata))
        .route("/api/v1/tiles/metadata.json", get(get_tile_metadata))
        .route("/tiles/:z/:x/:tile_name", get(get_tile_image))
        .route("/api/v1/tiles/:z/:x/:tile_name", get(get_tile_image))
        // Coverage & Multi-Source Endpoints
        .route("/api/v1/coverage/stats", get(get_coverage_stats))
        .route("/api/v1/coverage/sources", get(get_coverage_sources))
        .route("/api/v1/coverage/grid", get(get_coverage_grid))
        // User Submissions Endpoints
        .route("/api/v1/submissions", post(submit_place).get(get_submissions))
        .route("/api/v1/submissions/:id/approve", post(approve_submission))
        .route("/api/v1/submissions/:id/reject", post(reject_submission))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

// Handlers
async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "saskmap-api",
        "city": "Saskatoon, SK",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

async fn version_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "version": "1.1.0",
        "api_version": "v1",
        "coverage": "Saskatoon, Saskatchewan, Canada"
    }))
}

async fn get_categories() -> impl IntoResponse {
    let categories = vec![
        Category { id: "amenity".to_string(), label: "Food & Dining".to_string(), icon: "utensils".to_string(), parent: None },
        Category { id: "shop".to_string(), label: "Shopping & Retail".to_string(), icon: "shopping-bag".to_string(), parent: None },
        Category { id: "healthcare".to_string(), label: "Healthcare & Medical".to_string(), icon: "cross".to_string(), parent: None },
        Category { id: "leisure".to_string(), label: "Parks & Recreation".to_string(), icon: "trees".to_string(), parent: None },
        Category { id: "tourism".to_string(), label: "Tourism & Culture".to_string(), icon: "landmark".to_string(), parent: None },
        Category { id: "transit".to_string(), label: "Public Transit".to_string(), icon: "bus".to_string(), parent: None },
    ];
    Json(ApiResponse::ok(categories))
}

#[derive(Deserialize)]
struct PlacesQuery {
    category: Option<String>,
    page: Option<usize>,
    limit: Option<usize>,
}

async fn get_places(
    State(state): State<AppState>,
    Query(query): Query<PlacesQuery>,
) -> impl IntoResponse {
    let pagination = PaginationParams {
        page: query.page,
        limit: query.limit,
    };

    let places_guard = state.places.read().unwrap();
    let filtered: Vec<Place> = places_guard
        .iter()
        .filter(|p| {
            if let Some(ref cat) = query.category {
                p.category.eq_ignore_ascii_case(cat) || p.subcategory.as_deref().map(|s| s.eq_ignore_ascii_case(cat)).unwrap_or(false)
            } else {
                true
            }
        })
        .cloned()
        .collect();

    let total = filtered.len();
    let offset = pagination.offset();
    let limit = pagination.limit();

    let page_items = if offset >= total {
        Vec::new()
    } else {
        filtered.into_iter().skip(offset).take(limit).collect()
    };

    Json(ApiResponse::ok_with_count(page_items, total))
}

async fn get_place_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> axum::response::Response {
    let places_guard = state.places.read().unwrap();
    let found = places_guard.iter().find(|p| p.id == id).cloned();
    match found {
        Some(place) => (StatusCode::OK, Json(ApiResponse::ok(place))).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<Place>::err("NOT_FOUND", format!("Place with id {} not found", id))),
        ).into_response(),
    }
}

#[derive(Deserialize)]
struct SearchParams {
    q: Option<String>,
    category: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
    radius: Option<f64>,
    page: Option<usize>,
    limit: Option<usize>,
}

async fn search_places(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> impl IntoResponse {
    let sq = SearchQuery {
        q: params.q.unwrap_or_default(),
        category: params.category,
        lat: params.lat,
        lon: params.lon,
        radius_meters: params.radius,
    };
    let pagination = PaginationParams {
        page: params.page,
        limit: params.limit,
    };

    let index_guard = state.search_index.read().unwrap();
    let (hits, total) = index_guard.search(&sq, &pagination);
    Json(ApiResponse::ok_with_count(hits, total))
}

#[derive(Deserialize)]
struct NearbyParams {
    lat: f64,
    lon: f64,
    radius: Option<f64>,
    category: Option<String>,
    page: Option<usize>,
    limit: Option<usize>,
}

async fn nearby_places(
    State(state): State<AppState>,
    Query(params): Query<NearbyParams>,
) -> impl IntoResponse {
    let center = Coordinates::new(params.lat, params.lon);
    let radius = params.radius.unwrap_or(1000.0);
    let pagination = PaginationParams {
        page: params.page,
        limit: params.limit,
    };

    let index_guard = state.search_index.read().unwrap();
    let (hits, total) = index_guard.nearby(center, radius, params.category.as_deref(), &pagination);
    Json(ApiResponse::ok_with_count(hits, total))
}

#[derive(Deserialize)]
struct GeocodeParams {
    q: String,
}

async fn geocode(
    State(state): State<AppState>,
    Query(params): Query<GeocodeParams>,
) -> axum::response::Response {
    let index_arc = {
        let index_guard = state.search_index.read().unwrap();
        // Native search index lookup
        let sq = SearchQuery {
            q: params.q.clone(),
            category: None,
            lat: None,
            lon: None,
            radius_meters: None,
        };
        let (hits, _) = index_guard.search(&sq, &PaginationParams { page: Some(1), limit: Some(10) });
        hits
    };

    let results: Vec<GeocodeResult> = index_arc.into_iter().map(|h| GeocodeResult {
        id: h.place.id.clone(),
        display_name: format!("{}, {}", h.place.name, h.place.address.as_deref().unwrap_or("Saskatoon, SK")),
        category: h.place.category,
        coordinates: h.place.coordinates,
        boundingbox: None,
        importance: (h.score / 10.0).clamp(0.1, 1.0),
        place_id: Some(h.place.id),
    }).collect();

    (StatusCode::OK, Json(ApiResponse::ok(results))).into_response()
}

#[derive(Deserialize)]
struct ReverseGeocodeParams {
    lat: f64,
    lon: f64,
}

async fn reverse_geocode(
    State(state): State<AppState>,
    Query(params): Query<ReverseGeocodeParams>,
) -> axum::response::Response {
    let center = Coordinates::new(params.lat, params.lon);
    let index_guard = state.search_index.read().unwrap();
    let (hits, _) = index_guard.nearby(center, 500.0, None, &PaginationParams { page: Some(1), limit: Some(1) });
    if let Some(first) = hits.into_iter().next() {
        (StatusCode::OK, Json(ApiResponse::ok(Some(GeocodeResult {
            id: first.place.id.clone(),
            display_name: format!("{}, {}", first.place.name, first.place.address.as_deref().unwrap_or("Saskatoon, SK")),
            category: first.place.category,
            coordinates: first.place.coordinates,
            boundingbox: None,
            importance: 0.9,
            place_id: Some(first.place.id),
        })))).into_response()
    } else {
        (StatusCode::OK, Json(ApiResponse::ok(Some(GeocodeResult {
            id: format!("loc_{:.5}_{:.5}", params.lat, params.lon),
            display_name: format!("{:.5}, {:.5}, Saskatoon, SK", params.lat, params.lon),
            category: "coordinate".to_string(),
            coordinates: center,
            boundingbox: None,
            importance: 0.5,
            place_id: None,
        })))).into_response()
    }
}

async fn get_buildings(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationParams>,
) -> impl IntoResponse {
    let total = state.buildings.len();
    let offset = pagination.offset();
    let limit = pagination.limit();

    let page_items: Vec<Building> = if offset >= total {
        Vec::new()
    } else {
        state.buildings.iter().skip(offset).take(limit).cloned().collect()
    };

    Json(ApiResponse::ok_with_count(page_items, total))
}

async fn get_roads(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationParams>,
) -> impl IntoResponse {
    let total = state.roads.len();
    let offset = pagination.offset();
    let limit = pagination.limit();

    let page_items: Vec<Road> = if offset >= total {
        Vec::new()
    } else {
        state.roads.iter().skip(offset).take(limit).cloned().collect()
    };

    Json(ApiResponse::ok_with_count(page_items, total))
}

async fn get_parks(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationParams>,
) -> impl IntoResponse {
    let total = state.parks.len();
    let offset = pagination.offset();
    let limit = pagination.limit();

    let page_items: Vec<Park> = if offset >= total {
        Vec::new()
    } else {
        state.parks.iter().skip(offset).take(limit).cloned().collect()
    };

    Json(ApiResponse::ok_with_count(page_items, total))
}

async fn get_transit_stops(
    State(state): State<AppState>,
    Query(pagination): Query<PaginationParams>,
) -> impl IntoResponse {
    let total = state.transit_stops.len();
    let offset = pagination.offset();
    let limit = pagination.limit();

    let page_items: Vec<TransitStop> = if offset >= total {
        Vec::new()
    } else {
        state.transit_stops.iter().skip(offset).take(limit).cloned().collect()
    };

    Json(ApiResponse::ok_with_count(page_items, total))
}

async fn get_transit_routes(State(_): State<AppState>) -> impl IntoResponse {
    let routes: Vec<TransitRoute> = Vec::new();
    Json(ApiResponse::ok(routes))
}

#[derive(Deserialize)]
struct DirectionsParams {
    from_lat: f64,
    from_lon: f64,
    to_lat: f64,
    to_lon: f64,
    mode: Option<String>,
}

async fn get_directions(
    State(state): State<AppState>,
    Query(params): Query<DirectionsParams>,
) -> axum::response::Response {
    let start = Coordinates::new(params.from_lat, params.from_lon);
    let end = Coordinates::new(params.to_lat, params.to_lon);
    let mode = params.mode.as_deref().unwrap_or("driving");

    match state.router.route(start, end, mode, &state.routing_graph).await {
        Ok(result) => (StatusCode::OK, Json(ApiResponse::ok(result))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(ApiResponse::<RouteResult>::err("ROUTING_ERROR", e.to_string()))).into_response(),
    }
}

async fn get_geojson_layer(
    State(state): State<AppState>,
    Path(layer_name): Path<String>,
) -> impl IntoResponse {
    let filename = if layer_name.ends_with(".geojson") {
        layer_name
    } else {
        format!("{}.geojson", layer_name)
    };
    let path = state.data_dir.join(&filename);
    if path.exists() {
        if let Ok(content) = fs::read_to_string(&path) {
            return (
                StatusCode::OK,
                [("Content-Type", "application/geo+json")],
                content,
            );
        }
    }
    (
        StatusCode::NOT_FOUND,
        [("Content-Type", "application/json")],
        serde_json::json!({"error": format!("Layer {} not found", filename)}).to_string(),
    )
}

async fn get_tile_metadata() -> impl IntoResponse {
    Json(serde_json::json!({
        "tilejson": "3.0.0",
        "name": "SaskMap Vector Tiles",
        "description": "Self-hosted vector tiles for Saskatoon, SK",
        "version": "1.0.0",
        "scheme": "xyz",
        "tiles": ["/tiles/saskatoon/{z}/{x}/{y}.mvt"],
        "minzoom": 0,
        "maxzoom": 16,
        "bounds": [-106.85, 52.03, -106.48, 52.24],
        "center": [-106.6700, 52.1332, 13]
    }))
}

async fn get_style(Path(style_name): Path<String>) -> impl IntoResponse {
    let normalized = style_name.trim_end_matches(".json");
    let style_path = PathBuf::from(format!("map-styles/{}/style.json", normalized));
    if style_path.exists() {
        if let Ok(content) = fs::read_to_string(&style_path) {
            return (
                StatusCode::OK,
                [("Content-Type", "application/json")],
                content,
            );
        }
    }

    (
        StatusCode::NOT_FOUND,
        [("Content-Type", "application/json")],
        serde_json::json!({"error": format!("Style {} not found", style_name)}).to_string(),
    )
}

async fn get_tile_image(
    State(state): State<AppState>,
    Path((z, x, tile_name)): Path<(u32, u32, String)>,
) -> impl IntoResponse {
    let y_str = tile_name.trim_end_matches(".png").trim_end_matches(".jpg");
    let y: u32 = match y_str.parse() {
        Ok(val) => val,
        Err(_) => {
            return axum::response::Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .body(axum::body::Body::from("Invalid tile coordinate"))
                .unwrap();
        }
    };

    let cache_dir = state.data_dir.join("tiles_cache").join(z.to_string()).join(x.to_string());
    let cache_file = cache_dir.join(format!("{}.png", y));

    if cache_file.exists() {
        if let Ok(bytes) = fs::read(&cache_file) {
            return axum::response::Response::builder()
                .status(StatusCode::OK)
                .header(axum::http::header::CONTENT_TYPE, "image/png")
                .header(axum::http::header::CACHE_CONTROL, "public, max-age=604800, immutable")
                .body(axum::body::Body::from(bytes))
                .unwrap();
        }
    }

    // Fetch from OpenStreetMap with compliant User-Agent
    let client = reqwest::Client::builder()
        .user_agent("SaskMap/1.0 (https://saskmap.ca; info@saskmap.ca)")
        .timeout(std::time::Duration::from_secs(6))
        .build();

    if let Ok(client) = client {
        let osm_url = format!("https://tile.openstreetmap.org/{}/{}/{}.png", z, x, y);
        if let Ok(resp) = client.get(&osm_url).send().await {
            if resp.status().is_success() {
                if let Ok(bytes) = resp.bytes().await {
                    let vec_bytes = bytes.to_vec();
                    let _ = fs::create_dir_all(&cache_dir);
                    let _ = fs::write(&cache_file, &vec_bytes);
                    return axum::response::Response::builder()
                        .status(StatusCode::OK)
                        .header(axum::http::header::CONTENT_TYPE, "image/png")
                        .header(axum::http::header::CACHE_CONTROL, "public, max-age=604800, immutable")
                        .body(axum::body::Body::from(vec_bytes))
                        .unwrap();
                }
            }
        }
    }

    axum::response::Response::builder()
        .status(StatusCode::BAD_GATEWAY)
        .body(axum::body::Body::from("Tile not available"))
        .unwrap()
}

// -----------------------------------------------------------------------------
// COVERAGE & DATA SOURCES HANDLERS
// -----------------------------------------------------------------------------

async fn get_coverage_stats(State(state): State<AppState>) -> impl IntoResponse {
    let places_guard = state.places.read().unwrap();
    let total_places = places_guard.len();

    let mut by_category: HashMap<String, usize> = HashMap::new();
    let mut by_source: HashMap<String, usize> = HashMap::new();

    for p in places_guard.iter() {
        *by_category.entry(p.category.clone()).or_insert(0) += 1;
        *by_source.entry(p.source.clone()).or_insert(0) += 1;
    }

    let report_path = state.data_dir.join("coverage_report.json");
    let duplicates_merged = if report_path.exists() {
        if let Ok(content) = fs::read_to_string(&report_path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                val.get("duplicates_merged").and_then(|v| v.as_u64()).unwrap_or(0) as usize
            } else { 0 }
        } else { 0 }
    } else { 0 };

    let submissions_guard = state.submissions.read().unwrap();
    let pending_submissions = submissions_guard.iter().filter(|s| s.status == "pending").count();

    Json(ApiResponse::ok(serde_json::json!({
        "total_places": total_places,
        "total_buildings": state.buildings.len(),
        "total_roads": state.roads.len(),
        "total_parks": state.parks.len(),
        "total_transit_stops": state.transit_stops.len(),
        "duplicates_merged": duplicates_merged,
        "pending_submissions": pending_submissions,
        "by_category": by_category,
        "by_source": by_source,
        "coverage_area": "Saskatoon, Saskatchewan, Canada",
        "last_updated": chrono::Utc::now().to_rfc3339()
    })))
}

async fn get_coverage_sources(State(state): State<AppState>) -> impl IntoResponse {
    let registry_path = state.data_dir.join("source_registry.json");
    if registry_path.exists() {
        if let Ok(content) = fs::read_to_string(&registry_path) {
            if let Ok(val) = serde_json::from_str::<Vec<DataSource>>(&content) {
                return Json(ApiResponse::ok(val));
            }
        }
    }
    Json(ApiResponse::ok(Vec::<DataSource>::new()))
}

#[derive(Serialize)]
struct CoverageGridCell {
    pub min_lon: f64,
    pub min_lat: f64,
    pub max_lon: f64,
    pub max_lat: f64,
    pub count: usize,
    pub density_level: String, // "low", "medium", "high"
}

async fn get_coverage_grid(State(state): State<AppState>) -> impl IntoResponse {
    let bbox = BoundingBox::saskatoon();
    let places_guard = state.places.read().unwrap();

    let grid_x = 8;
    let grid_y = 8;
    let step_lon = (bbox.max_lon - bbox.min_lon) / (grid_x as f64);
    let step_lat = (bbox.max_lat - bbox.min_lat) / (grid_y as f64);

    let mut cells: Vec<CoverageGridCell> = Vec::new();

    for i in 0..grid_x {
        for j in 0..grid_y {
            let c_min_lon = bbox.min_lon + (i as f64) * step_lon;
            let c_max_lon = c_min_lon + step_lon;
            let c_min_lat = bbox.min_lat + (j as f64) * step_lat;
            let c_max_lat = c_min_lat + step_lat;

            let cnt = places_guard.iter().filter(|p| {
                p.coordinates.lon >= c_min_lon && p.coordinates.lon < c_max_lon
                    && p.coordinates.lat >= c_min_lat && p.coordinates.lat < c_max_lat
            }).count();

            let density = if cnt < 5 {
                "low"
            } else if cnt < 50 {
                "medium"
            } else {
                "high"
            };

            cells.push(CoverageGridCell {
                min_lon: c_min_lon,
                min_lat: c_min_lat,
                max_lon: c_max_lon,
                max_lat: c_max_lat,
                count: cnt,
                density_level: density.to_string(),
            });
        }
    }

    Json(ApiResponse::ok(cells))
}

// -----------------------------------------------------------------------------
// USER SUBMISSIONS & MODERATION HANDLERS
// -----------------------------------------------------------------------------

#[derive(Deserialize)]
struct CreateSubmissionRequest {
    pub name: String,
    pub category: String,
    pub subcategory: Option<String>,
    pub lat: f64,
    pub lon: f64,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub description: Option<String>,
    pub evidence: Option<String>,
}

async fn submit_place(
    State(state): State<AppState>,
    Json(body): Json<CreateSubmissionRequest>,
) -> impl IntoResponse {
    let id = format!("sub_{}", uuid::Uuid::new_v4().to_string().replace('-', "")[..12].to_string());
    let submission = UserSubmission {
        id: id.clone(),
        name: body.name,
        category: body.category,
        subcategory: body.subcategory,
        coordinates: Coordinates::new(body.lat, body.lon),
        address: body.address,
        phone: body.phone,
        website: body.website,
        description: body.description,
        evidence: body.evidence,
        status: "pending".to_string(),
        submitted_at: chrono::Utc::now().to_rfc3339(),
        reviewer_notes: None,
    };

    let mut guard = state.submissions.write().unwrap();
    guard.push(submission.clone());

    // Persist to submissions.json
    let path = state.data_dir.join("submissions.json");
    let _ = fs::write(path, serde_json::to_string_pretty(&*guard).unwrap_or_default());

    (StatusCode::CREATED, Json(ApiResponse::ok(submission)))
}

#[derive(Deserialize)]
struct SubmissionsFilter {
    status: Option<String>,
}

async fn get_submissions(
    State(state): State<AppState>,
    Query(params): Query<SubmissionsFilter>,
) -> impl IntoResponse {
    let guard = state.submissions.read().unwrap();
    let filtered: Vec<UserSubmission> = guard
        .iter()
        .filter(|s| {
            if let Some(ref st) = params.status {
                s.status.eq_ignore_ascii_case(st)
            } else {
                true
            }
        })
        .cloned()
        .collect();

    Json(ApiResponse::ok(filtered))
}

#[derive(Deserialize)]
struct ReviewSubmissionRequest {
    reviewer_notes: Option<String>,
}

async fn approve_submission(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<Option<ReviewSubmissionRequest>>,
) -> axum::response::Response {
    let approved_place = {
        let mut guard = state.submissions.write().unwrap();
        if let Some(pos) = guard.iter().position(|s| s.id == id) {
            guard[pos].status = "approved".to_string();
            guard[pos].reviewer_notes = body.and_then(|b| b.reviewer_notes);
            let sub = &guard[pos];

            let new_place = Place {
                id: format!("comm_{}", sub.id),
                osm_id: 0,
                name: sub.name.clone(),
                category: sub.category.clone(),
                subcategory: sub.subcategory.clone(),
                coordinates: sub.coordinates,
                address: sub.address.clone(),
                phone: sub.phone.clone(),
                website: sub.website.clone(),
                opening_hours: None,
                description: sub.description.clone(),
                wheelchair: None,
                source: "Community Verified".to_string(),
                provenance: vec!["Community Submission".to_string()],
                last_updated: chrono::Utc::now().to_rfc3339(),
                tags: HashMap::new(),
            };

            // Persist submissions
            let path = state.data_dir.join("submissions.json");
            let _ = fs::write(path, serde_json::to_string_pretty(&*guard).unwrap_or_default());

            Some(new_place)
        } else {
            None
        }
    };

    if let Some(place) = approved_place {
        // Add to live places and update search index
        {
            let mut places_guard = state.places.write().unwrap();
            places_guard.push(place.clone());

            let mut index_guard = state.search_index.write().unwrap();
            index_guard.set_places(places_guard.clone());

            // Persist updated places.json
            let path = state.data_dir.join("saskatoon_places.json");
            let _ = fs::write(path, serde_json::to_string(&*places_guard).unwrap_or_default());
        }

        (StatusCode::OK, Json(ApiResponse::ok(place))).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<Place>::err("NOT_FOUND", format!("Submission {} not found", id))),
        ).into_response()
    }
}

async fn reject_submission(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<Option<ReviewSubmissionRequest>>,
) -> axum::response::Response {
    let mut guard = state.submissions.write().unwrap();
    if let Some(pos) = guard.iter().position(|s| s.id == id) {
        guard[pos].status = "rejected".to_string();
        guard[pos].reviewer_notes = body.and_then(|b| b.reviewer_notes);
        let updated = guard[pos].clone();

        let path = state.data_dir.join("submissions.json");
        let _ = fs::write(path, serde_json::to_string_pretty(&*guard).unwrap_or_default());

        (StatusCode::OK, Json(ApiResponse::ok(updated))).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<UserSubmission>::err("NOT_FOUND", format!("Submission {} not found", id))),
        ).into_response()
    }
}
