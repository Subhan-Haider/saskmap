use osmpbf::{Element, ElementReader};
use saskmap_data_models::{
    BoundingBox, Building, Coordinates, ImportReport, Park, Place, Road, TransitStop,
};
use saskmap_geo_core::polyline_length;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;
use tracing::info;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let pbf_path = Path::new("map-data/downloads/saskatchewan-latest.osm.pbf");
    if !pbf_path.exists() {
        eprintln!("Error: PBF file not found at {:?}", pbf_path);
        std::process::exit(1);
    }

    info!("Starting Saskatoon OpenStreetMap extraction from {:?}", pbf_path);
    let start_time = Instant::now();

    // Saskatoon regional bounding box with buffer
    let bbox = BoundingBox {
        min_lon: -106.85,
        min_lat: 52.03,
        max_lon: -106.48,
        max_lat: 52.24,
    };

    let reader = ElementReader::from_path(pbf_path)?;

    // Pass 1: Index node coordinates within bounding box
    info!("Pass 1: Reading nodes and indexing coordinates in Saskatoon bounding box...");
    let mut node_coords: HashMap<i64, (f64, f64)> = HashMap::new();
    let mut places: Vec<Place> = Vec::new();
    let mut transit_stops: Vec<TransitStop> = Vec::new();

    reader.for_each(|element| {
        match element {
            Element::Node(node) => {
                let lat = node.lat();
                let lon = node.lon();
                let c = Coordinates::new(lat, lon);
                if bbox.contains(&c) {
                    node_coords.insert(node.id(), (lat, lon));

                    let tags: HashMap<String, String> = node
                        .tags()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect();

                    // Check for transit stops
                    if tags.get("highway").map(|s| s.as_str()) == Some("bus_stop")
                        || tags.get("public_transport").map(|s| s.as_str()) == Some("platform")
                    {
                        let name = tags
                            .get("name")
                            .cloned()
                            .or_else(|| tags.get("ref").map(|r| format!("Bus Stop {}", r)))
                            .unwrap_or_else(|| "Bus Stop".to_string());
                        transit_stops.push(TransitStop {
                            id: format!("node_{}", node.id()),
                            osm_id: node.id(),
                            name,
                            stop_type: "bus".to_string(),
                            operator: tags.get("operator").cloned().or_else(|| Some("Saskatoon Transit".to_string())),
                            coordinates: c,
                            wheelchair: tags.get("wheelchair").cloned(),
                            ref_code: tags.get("ref").cloned(),
                            source: "OpenStreetMap".to_string(),
                        });
                    }

                    // Check for places (amenity, shop, tourism, leisure, healthcare)
                    let category_opt = if let Some(amenity) = tags.get("amenity") {
                        Some(("amenity", amenity.clone()))
                    } else if let Some(shop) = tags.get("shop") {
                        Some(("shop", shop.clone()))
                    } else if let Some(tourism) = tags.get("tourism") {
                        Some(("tourism", tourism.clone()))
                    } else if let Some(leisure) = tags.get("leisure") {
                        Some(("leisure", leisure.clone()))
                    } else if let Some(healthcare) = tags.get("healthcare") {
                        Some(("healthcare", healthcare.clone()))
                    } else {
                        None
                    };

                    if let Some((cat, subcat)) = category_opt {
                        if let Some(name) = tags.get("name") {
                            let mut addr_parts = Vec::new();
                            if let Some(hn) = tags.get("addr:housenumber") {
                                addr_parts.push(hn.as_str());
                            }
                            if let Some(st) = tags.get("addr:street") {
                                addr_parts.push(st.as_str());
                            }
                            let address = if !addr_parts.is_empty() {
                                Some(format!("{}, Saskatoon, SK", addr_parts.join(" ")))
                            } else {
                                None
                            };

                            places.push(Place {
                                id: format!("node_{}", node.id()),
                                osm_id: node.id(),
                                name: name.clone(),
                                category: cat.to_string(),
                                subcategory: Some(subcat),
                                coordinates: c,
                                address,
                                phone: tags.get("phone").or_else(|| tags.get("contact:phone")).cloned(),
                                website: tags.get("website").or_else(|| tags.get("contact:website")).cloned(),
                                opening_hours: tags.get("opening_hours").cloned(),
                                description: tags.get("description").cloned(),
                                wheelchair: tags.get("wheelchair").cloned(),
                                source: "OpenStreetMap".to_string(),
                                provenance: vec!["OpenStreetMap".to_string()],
                                last_updated: chrono::Utc::now().to_rfc3339(),
                                tags,
                            });
                        }
                    }
                }
            }
            Element::DenseNode(dense_node) => {
                let lat = dense_node.lat();
                let lon = dense_node.lon();
                let c = Coordinates::new(lat, lon);
                if bbox.contains(&c) {
                    node_coords.insert(dense_node.id, (lat, lon));

                    let tags: HashMap<String, String> = dense_node
                        .tags()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect();

                    if tags.get("highway").map(|s| s.as_str()) == Some("bus_stop")
                        || tags.get("public_transport").map(|s| s.as_str()) == Some("platform")
                    {
                        let name = tags
                            .get("name")
                            .cloned()
                            .or_else(|| tags.get("ref").map(|r| format!("Bus Stop {}", r)))
                            .unwrap_or_else(|| "Bus Stop".to_string());
                        transit_stops.push(TransitStop {
                            id: format!("node_{}", dense_node.id),
                            osm_id: dense_node.id,
                            name,
                            stop_type: "bus".to_string(),
                            operator: tags.get("operator").cloned().or_else(|| Some("Saskatoon Transit".to_string())),
                            coordinates: c,
                            wheelchair: tags.get("wheelchair").cloned(),
                            ref_code: tags.get("ref").cloned(),
                            source: "OpenStreetMap".to_string(),
                        });
                    }

                    let category_opt = if let Some(amenity) = tags.get("amenity") {
                        Some(("amenity", amenity.clone()))
                    } else if let Some(shop) = tags.get("shop") {
                        Some(("shop", shop.clone()))
                    } else if let Some(tourism) = tags.get("tourism") {
                        Some(("tourism", tourism.clone()))
                    } else if let Some(leisure) = tags.get("leisure") {
                        Some(("leisure", leisure.clone()))
                    } else if let Some(healthcare) = tags.get("healthcare") {
                        Some(("healthcare", healthcare.clone()))
                    } else {
                        None
                    };

                    if let Some((cat, subcat)) = category_opt {
                        if let Some(name) = tags.get("name") {
                            let mut addr_parts = Vec::new();
                            if let Some(hn) = tags.get("addr:housenumber") {
                                addr_parts.push(hn.as_str());
                            }
                            if let Some(st) = tags.get("addr:street") {
                                addr_parts.push(st.as_str());
                            }
                            let address = if !addr_parts.is_empty() {
                                Some(format!("{}, Saskatoon, SK", addr_parts.join(" ")))
                            } else {
                                None
                            };

                            places.push(Place {
                                id: format!("node_{}", dense_node.id),
                                osm_id: dense_node.id,
                                name: name.clone(),
                                category: cat.to_string(),
                                subcategory: Some(subcat),
                                coordinates: c,
                                address,
                                phone: tags.get("phone").or_else(|| tags.get("contact:phone")).cloned(),
                                website: tags.get("website").or_else(|| tags.get("contact:website")).cloned(),
                                opening_hours: tags.get("opening_hours").cloned(),
                                description: tags.get("description").cloned(),
                                wheelchair: tags.get("wheelchair").cloned(),
                                source: "OpenStreetMap".to_string(),
                                provenance: vec!["OpenStreetMap".to_string()],
                                last_updated: chrono::Utc::now().to_rfc3339(),
                                tags,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    })?;

    info!(
        "Pass 1 complete. Indexed {} nodes, {} places, {} transit stops.",
        node_coords.len(),
        places.len(),
        transit_stops.len()
    );

    // Pass 2: Extract ways (roads, buildings, parks)
    info!("Pass 2: Reading ways...");
    let reader2 = ElementReader::from_path(pbf_path)?;

    let mut roads: Vec<Road> = Vec::new();
    let mut buildings: Vec<Building> = Vec::new();
    let mut parks: Vec<Park> = Vec::new();

    reader2.for_each(|element| {
        if let Element::Way(way) = element {
            let tags: HashMap<String, String> = way
                .tags()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            // Extract coordinates for this way
            let coords: Vec<Coordinates> = way
                .refs()
                .filter_map(|node_id| node_coords.get(&node_id))
                .map(|&(lat, lon)| Coordinates::new(lat, lon))
                .collect();

            if coords.is_empty() {
                return;
            }

            // 1. Roads
            if let Some(highway) = tags.get("highway") {
                let name = tags.get("name").cloned();
                let oneway = tags.get("oneway").map(|v| v == "yes" || v == "1" || v == "-1").unwrap_or(false);
                let maxspeed = tags.get("maxspeed").and_then(|v| {
                    v.split_whitespace().next().and_then(|s| s.parse::<u32>().ok())
                });
                let lanes = tags.get("lanes").and_then(|v| v.parse::<u32>().ok());
                let surface = tags.get("surface").cloned();
                let length_meters = polyline_length(&coords);

                roads.push(Road {
                    id: format!("way_{}", way.id()),
                    osm_id: way.id(),
                    name,
                    highway_type: highway.clone(),
                    oneway,
                    maxspeed,
                    surface,
                    lanes,
                    coordinates: coords.clone(),
                    length_meters,
                    source: "OpenStreetMap".to_string(),
                });
            }

            // 2. Buildings
            if let Some(bldg_tag) = tags.get("building") {
                if bldg_tag != "no" && coords.len() >= 3 {
                    let name = tags.get("name").cloned();
                    let height = tags.get("height").and_then(|v| {
                        v.trim_end_matches("m").trim().parse::<f64>().ok()
                    });
                    let levels = tags.get("building:levels").and_then(|v| v.parse::<u32>().ok());
                    let min_height = tags.get("min_height").and_then(|v| {
                        v.trim_end_matches("m").trim().parse::<f64>().ok()
                    });
                    let min_level = tags.get("building:min_level").and_then(|v| v.parse::<u32>().ok());

                    let mut addr_parts = Vec::new();
                    if let Some(hn) = tags.get("addr:housenumber") {
                        addr_parts.push(hn.as_str());
                    }
                    if let Some(st) = tags.get("addr:street") {
                        addr_parts.push(st.as_str());
                    }
                    let address = if !addr_parts.is_empty() {
                        Some(format!("{}, Saskatoon, SK", addr_parts.join(" ")))
                    } else {
                        None
                    };

                    buildings.push(Building {
                        id: format!("way_{}", way.id()),
                        osm_id: way.id(),
                        name,
                        building_type: bldg_tag.clone(),
                        height,
                        levels,
                        min_height,
                        min_level,
                        coordinates: coords.clone(),
                        address,
                        source: "OpenStreetMap".to_string(),
                    });
                }
            }

            // 3. Parks & Green spaces
            let is_park = tags.get("leisure").map(|s| s == "park" || s == "garden" || s == "pitch").unwrap_or(false)
                || tags.get("landuse").map(|s| s == "recreation_ground" || s == "village_green").unwrap_or(false);

            if is_park && coords.len() >= 3 {
                let name = tags.get("name").cloned();
                let leisure_type = tags.get("leisure").or_else(|| tags.get("landuse")).cloned().unwrap_or_else(|| "park".to_string());
                parks.push(Park {
                    id: format!("way_{}", way.id()),
                    osm_id: way.id(),
                    name,
                    leisure_type,
                    coordinates: coords,
                    area_sqm: None,
                    source: "OpenStreetMap".to_string(),
                });
            }
        }
    })?;

    let elapsed = start_time.elapsed().as_secs_f64();
    info!(
        "Extraction finished in {:.2}s. Extracted {} roads, {} buildings, {} parks, {} places, {} transit stops.",
        elapsed,
        roads.len(),
        buildings.len(),
        parks.len(),
        places.len(),
        transit_stops.len()
    );

    // Save processed data
    let out_dir = Path::new("map-data/processed");
    fs::create_dir_all(out_dir)?;

    fs::write(out_dir.join("saskatoon_places.json"), serde_json::to_string_pretty(&places)?)?;
    fs::write(out_dir.join("saskatoon_buildings.json"), serde_json::to_string(&buildings)?)?;
    fs::write(out_dir.join("saskatoon_roads.json"), serde_json::to_string(&roads)?)?;
    fs::write(out_dir.join("saskatoon_parks.json"), serde_json::to_string(&parks)?)?;
    fs::write(out_dir.join("saskatoon_transit.json"), serde_json::to_string_pretty(&transit_stops)?)?;

    // Export GeoJSON files for MapLibre layer rendering
    write_geojson_places(&places, &out_dir.join("places.geojson"))?;
    write_geojson_buildings(&buildings, &out_dir.join("buildings.geojson"))?;
    write_geojson_roads(&roads, &out_dir.join("roads.geojson"))?;
    write_geojson_parks(&parks, &out_dir.join("parks.geojson"))?;
    write_geojson_transit(&transit_stops, &out_dir.join("transit.geojson"))?;

    let report = ImportReport {
        timestamp: chrono::Utc::now().to_rfc3339(),
        area: "Saskatoon, Saskatchewan, Canada".to_string(),
        places_count: places.len(),
        buildings_count: buildings.len(),
        roads_count: roads.len(),
        parks_count: parks.len(),
        transit_stops_count: transit_stops.len(),
        elapsed_seconds: elapsed,
    };
    fs::write(out_dir.join("import_report.json"), serde_json::to_string_pretty(&report)?)?;

    println!("====================================================");
    println!("SaskMap OpenStreetMap Data Import Complete!");
    println!("Places:        {}", places.len());
    println!("Buildings:     {}", buildings.len());
    println!("Roads:         {}", roads.len());
    println!("Parks:         {}", parks.len());
    println!("Transit Stops: {}", transit_stops.len());
    println!("Elapsed Time:  {:.2}s", elapsed);
    println!("Saved to:      {:?}", out_dir);
    println!("====================================================");

    Ok(())
}

fn write_geojson_places(places: &[Place], path: &Path) -> anyhow::Result<()> {
    let mut features = Vec::new();
    for p in places {
        features.push(serde_json::json!({
            "type": "Feature",
            "geometry": {
                "type": "Point",
                "coordinates": [p.coordinates.lon, p.coordinates.lat]
            },
            "properties": {
                "id": p.id,
                "name": p.name,
                "category": p.category,
                "subcategory": p.subcategory,
                "address": p.address,
                "phone": p.phone,
                "website": p.website,
                "opening_hours": p.opening_hours
            }
        }));
    }
    let fc = serde_json::json!({
        "type": "FeatureCollection",
        "features": features
    });
    fs::write(path, serde_json::to_string(&fc)?)?;
    Ok(())
}

fn write_geojson_buildings(buildings: &[Building], path: &Path) -> anyhow::Result<()> {
    let mut features = Vec::new();
    for b in buildings {
        let coords: Vec<[f64; 2]> = b.coordinates.iter().map(|c| [c.lon, c.lat]).collect();
        features.push(serde_json::json!({
            "type": "Feature",
            "geometry": {
                "type": "Polygon",
                "coordinates": [coords]
            },
            "properties": {
                "id": b.id,
                "name": b.name,
                "building_type": b.building_type,
                "height": b.height.unwrap_or_else(|| b.levels.map(|l| (l as f64) * 3.5).unwrap_or(8.0)),
                "min_height": b.min_height.unwrap_or(0.0),
                "levels": b.levels.unwrap_or(2),
                "address": b.address
            }
        }));
    }
    let fc = serde_json::json!({
        "type": "FeatureCollection",
        "features": features
    });
    fs::write(path, serde_json::to_string(&fc)?)?;
    Ok(())
}

fn write_geojson_roads(roads: &[Road], path: &Path) -> anyhow::Result<()> {
    let mut features = Vec::new();
    for r in roads {
        let coords: Vec<[f64; 2]> = r.coordinates.iter().map(|c| [c.lon, c.lat]).collect();
        features.push(serde_json::json!({
            "type": "Feature",
            "geometry": {
                "type": "LineString",
                "coordinates": coords
            },
            "properties": {
                "id": r.id,
                "name": r.name,
                "highway": r.highway_type,
                "oneway": r.oneway,
                "maxspeed": r.maxspeed,
                "lanes": r.lanes
            }
        }));
    }
    let fc = serde_json::json!({
        "type": "FeatureCollection",
        "features": features
    });
    fs::write(path, serde_json::to_string(&fc)?)?;
    Ok(())
}

fn write_geojson_parks(parks: &[Park], path: &Path) -> anyhow::Result<()> {
    let mut features = Vec::new();
    for p in parks {
        let coords: Vec<[f64; 2]> = p.coordinates.iter().map(|c| [c.lon, c.lat]).collect();
        features.push(serde_json::json!({
            "type": "Feature",
            "geometry": {
                "type": "Polygon",
                "coordinates": [coords]
            },
            "properties": {
                "id": p.id,
                "name": p.name,
                "leisure": p.leisure_type
            }
        }));
    }
    let fc = serde_json::json!({
        "type": "FeatureCollection",
        "features": features
    });
    fs::write(path, serde_json::to_string(&fc)?)?;
    Ok(())
}

fn write_geojson_transit(transit: &[TransitStop], path: &Path) -> anyhow::Result<()> {
    let mut features = Vec::new();
    for t in transit {
        features.push(serde_json::json!({
            "type": "Feature",
            "geometry": {
                "type": "Point",
                "coordinates": [t.coordinates.lon, t.coordinates.lat]
            },
            "properties": {
                "id": t.id,
                "name": t.name,
                "stop_type": t.stop_type,
                "operator": t.operator,
                "ref": t.ref_code
            }
        }));
    }
    let fc = serde_json::json!({
        "type": "FeatureCollection",
        "features": features
    });
    fs::write(path, serde_json::to_string(&fc)?)?;
    Ok(())
}
