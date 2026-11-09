# Future Offline Maps Architecture

SaskMap is designed to facilitate future offline operation on mobile devices (Android) and standalone field laptops.

## Offline Architecture

```mermaid
flowchart LR
    PMTiles["Saskatoon PMTiles Archive"] --> MapLibreNative["MapLibre GL Mobile / Offline Engine"]
    SQLite["Local SQLite / Spatialite Cache"] --> OfflineSearch["Local Trigram Search Engine"]
    LocalGraph["Serialized A* Graph"] --> OfflineRouting["On-Device Routing Engine"]
```

## PMTiles Vector Tile Packaging

1. Extract Saskatoon bounding box as PMTiles:
   ```bash
   martin-cp --mbtiles map-data/processed/saskatoon.mbtiles map-data/processed/saskatoon.pmtiles
   ```
2. The `@saskmap/sdk` can read local PMTiles files directly via the PMTiles protocol without requiring a live tile server.

## Current Readiness

- Map styles reference relative tile and GeoJSON paths.
- All map assets, glyphs, and layer specifications are self-hosted with zero external CDN requirements.
- Full offline claims must only be made once on-device search, geocoding, and routing run locally without network access.

