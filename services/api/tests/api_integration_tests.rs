use axum_test::TestServer;
use saskmap_api::{create_router, AppState};
use saskmap_data_models::{Coordinates, Place, Road, UserSubmission};
use saskmap_geocoder::GeocoderService;
use saskmap_geo_core::RoutingGraph;
use saskmap_routing::RoutingService;
use saskmap_search::SearchIndex;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

fn build_test_state() -> AppState {
    let places = vec![
        Place {
            id: "place_1".to_string(),
            osm_id: 1001,
            name: "Broadway Cafe".to_string(),
            category: "amenity".to_string(),
            subcategory: Some("cafe".to_string()),
            coordinates: Coordinates::new(52.1180, -106.6570),
            address: Some("814 Broadway Ave, Saskatoon, SK".to_string()),
            phone: Some("+1-306-652-8008".to_string()),
            website: Some("https://broadwaycafe.ca".to_string()),
            opening_hours: Some("Mo-Su 08:00-21:00".to_string()),
            description: None,
            wheelchair: Some("yes".to_string()),
            source: "OpenStreetMap".to_string(),
            provenance: vec!["OpenStreetMap".to_string()],
            last_updated: "2026-11-08".to_string(),
            tags: HashMap::new(),
        },
        Place {
            id: "place_2".to_string(),
            osm_id: 1002,
            name: "Royal University Hospital".to_string(),
            category: "healthcare".to_string(),
            subcategory: Some("hospital".to_string()),
            coordinates: Coordinates::new(52.1315, -106.6340),
            address: Some("103 Hospital Dr, Saskatoon, SK".to_string()),
            phone: Some("+1-306-655-1000".to_string()),
            website: None,
            opening_hours: Some("24/7".to_string()),
            description: None,
            wheelchair: Some("yes".to_string()),
            source: "OpenStreetMap".to_string(),
            provenance: vec!["OpenStreetMap".to_string()],
            last_updated: "2026-11-08".to_string(),
            tags: HashMap::new(),
        },
    ];

    let roads = vec![
        Road {
            id: "road_1".to_string(),
            osm_id: 2001,
            name: Some("Broadway Ave".to_string()),
            highway_type: "secondary".to_string(),
            oneway: false,
            maxspeed: Some(50),
            surface: None,
            lanes: Some(2),
            coordinates: vec![
                Coordinates::new(52.1180, -106.6570),
                Coordinates::new(52.1250, -106.6570),
            ],
            length_meters: 800.0,
            source: "OpenStreetMap".to_string(),
        },
    ];

    let routing_graph = Arc::new(RoutingGraph::build_from_roads(&roads));
    let search_index = Arc::new(RwLock::new(SearchIndex::new(places.clone())));
    let places_rw = Arc::new(RwLock::new(places));
    let submissions_rw = Arc::new(RwLock::new(Vec::<UserSubmission>::new()));

    AppState {
        places: places_rw,
        buildings: Arc::new(Vec::new()),
        roads: Arc::new(roads),
        parks: Arc::new(Vec::new()),
        transit_stops: Arc::new(Vec::new()),
        search_index,
        routing_graph,
        geocoder: Arc::new(GeocoderService::new(None)),
        router: Arc::new(RoutingService::new(None)),
        submissions: submissions_rw,
        data_dir: PathBuf::from("map-data/processed"),
    }
}

#[tokio::test]
async fn test_health_endpoint() {
    let state = build_test_state();
    let app = create_router(state);
    let server = TestServer::new(app).unwrap();

    let resp = server.get("/health").await;
    resp.assert_status_ok();
    assert!(resp.text().contains("saskmap-api"));
    assert!(resp.text().contains("Saskatoon, SK"));
}

#[tokio::test]
async fn test_categories_endpoint() {
    let state = build_test_state();
    let app = create_router(state);
    let server = TestServer::new(app).unwrap();

    let resp = server.get("/api/v1/categories").await;
    resp.assert_status_ok();
    assert!(resp.text().contains("Food & Dining"));
    assert!(resp.text().contains("Healthcare & Medical"));
}

#[tokio::test]
async fn test_places_and_get_by_id() {
    let state = build_test_state();
    let app = create_router(state);
    let server = TestServer::new(app).unwrap();

    let resp = server.get("/api/v1/places").await;
    resp.assert_status_ok();
    assert!(resp.text().contains("Broadway Cafe"));

    let resp_item = server.get("/api/v1/places/place_1").await;
    resp_item.assert_status_ok();
    assert!(resp_item.text().contains("Broadway Cafe"));

    let resp_404 = server.get("/api/v1/places/nonexistent_id").await;
    resp_404.assert_status_not_found();
}

#[tokio::test]
async fn test_search_endpoint() {
    let state = build_test_state();
    let app = create_router(state);
    let server = TestServer::new(app).unwrap();

    let resp = server.get("/api/v1/search?q=hospital").await;
    resp.assert_status_ok();
    assert!(resp.text().contains("Royal University Hospital"));
}

#[tokio::test]
async fn test_nearby_endpoint() {
    let state = build_test_state();
    let app = create_router(state);
    let server = TestServer::new(app).unwrap();

    let resp = server.get("/api/v1/nearby?lat=52.1180&lon=-106.6570&radius=1000").await;
    resp.assert_status_ok();
    assert!(resp.text().contains("Broadway Cafe"));
}

#[tokio::test]
async fn test_coverage_stats_and_grid() {
    let state = build_test_state();
    let app = create_router(state);
    let server = TestServer::new(app).unwrap();

    let resp = server.get("/api/v1/coverage/stats").await;
    resp.assert_status_ok();
    assert!(resp.text().contains("total_places"));

    let grid_resp = server.get("/api/v1/coverage/grid").await;
    grid_resp.assert_status_ok();
    assert!(grid_resp.text().contains("density_level"));
}

#[tokio::test]
async fn test_submissions_workflow() {
    let state = build_test_state();
    let app = create_router(state);
    let server = TestServer::new(app).unwrap();

    // 1. Submit a missing place
    let body = serde_json::json!({
        "name": "Saskatoon Community Market",
        "category": "shop",
        "subcategory": "market",
        "lat": 52.128,
        "lon": -106.665,
        "address": "20th St W, Saskatoon, SK",
        "phone": "+1-306-555-0199",
        "website": "https://saskatoonmarket.example",
        "description": "Weekly local vendor market",
        "evidence": "Observed on sign at location"
    });

    let resp = server.post("/api/v1/submissions").json(&body).await;
    resp.assert_status_success();
    let created: serde_json::Value = resp.json();
    let sub_id = created["data"]["id"].as_str().unwrap();

    // 2. Verify pending status
    let list_resp = server.get("/api/v1/submissions?status=pending").await;
    list_resp.assert_status_ok();
    assert!(list_resp.text().contains("Saskatoon Community Market"));

    // 3. Approve submission
    let approve_resp = server.post(&format!("/api/v1/submissions/{}/approve", sub_id)).json(&serde_json::json!({
        "reviewer_notes": "Verified by community moderator"
    })).await;
    approve_resp.assert_status_ok();

    // 4. Verify it's now searchable in live places
    let search_resp = server.get("/api/v1/search?q=Community%20Market").await;
    search_resp.assert_status_ok();
    assert!(search_resp.text().contains("Saskatoon Community Market"));
}
