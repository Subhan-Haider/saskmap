use axum_test::TestServer;
use saskmap_api::{create_router, AppState};
use saskmap_data_models::{Coordinates, Place, Road};
use saskmap_geocoder::GeocoderService;
use saskmap_geo_core::RoutingGraph;
use saskmap_routing::RoutingService;
use saskmap_search::SearchIndex;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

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
            last_updated: "2026-11-08".to_string(),
            tags: HashMap::new(),
        },
    ];

    let roads = vec![
        Road {
            id: "road_1".to_string(),
            osm_id: 2001,
            name: "Broadway Ave".to_string(),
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
    let search_index = Arc::new(SearchIndex::new(places.clone()));

    AppState {
        places: Arc::new(places),
        buildings: Arc::new(Vec::new()),
        roads: Arc::new(roads),
        parks: Arc::new(Vec::new()),
        transit_stops: Arc::new(Vec::new()),
        search_index,
        routing_graph,
        geocoder: Arc::new(GeocoderService::new(None)),
        router: Arc::new(RoutingService::new(None)),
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

