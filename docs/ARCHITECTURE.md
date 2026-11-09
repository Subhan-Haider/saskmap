# SaskMap System Architecture

## Overview

**SaskMap** is an independent, production-minded, self-hosted mapping and geospatial intelligence platform for Saskatoon, Saskatchewan, Canada. It is architected to eliminate external map dependencies (e.g., Google Maps, Mapbox) and avoid per-request or subscription billing while delivering a sub-millisecond local GIS experience.

```mermaid
flowchart TD
    ClientWeb["SaskMap Web App (React + MapLibre)"] --> Gateway["Nginx Gateway / Reverse Proxy"]
    ClientSDK["External Applications (@saskmap/sdk)"] --> Gateway

    Gateway --> Web["Static Web Host (Vite Dist)"]
    Gateway --> Martin["Martin Vector Tile Server (Port 3000)"]
    Gateway --> API["SaskMap Rust API (Port 8080)"]

    API --> Search["crates/search (Trigram / Spatial Proximity)"]
    API --> RoutingEngine["crates/geo-core (A* Road Graph)"]
    API --> ValhallaBridge["Valhalla Routing Engine (Optional Docker)"]
    API --> NominatimBridge["Nominatim Geocoder (Optional Docker)"]
    API --> PostGIS["PostgreSQL 16 + PostGIS 3.4"]
    API --> Cache["Redis Cache"]

    Importer["saskmap-importer (Rust)"] --> PBF["map-data/downloads/*.osm.pbf"]
    Importer --> PostGIS
    Importer --> GeoJSON["map-data/processed/*.geojson"]
```

## Core Modules & Monorepo Layout

```
saskmap/
  apps/
    web/                 # React 18, Vite, TypeScript, Tailwind CSS, MapLibre GL JS
  services/
    api/                 # Axum, Tokio, REST APIs, GeoJSON / MVT / styles handlers
    importer/            # Native Rust OSM PBF parser, spatial transformer, GeoJSON exporter
    geocoder/            # Geocoding service with Nominatim integration and native fallback
    routing/             # Routing service with Valhalla integration and native A* graph
  crates/
    common/              # Shared error types, API response envelopes, pagination
    geo-core/            # Haversine, bearing, bounding boxes, A* road network graph
    search/              # Inverted index, trigram similarity, proximity ranking
    data-models/         # Domain entities (Place, Road, Building, Park, TransitStop)
  sdk/
    typescript/          # @saskmap/sdk reusable client library
  database/
    migrations/          # SQL DDL for PostGIS, spatial indexes, tables
    seeds/               # Municipal datasets and category taxonomy
  map-data/
    downloads/           # Verified regional PBF downloads (Geofabrik)
    extracts/            # Bounded geographic extracts
    processed/           # Processed JSON, GeoJSON, PMTiles
  map-styles/
    light/               # MapLibre Light Style
    dark/                # MapLibre Dark Style
    minimal/             # MapLibre Minimal Style
    detailed/            # MapLibre Detailed 3D Style
  infrastructure/
    docker/              # Dockerfiles for API, Web, Importer
    nginx/               # Reverse proxy routing
    martin/              # Martin vector tile server configuration
    nominatim/           # Self-hosted Nominatim container
    valhalla/            # Self-hosted Valhalla routing container
  docs/                  # Architectural and operational documentation
```

