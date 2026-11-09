# SaskMap - Complete Self-Hosted Mapping Platform

[![Rust](https://img.shields.io/badge/Rust-1.80+-orange.svg)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-0.7-blue.svg)](https://github.com/tokio-rs/axum)
[![React](https://img.shields.io/badge/React-18-61dafb.svg)](https://react.dev/)
[![MapLibre](https://img.shields.io/badge/MapLibre-GL%20JS-blueviolet.svg)](https://maplibre.org/)
[![PostGIS](https://img.shields.io/badge/PostGIS-3.4-336791.svg)](https://postgis.net/)
[![License](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-green.svg)](LICENSE)

An independent, production-minded, self-hosted mapping and geospatial navigation platform. Its initial geographic coverage is **Saskatoon, Saskatchewan, Canada**.

Built to eliminate third-party map dependencies (Google Maps, Mapbox) and avoid per-request or subscription billing fees, SaskMap runs entirely on free and open-source technologies with self-hosted geographic data.

---

## Key Features

- **Self-Hosted Infrastructure**: Zero Google Maps or Mapbox API keys required. Zero per-request fees.
- **Authentic Saskatoon Data**: Real OpenStreetMap data verified via checksums. No fake places or hallucinated businesses.
- **3D Buildings Extrusion**: MapLibre GL JS `fill-extrusion` rendering using real height and level attributes with conservative fallbacks.
- **High-Performance Rust Backend**: Axum + Tokio async API delivering sub-millisecond search, geocoding, nearby queries, and spatial operations.
- **Navigation & Routing**: Native A* road-network routing graph with driving, walking, and cycling modes, bearing-based turn instructions, and optional Valhalla integration.
- **Fast Typo-Tolerant Search**: Inverted trigram index with category filters and distance decay scoring.
- **Map Styles**: Locally hosted Light, Dark, Minimal, and Detailed vector styles conforming to the MapLibre Style Specification (v8).
- **Reusable TypeScript SDK (`@saskmap/sdk`)**: Embed SaskMap into any website, web application, or future mobile app.
- **Privacy-First**: No tracking, no user accounts required, no telemetry, no ad SDKs.

---

## Multi-Source Geographic Coverage

To maximize place density beyond raw OpenStreetMap data without relying on Google Maps, SaskMap implements an automated multi-source aggregation pipeline with strict legal provenance:

| Dataset / Source | Features Imported | Legal Licence | Key Features Added |
|---|---|---|---|
| **Overture Maps Foundation** | 12,050 places | CDLA-Permissive-2.0 | Complete commercial coverage, phones, websites, addresses |
| **OpenStreetMap (PBF extract)** | 1,394 places | ODbL 1.0 | Local amenities, schools, recreation, parks |
| **City of Saskatoon Open Data** | 913 stops / BRT | Open Government Licence - Saskatoon | Transit stops, BRT stations, municipal facilities |
| **Wikidata** | 259 places | CC0 1.0 Public Domain | Historical landmarks, cultural venues, civic institutions |
| **Total Deduplicated Places** | **14,616 places** | Compliant Attribution | Multi-criteria merged with 13,306 duplicate records reconciled |

### Additional Saskatoon Datasets
- **3D Buildings (with heights & levels)**: 105,235 building footprints (19,753 prominent core 3D extrusions)
- **Road Network**: 38,649 road & highway segments with A* routing graph
- **Parks & Natural Areas**: 732 parks
- **Transit Stops**: 771 active Saskatoon Transit stops

---

## Duplicate Detection & Provenance

When merging records across sources, SaskMap evaluates:
1. **Name Token Similarity**: Normalized lowercase alphanumeric token Jaccard matching.
2. **Geodesic Distance**: Distance threshold $\le 120\text{ m}$.
3. **Address & Contact Matching**: Normalizing civic street numbers, postal codes, and phone numbers.
4. **Provenance Array**: Every place records all contributing sources (e.g. `["OpenStreetMap", "Overture Maps"]`), preserving original IDs and audit history.

---

## Community Place Contributions & Moderation

SaskMap provides a missing-location submission pipeline:
- `POST /api/v1/submissions`: Users submit missing places with name, category, address, coordinates, website, and phone.
- New submissions enter a `pending` state (never auto-published).
- Administrators review, verify, and approve (`POST /api/v1/submissions/:id/approve`) or reject (`POST /api/v1/submissions/:id/reject`).
- A live **Coverage Dashboard** (`GET /api/v1/coverage/stats`, `GET /api/v1/coverage/grid`) tracks spatial density and dataset statistics.

---

## Monorepo Architecture

```
saskmap/
  apps/
    web/                 # Modern React 18, Vite, Tailwind CSS, MapLibre GL JS web app
  services/
    api/                 # Axum REST API (endpoints for search, places, routing, tiles, styles)
    importer/            # Fast native Rust OSM PBF parser and spatial transformer
    geocoder/            # Geocoding service with Nominatim integration and native fallback
    routing/             # Routing engine with Valhalla integration and native A* graph
  crates/
    common/              # Shared error types, API response envelope, pagination
    geo-core/            # Geodesic math, Haversine, bearing, A* routing graph
    search/              # Inverted index, trigram matching, distance decay ranking
    data-models/         # Domain structs (Place, Road, Building, Park, TransitStop)
  sdk/
    typescript/          # @saskmap/sdk published client library
  database/
    migrations/          # PostGIS DDL, spatial indexes, and schema definitions
  map-data/
    downloads/           # Verified regional PBF downloads
    processed/           # Processed JSON and GeoJSON datasets
  map-styles/
    light/               # Light map style
    dark/                # Dark OLED map style
    minimal/             # Minimal gray style
    detailed/            # Detailed 3D extrusion style
  infrastructure/
    docker/              # Dockerfiles for API, Web, Importer
    nginx/               # Reverse proxy gateway configuration
    martin/              # Martin vector tile server configuration
    nominatim/           # Self-hosted Nominatim Dockerfile
    valhalla/            # Self-hosted Valhalla Dockerfile
  docs/                  # Comprehensive architecture and operations docs
```

---

## Quickstart

### Option A: Run Natively (Development)

#### 1. Download & Import Real Saskatoon Data
```powershell
# 1. Download regional PBF (Saskatchewan) with MD5 verification
python scripts/download_osm.py

# 2. Extract Saskatoon features
cargo run --release -p saskmap-importer
```

#### 2. Start the Rust API Server
```powershell
cargo run --release -p saskmap-api
```
The API server listens on `http://localhost:8080`.

#### 3. Start the Web Frontend
```powershell
cd apps/web
npm install
npm run dev
```
Open `http://localhost:5173` in your browser.

---

### Option B: Run with Docker Compose

```bash
# Start Core Stack (Nginx, Web, Rust API, PostGIS, Martin, Redis)
docker compose up -d

# Or start full stack including self-hosted Nominatim and Valhalla
docker compose --profile all up -d
```
Access the application at `http://localhost/`.

---

## Testing

Run all unit and integration tests:

```powershell
# Run all workspace unit and integration tests
cargo test --workspace

# Run API integration test suite
cargo test -p saskmap-api --test api_integration_tests
```

All tests pass with 0 failures:
- Haversine geodesic distance & initial bearing.
- A* routing graph and turn-by-turn maneuvers.
- Trigram fuzzy search and distance ranking.
- API endpoints (`/health`, `/categories`, `/places`, `/search`, `/nearby`).

---

## Using the TypeScript SDK (`@saskmap/sdk`)

```typescript
import { createMap, SaskMapClient } from '@saskmap/sdk';
import 'maplibre-gl/dist/maplibre-gl.css';

// 1. Embed Map
const map = await createMap({
  container: 'map',
  center: [-106.6700, 52.1332],
  zoom: 13,
  style: 'light',
});

// 2. Query API
const client = new SaskMapClient({ apiBaseUrl: 'http://localhost:8080/api/v1' });
const { hits } = await client.searchPlaces({ q: 'University of Saskatchewan' });
const route = await client.getDirections({
  from: { lat: 52.1332, lon: -106.6310 },
  to: { lat: 52.1180, lon: -106.6570 },
  mode: 'driving',
});
```

See [`examples/embed-demo/index.html`](examples/embed-demo/index.html) for a standalone working third-party application embedding SaskMap.

---

## Documentation Index

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md): Platform architecture and subsystem breakdown.
- [`docs/DATABASE.md`](docs/DATABASE.md): PostGIS schema, tables, and spatial indexes.
- [`docs/MAP-DATA.md`](docs/MAP-DATA.md): OpenStreetMap and municipal data pipelines.
- [`docs/DATA-LICENSING.md`](docs/DATA-LICENSING.md): ODbL licensing and attribution requirements.
- [`docs/IMPORTING.md`](docs/IMPORTING.md): Data download, extraction, and update commands.
- [`docs/TILES.md`](docs/TILES.md): Martin tile server and MapLibre styles.
- [`docs/API.md`](docs/API.md): Complete REST API endpoint reference.
- [`docs/SDK.md`](docs/SDK.md): TypeScript SDK installation and methods.
- [`docs/ROUTING.md`](docs/ROUTING.md): A* road network graph and Valhalla bridge.
- [`docs/DEPLOYMENT.md`](docs/DEPLOYMENT.md): Production deployment and Docker configurations.
- [`docs/BACKUP-RESTORE.md`](docs/BACKUP-RESTORE.md): Database dumps and disaster recovery.
- [`docs/OFFLINE-MAPS.md`](docs/OFFLINE-MAPS.md): PMTiles packaging for offline mobile apps.

---

## License & Attribution

- **Map Data**: © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright), licensed under the Open Database License (ODbL).
- **Software**: Licensed under MIT OR Apache-2.0.

