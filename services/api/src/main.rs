use saskmap_api::{create_router, AppState};
use saskmap_data_models::{Building, Park, Place, Road, TransitStop, UserSubmission};
use saskmap_geocoder::GeocoderService;
use saskmap_geo_core::RoutingGraph;
use saskmap_routing::RoutingService;
use saskmap_search::SearchIndex;
use serde::Deserialize;
use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    info!("Starting SaskMap Multi-Source API Service...");

    let data_dir = PathBuf::from("map-data/processed");

    let places: Vec<Place> = load_json_or_default(&data_dir.join("saskatoon_places.json"));
    let buildings: Vec<Building> = load_json_or_default(&data_dir.join("saskatoon_buildings.json"));
    let roads: Vec<Road> = load_json_or_default(&data_dir.join("saskatoon_roads.json"));
    let parks: Vec<Park> = load_json_or_default(&data_dir.join("saskatoon_parks.json"));
    let transit_stops: Vec<TransitStop> = load_json_or_default(&data_dir.join("saskatoon_transit.json"));
    let submissions: Vec<UserSubmission> = load_json_or_default(&data_dir.join("submissions.json"));

    info!(
        "Loaded master datasets: {} places, {} buildings, {} roads, {} parks, {} transit stops, {} submissions",
        places.len(),
        buildings.len(),
        roads.len(),
        parks.len(),
        transit_stops.len(),
        submissions.len()
    );

    let search_index = Arc::new(RwLock::new(SearchIndex::new(places.clone())));
    let places_rw = Arc::new(RwLock::new(places));
    let submissions_rw = Arc::new(RwLock::new(submissions));

    info!("Building road network routing graph...");
    let routing_graph = Arc::new(RoutingGraph::build_from_roads(&roads));
    info!("Routing graph built with {} nodes", routing_graph.nodes.len());

    let nominatim_url = std::env::var("NOMINATIM_URL").ok();
    let valhalla_url = std::env::var("VALHALLA_URL").ok();

    let geocoder = Arc::new(GeocoderService::new(nominatim_url));
    let router = Arc::new(RoutingService::new(valhalla_url));

    let state = AppState {
        places: places_rw,
        buildings: Arc::new(buildings),
        roads: Arc::new(roads),
        parks: Arc::new(parks),
        transit_stops: Arc::new(transit_stops),
        search_index,
        routing_graph,
        geocoder,
        router,
        submissions: submissions_rw,
        data_dir,
    };

    let app = create_router(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("SaskMap API listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn load_json_or_default<T: for<'de> Deserialize<'de> + Default>(path: &PathBuf) -> T {
    if path.exists() {
        if let Ok(content) = fs::read_to_string(path) {
            if let Ok(val) = serde_json::from_str(&content) {
                return val;
            }
        }
    }
    T::default()
}
