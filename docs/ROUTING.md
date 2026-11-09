# Routing Architecture & Navigation Engine

SaskMap features a dual-layer routing engine:

1. **Native Rust Road Graph & A* Pathfinding** (`crates/geo-core` & `services/routing`):
   - Builds an in-memory graph from Saskatoon's road network (38,649 segments).
   - Merges intersection vertices using quantized 1-meter spatial hashing.
   - Computes shortest paths using A* search with Haversine distance heuristic.
   - Supports driving, cycling, and walking modes with speed profiles and access restrictions.
   - Generates turn-by-turn guidance based on bearing differentials.

2. **Self-Hosted Valhalla Engine** (Optional Docker Container):
   - For advanced multi-modal routing, elevation integration, and matrix routing.
   - Accessible via the `routing` profile in `docker-compose.yml`.

## Routing Profiles

| Mode | Allowed Highways | Default Speed | Restrictions |
|---|---|---|---|
| **Driving** | Motorway, trunk, primary, secondary, tertiary, residential | Speed limit (or 50 km/h) | One-way enforced; no pedestrian paths |
| **Cycling** | Cycleway, residential, tertiary, secondary, paths | 15–18 km/h | Motorways forbidden; bi-directional on paths |
| **Walking** | Footway, pedestrian, sidewalk, residential, parks | 4.5 km/h | Motorways and trunks forbidden |

