use saskmap_data_models::{BoundingBox, Coordinates, DirectionStep, Road, RouteResult};
use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;

pub const EARTH_RADIUS_METERS: f64 = 6_371_000.0;

/// Calculate Great Circle distance between two points using the Haversine formula (meters)
pub fn haversine_distance(p1: &Coordinates, p2: &Coordinates) -> f64 {
    let lat1_rad = p1.lat.to_radians();
    let lat2_rad = p2.lat.to_radians();
    let delta_lat = (p2.lat - p1.lat).to_radians();
    let delta_lon = (p2.lon - p1.lon).to_radians();

    let a = (delta_lat / 2.0).sin().powi(2)
        + lat1_rad.cos() * lat2_rad.cos() * (delta_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    EARTH_RADIUS_METERS * c
}

/// Calculate initial bearing from p1 to p2 in degrees (0..360, where 0 is North, 90 is East)
pub fn initial_bearing(p1: &Coordinates, p2: &Coordinates) -> f64 {
    let lat1_rad = p1.lat.to_radians();
    let lat2_rad = p2.lat.to_radians();
    let delta_lon = (p2.lon - p1.lon).to_radians();

    let y = delta_lon.sin() * lat2_rad.cos();
    let x = lat1_rad.cos() * lat2_rad.sin() - lat1_rad.sin() * lat2_rad.cos() * delta_lon.cos();
    let bearing_rad = y.atan2(x);
    let bearing_deg = bearing_rad.to_degrees();

    (bearing_deg + 360.0) % 360.0
}

/// Calculate total length of a polyline in meters
pub fn polyline_length(coords: &[Coordinates]) -> f64 {
    if coords.len() < 2 {
        return 0.0;
    }
    let mut total = 0.0;
    for i in 0..coords.len() - 1 {
        total += haversine_distance(&coords[i], &coords[i + 1]);
    }
    total
}

/// Compute bounding box of a list of coordinates
pub fn compute_bounding_box(coords: &[Coordinates]) -> BoundingBox {
    if coords.is_empty() {
        return BoundingBox::saskatoon();
    }
    let mut min_lon = f64::MAX;
    let mut min_lat = f64::MAX;
    let mut max_lon = f64::MIN;
    let mut max_lat = f64::MIN;

    for c in coords {
        if c.lon < min_lon { min_lon = c.lon; }
        if c.lon > max_lon { max_lon = c.lon; }
        if c.lat < min_lat { min_lat = c.lat; }
        if c.lat > max_lat { max_lat = c.lat; }
    }

    BoundingBox {
        min_lon,
        min_lat,
        max_lon,
        max_lat,
    }
}

/// Routing graph for Saskatoon
#[derive(Debug, Clone)]
pub struct RoutingNode {
    pub id: usize,
    pub coords: Coordinates,
}

#[derive(Debug, Clone)]
pub struct RoutingEdge {
    pub to_node: usize,
    pub road_id: String,
    pub road_name: Option<String>,
    pub highway_type: String,
    pub distance_meters: f64,
    pub speed_kmh: f64,
    pub driving_allowed: bool,
    pub cycling_allowed: bool,
    pub walking_allowed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RoutingGraph {
    pub nodes: Vec<RoutingNode>,
    pub adjacency: Vec<Vec<RoutingEdge>>,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum TravelMode {
    Driving,
    Cycling,
    Walking,
}

impl TravelMode {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "cycling" | "bike" | "bicycle" => TravelMode::Cycling,
            "walking" | "pedestrian" | "foot" => TravelMode::Walking,
            _ => TravelMode::Driving,
        }
    }

    pub fn default_speed_kmh(&self, highway_type: &str, maxspeed: Option<u32>) -> f64 {
        match self {
            TravelMode::Walking => 4.5,
            TravelMode::Cycling => match highway_type {
                "cycleway" | "path" => 18.0,
                "primary" | "secondary" => 16.0,
                _ => 15.0,
            },
            TravelMode::Driving => {
                if let Some(spd) = maxspeed {
                    return spd as f64;
                }
                match highway_type {
                    "motorway" => 100.0,
                    "trunk" => 90.0,
                    "primary" => 60.0,
                    "secondary" => 50.0,
                    "tertiary" => 50.0,
                    "residential" => 40.0,
                    "living_street" => 30.0,
                    "service" => 20.0,
                    _ => 50.0,
                }
            }
        }
    }

    pub fn is_allowed(&self, edge: &RoutingEdge) -> bool {
        match self {
            TravelMode::Driving => edge.driving_allowed,
            TravelMode::Cycling => edge.cycling_allowed,
            TravelMode::Walking => edge.walking_allowed,
        }
    }
}

impl RoutingGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, coords: Coordinates) -> usize {
        let id = self.nodes.len();
        self.nodes.push(RoutingNode { id, coords });
        self.adjacency.push(Vec::new());
        id
    }

    pub fn build_from_roads(roads: &[Road]) -> Self {
        let mut graph = RoutingGraph::new();
        let mut coord_map: HashMap<(i64, i64), usize> = HashMap::new();

        // Quantize coordinates to roughly ~1 meter precision to merge intersections
        let quantize = |c: &Coordinates| -> (i64, i64) {
            ((c.lat * 100_000.0).round() as i64, (c.lon * 100_000.0).round() as i64)
        };

        let mut get_or_create_node = |coords: Coordinates, g: &mut RoutingGraph| -> usize {
            let key = quantize(&coords);
            if let Some(&node_id) = coord_map.get(&key) {
                node_id
            } else {
                let node_id = g.add_node(coords);
                coord_map.insert(key, node_id);
                node_id
            }
        };

        for road in roads {
            if road.coordinates.len() < 2 {
                continue;
            }

            let is_highway = matches!(
                road.highway_type.as_str(),
                "motorway" | "trunk" | "primary" | "secondary" | "tertiary" | "residential" | "service" | "unclassified" | "living_street"
            );
            let is_pedestrian = matches!(
                road.highway_type.as_str(),
                "footway" | "pedestrian" | "path" | "steps" | "sidewalk" | "cycleway"
            );
            let is_cycleway = road.highway_type == "cycleway";

            let driving_allowed = is_highway && road.highway_type != "pedestrian";
            let cycling_allowed = is_cycleway || (is_highway && road.highway_type != "motorway") || road.highway_type == "path";
            let walking_allowed = is_pedestrian || (is_highway && road.highway_type != "motorway" && road.highway_type != "trunk");

            for window in road.coordinates.windows(2) {
                let p1 = window[0];
                let p2 = window[1];
                let dist = haversine_distance(&p1, &p2);
                if dist < 0.1 {
                    continue;
                }

                let u = get_or_create_node(p1, &mut graph);
                let v = get_or_create_node(p2, &mut graph);

                let forward_edge = RoutingEdge {
                    to_node: v,
                    road_id: road.id.clone(),
                    road_name: road.name.clone(),
                    highway_type: road.highway_type.clone(),
                    distance_meters: dist,
                    speed_kmh: TravelMode::Driving.default_speed_kmh(&road.highway_type, road.maxspeed),
                    driving_allowed,
                    cycling_allowed,
                    walking_allowed,
                };
                graph.adjacency[u].push(forward_edge);

                if !road.oneway || !driving_allowed {
                    let mut backward_edge = RoutingEdge {
                        to_node: u,
                        road_id: road.id.clone(),
                        road_name: road.name.clone(),
                        highway_type: road.highway_type.clone(),
                        distance_meters: dist,
                        speed_kmh: TravelMode::Driving.default_speed_kmh(&road.highway_type, road.maxspeed),
                        driving_allowed: !road.oneway && driving_allowed,
                        cycling_allowed,
                        walking_allowed,
                    };
                    // Pedestrians and cyclists can often travel both directions
                    if !driving_allowed {
                        backward_edge.cycling_allowed = cycling_allowed;
                        backward_edge.walking_allowed = walking_allowed;
                    }
                    graph.adjacency[v].push(backward_edge);
                }
            }
        }

        graph
    }

    pub fn find_nearest_node(&self, target: &Coordinates, mode: TravelMode) -> Option<usize> {
        let mut best_node = None;
        let mut min_dist = f64::MAX;

        for node in &self.nodes {
            let has_allowed_edges = self.adjacency[node.id]
                .iter()
                .any(|edge| mode.is_allowed(edge));
            if !has_allowed_edges {
                continue;
            }

            let d = haversine_distance(&node.coords, target);
            if d < min_dist {
                min_dist = d;
                best_node = Some(node.id);
            }
        }
        best_node
    }

    /// A* shortest path search
    pub fn route(
        &self,
        start: &Coordinates,
        end: &Coordinates,
        mode: TravelMode,
    ) -> Option<RouteResult> {
        let start_node = self.find_nearest_node(start, mode)?;
        let end_node = self.find_nearest_node(end, mode)?;

        #[derive(Copy, Clone, PartialEq)]
        struct State {
            cost: f64,
            node: usize,
        }

        impl Eq for State {}
        impl Ord for State {
            fn cmp(&self, other: &Self) -> Ordering {
                other.cost.partial_cmp(&self.cost).unwrap_or(Ordering::Equal)
            }
        }
        impl PartialOrd for State {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut g_score: Vec<f64> = vec![f64::INFINITY; self.nodes.len()];
        let mut came_from: Vec<Option<(usize, usize)>> = vec![None; self.nodes.len()]; // (prev_node, edge_index)
        let mut heap = BinaryHeap::new();

        g_score[start_node] = 0.0;
        let h_start = haversine_distance(&self.nodes[start_node].coords, &self.nodes[end_node].coords);
        heap.push(State {
            cost: h_start,
            node: start_node,
        });

        let mut found = false;
        while let Some(State { cost: _, node }) = heap.pop() {
            if node == end_node {
                found = true;
                break;
            }

            for (edge_idx, edge) in self.adjacency[node].iter().enumerate() {
                if !mode.is_allowed(edge) {
                    continue;
                }

                // Travel time in seconds as cost metric
                let speed_mps = (edge.speed_kmh * 1000.0) / 3600.0;
                let travel_time = edge.distance_meters / speed_mps.max(1.0);
                let tentative_g = g_score[node] + travel_time;

                if tentative_g < g_score[edge.to_node] {
                    came_from[edge.to_node] = Some((node, edge_idx));
                    g_score[edge.to_node] = tentative_g;
                    let h = haversine_distance(
                        &self.nodes[edge.to_node].coords,
                        &self.nodes[end_node].coords,
                    ) / 25.0; // Admissible heuristic
                    heap.push(State {
                        cost: tentative_g + h,
                        node: edge.to_node,
                    });
                }
            }
        }

        if !found {
            return None;
        }

        // Reconstruct path
        let mut path_nodes = vec![end_node];
        let mut edges_used = Vec::new();
        let mut curr = end_node;

        while let Some((prev, edge_idx)) = came_from[curr] {
            edges_used.push(&self.adjacency[prev][edge_idx]);
            path_nodes.push(prev);
            curr = prev;
        }

        path_nodes.reverse();
        edges_used.reverse();

        let mut geometry = Vec::new();
        geometry.push(*start);
        for &n in &path_nodes {
            geometry.push(self.nodes[n].coords);
        }
        geometry.push(*end);

        let total_dist = edges_used.iter().map(|e| e.distance_meters).sum::<f64>();
        let total_duration = edges_used.iter().map(|e| {
            let speed_mps = (e.speed_kmh * 1000.0) / 3600.0;
            e.distance_meters / speed_mps.max(1.0)
        }).sum::<f64>();

        let mut steps = Vec::new();
        let mut step_dist = 0.0;
        let mut step_duration = 0.0;
        let mut current_street = edges_used.first().and_then(|e| e.road_name.clone()).unwrap_or_else(|| "Unnamed Road".to_string());

        for (i, edge) in edges_used.iter().enumerate() {
            let edge_street = edge.road_name.clone().unwrap_or_else(|| "Unnamed Road".to_string());
            let speed_mps = (edge.speed_kmh * 1000.0) / 3600.0;
            let duration = edge.distance_meters / speed_mps.max(1.0);

            if edge_street != current_street && step_dist > 0.0 {
                let maneuver = if i > 0 {
                    let p_prev = self.nodes[path_nodes[i - 1]].coords;
                    let p_curr = self.nodes[path_nodes[i]].coords;
                    let p_next = self.nodes[path_nodes[i + 1]].coords;
                    let b1 = initial_bearing(&p_prev, &p_curr);
                    let b2 = initial_bearing(&p_curr, &p_next);
                    let diff = (b2 - b1 + 360.0) % 360.0;
                    if diff > 45.0 && diff < 160.0 {
                        "turn-right"
                    } else if diff >= 160.0 && diff <= 200.0 {
                        "u-turn"
                    } else if diff > 200.0 && diff < 315.0 {
                        "turn-left"
                    } else {
                        "straight"
                    }
                } else {
                    "depart"
                };

                steps.push(DirectionStep {
                    instruction: format!("Follow {}", current_street),
                    distance_meters: step_dist,
                    duration_seconds: step_duration,
                    coordinates: self.nodes[path_nodes[i]].coords,
                    maneuver: maneuver.to_string(),
                });

                current_street = edge_street;
                step_dist = edge.distance_meters;
                step_duration = duration;
            } else {
                step_dist += edge.distance_meters;
                step_duration += duration;
            }
        }

        if step_dist > 0.0 {
            steps.push(DirectionStep {
                instruction: format!("Continue on {} to destination", current_street),
                distance_meters: step_dist,
                duration_seconds: step_duration,
                coordinates: *end,
                maneuver: "arrive".to_string(),
            });
        }

        let mode_str = match mode {
            TravelMode::Driving => "driving",
            TravelMode::Cycling => "cycling",
            TravelMode::Walking => "walking",
        };

        Some(RouteResult {
            distance_meters: total_dist,
            duration_seconds: total_duration,
            mode: mode_str.to_string(),
            bbox: compute_bounding_box(&geometry),
            geometry,
            steps,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_haversine_saskatoon() {
        // University of Saskatchewan to Broadway & 8th St
        let u_of_s = Coordinates::new(52.1332, -106.6310);
        let broadway = Coordinates::new(52.1180, -106.6570);
        let dist = haversine_distance(&u_of_s, &broadway);
        // Distance should be roughly 2.4 - 2.8 km
        assert!(dist > 2000.0 && dist < 3200.0, "Distance was {}", dist);
    }

    #[test]
    fn test_bearing() {
        let p1 = Coordinates::new(52.0, -106.0);
        let p2 = Coordinates::new(53.0, -106.0); // Directly north
        let b = initial_bearing(&p1, &p2);
        assert!((b - 0.0).abs() < 1e-4 || (b - 360.0).abs() < 1e-4);
    }

    #[test]
    fn test_routing_graph_astar() {
        let roads = vec![
            Road {
                id: "r1".to_string(),
                osm_id: 1,
                name: Some("College Dr".to_string()),
                highway_type: "primary".to_string(),
                oneway: false,
                maxspeed: Some(50),
                surface: None,
                lanes: Some(4),
                coordinates: vec![
                    Coordinates::new(52.1300, -106.6500),
                    Coordinates::new(52.1300, -106.6400),
                    Coordinates::new(52.1300, -106.6300),
                ],
                length_meters: 1400.0,
                source: "OSM".to_string(),
            },
            Road {
                id: "r2".to_string(),
                osm_id: 2,
                name: Some("Preston Ave".to_string()),
                highway_type: "secondary".to_string(),
                oneway: false,
                maxspeed: Some(50),
                surface: None,
                lanes: Some(2),
                coordinates: vec![
                    Coordinates::new(52.1300, -106.6300),
                    Coordinates::new(52.1200, -106.6300),
                ],
                length_meters: 1100.0,
                source: "OSM".to_string(),
            },
        ];

        let graph = RoutingGraph::build_from_roads(&roads);
        assert!(!graph.nodes.is_empty());

        let start = Coordinates::new(52.1300, -106.6500);
        let end = Coordinates::new(52.1200, -106.6300);

        let route = graph.route(&start, &end, TravelMode::Driving);
        assert!(route.is_some());
        let res = route.unwrap();
        assert!(res.distance_meters > 2000.0);
        assert_eq!(res.mode, "driving");
        assert!(!res.steps.is_empty());
    }
}
