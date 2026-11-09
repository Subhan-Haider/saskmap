# Data Import and Update Procedures

This document details how to perform initial imports, incremental updates, and validation runs for Saskatoon map data.

## Initial Import Workflow

1. **Download Raw PBF**:
   ```powershell
   python scripts/download_osm.py
   ```
   This script retrieves `saskatchewan-latest.osm.pbf` and checks the official MD5 checksum before writing to `map-data/downloads/`.

2. **Execute Importer Service**:
   ```powershell
   cargo run --release -p saskmap-importer
   ```
   The importer performs two streaming passes:
   - Pass 1: Indexes all node coordinates within the Saskatoon bounding box and parses point amenities and transit stops.
   - Pass 2: Reconstructs ways, building footprints, road networks, and park polygons.

3. **Check Output**:
   Inspect `map-data/processed/import_report.json` to verify feature counts and processing time.

## Database Seeding (PostGIS)

When running the PostgreSQL container:
```bash
docker exec -i saskmap-postgis psql -U saskmap -d saskmap < database/migrations/001_init_postgis.sql
docker exec -i saskmap-postgis psql -U saskmap -d saskmap < database/migrations/002_create_tables.sql
docker exec -i saskmap-postgis psql -U saskmap -d saskmap < database/migrations/003_spatial_indexes.sql
```

