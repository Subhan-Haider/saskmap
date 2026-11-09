# Database Design & PostGIS Schema

SaskMap uses PostgreSQL 16 with PostGIS 3.4 for spatial persistence and geographic indexing.

## Spatial Coordinate Reference System (CRS)

- **Storage CRS**: EPSG:4326 (WGS 84 latitude/longitude)
- **Calculations**: Haversine Great Circle geodesic metric calculations in `crates/geo-core`.

## Tables Overview

### 1. `places`
Stores points of interest, businesses, clinics, schools, public services, and amenities.
- `id`: Unique identifier (e.g., `node_12345678`)
- `osm_id`: Upstream OpenStreetMap node or way identifier
- `name`: Official display name
- `category`: Primary classification (`amenity`, `shop`, `healthcare`, `leisure`, `tourism`, `transit`)
- `subcategory`: Specific type (`cafe`, `hospital`, `pharmacy`, `supermarket`)
- `geom`: `GEOMETRY(Point, 4326)`
- `address`: Formatted civic street address
- `phone`: Contact telephone
- `website`: Official URL
- `opening_hours`: Opening schedule
- `wheelchair`: Wheelchair accessibility
- `source`: Provenance (`OpenStreetMap`)
- `last_updated`: Timestamp of last sync
- `tags`: Additional key-value properties (`JSONB`)

### 2. `buildings`
Stores building polygons, 3D heights, and floor levels.
- `id`: Unique identifier
- `osm_id`: OpenStreetMap way identifier
- `name`: Building name if available
- `building_type`: Classification (`commercial`, `apartments`, `university`, `yes`)
- `height`: Physical height in meters (for 3D extrusion)
- `levels`: Number of above-ground storeys
- `min_height`: Extrusion base height (meters)
- `min_level`: Lowest storey level
- `geom`: `GEOMETRY(Polygon, 4326)`
- `address`: Civic address

### 3. `roads`
Stores road network segments, speed limits, lane counts, and one-way restrictions.
- `id`: Unique identifier
- `osm_id`: OpenStreetMap way identifier
- `name`: Street name (e.g., `Idylwyld Dr N`, `Broadway Ave`)
- `highway_type`: Functional road classification (`motorway`, `primary`, `secondary`, `residential`, `cycleway`, `footway`)
- `oneway`: Boolean direction constraint
- `maxspeed`: Speed limit in km/h
- `surface`: Paved / asphalt / gravel
- `lanes`: Number of vehicular lanes
- `geom`: `GEOMETRY(LineString, 4326)`
- `length_meters`: Precomputed segment length

### 4. `parks`
Stores public parks, nature reserves, sports fields, and public green spaces.
- `id`: Identifier
- `name`: Park name (e.g., `Kinsmen Park`, `Meewasin Trail`)
- `leisure_type`: `park`, `garden`, `pitch`, `nature_reserve`
- `geom`: `GEOMETRY(Polygon, 4326)`
- `area_sqm`: Calculated surface area

### 5. `transit_stops`
Stores Saskatoon Transit bus stops and terminals.
- `id`: Identifier
- `name`: Stop name or intersection
- `stop_type`: `bus`
- `operator`: `Saskatoon Transit`
- `ref_code`: Stop number (e.g., `Stop #4512`)
- `geom`: `GEOMETRY(Point, 4326)`

## Indexes

- **Spatial Indexes**: GiST indexes on `geom` columns across all tables.
- **Trigram Text Indexes**: GIN trigram indexes on `name` columns using `pg_trgm` for fast substring and fuzzy matching.
- **B-tree Indexes**: On `category`, `subcategory`, `osm_id`.

