# Saskatoon Geographic Data Pipeline

## Data Acquisition & Provenance

SaskMap imports authentic, verifiable geographic data from:
1. **OpenStreetMap (OSM)** via Geofabrik Saskatchewan Regional Extract.
2. **City of Saskatoon Open Data Portal** (`https://www.saskatoon.ca/services-residents/connect-your-city/open-data`).

No synthetic, fabricated, or simulated businesses or coordinates are permitted.

## Geographic Extents

- **South Latitude**: 52.05° N (Buffer: 52.02° N)
- **North Latitude**: 52.22° N (Buffer: 52.25° N)
- **West Longitude**: -106.82° W (Buffer: -106.88° W)
- **East Longitude**: -106.50° W (Buffer: -106.45° W)

## Import Verification

```bash
# 1. Download official Saskatchewan PBF and verify MD5 checksum:
python scripts/download_osm.py

# 2. Run the Rust spatial importer:
cargo run --release -p saskmap-importer
```

### Verified Dataset Metrics (Initial Saskatoon Import)

| Feature Type | Extracted Count | Source | Format |
|---|---|---|---|
| Places of Interest | 1,401 | OpenStreetMap | JSON / GeoJSON |
| Buildings (3D Footprints) | 105,235 | OpenStreetMap | JSON / GeoJSON |
| Road Network Segments | 38,649 | OpenStreetMap | JSON / GeoJSON |
| Parks & Recreation Grounds | 732 | OpenStreetMap | JSON / GeoJSON |
| Saskatoon Transit Bus Stops | 771 | OpenStreetMap | JSON / GeoJSON |
| Processing Time | 5.28 seconds | Native Rust Multithreaded | — |

