# SaskMap REST API Reference

Base Path: `/api/v1`

All responses follow the standard `ApiResponse<T>` envelope:
```json
{
  "success": true,
  "data": { ... },
  "error": null,
  "metadata": {
    "timestamp": "2026-11-08T21:00:00Z",
    "version": "1.0.0",
    "count": 25
  }
}
```

## Endpoints

### 1. System Health & Metadata

#### `GET /health` or `GET /api/v1/health`
Returns system status.
```json
{
  "status": "healthy",
  "service": "saskmap-api",
  "city": "Saskatoon, SK",
  "timestamp": "2026-11-08T21:00:00Z"
}
```

#### `GET /api/v1/categories`
Returns top-level place categories with icon identifiers.

### 2. Places & Points of Interest

#### `GET /api/v1/places`
Query Parameters:
- `category` (optional): Filter by category or subcategory
- `page` (optional, default 1)
- `limit` (optional, default 20, max 100)

#### `GET /api/v1/places/:id`
Fetch place details by internal ID.

### 3. Search & Geocoding

#### `GET /api/v1/search`
Query Parameters:
- `q`: Search query text
- `category` (optional)
- `lat` (optional): User latitude for proximity ranking
- `lon` (optional): User longitude
- `radius` (optional): Search radius in meters

#### `GET /api/v1/nearby`
Find places within a geographic radius.
Query Parameters:
- `lat` (required): Center latitude
- `lon` (required): Center longitude
- `radius` (optional, default 1000 meters)
- `category` (optional)

#### `GET /api/v1/geocode`
Geocode an address or place name to Saskatoon coordinates.

#### `GET /api/v1/reverse-geocode`
Resolve coordinates to nearest named place or address.

### 4. Routing & Directions

#### `GET /api/v1/directions`
Query Parameters:
- `from_lat` (required)
- `from_lon` (required)
- `to_lat` (required)
- `to_lon` (required)
- `mode` (optional: `driving`, `walking`, `cycling`, default: `driving`)

Returns:
- `distance_meters`: Total route distance
- `duration_seconds`: Estimated travel time
- `geometry`: Array of `[lon, lat]` points
- `steps`: Turn-by-turn navigation instructions with maneuvers
- `bbox`: Route bounding box

### 5. Vector Tiles & Layers

#### `GET /api/v1/layers/:layer_name`
Serves GeoJSON feature collections (`buildings`, `roads`, `parks`, `places`, `transit`).

#### `GET /api/v1/styles/:style_name`
Serves MapLibre GL style JSON (`light`, `dark`, `minimal`, `detailed`).

### 6. Coverage & Data Sources

#### `GET /api/v1/coverage/stats`
Returns aggregated dataset statistics, totals by source, totals by category, and duplicate merge counts.

#### `GET /api/v1/coverage/sources`
Returns legal provenance metadata and version details for all configured sources.

#### `GET /api/v1/coverage/grid`
Calculates spatial density across an 8x8 Saskatoon bounding grid (`density_level`: `low`, `medium`, `high`).

### 7. Community Submissions & Moderation

#### `POST /api/v1/submissions`
Submit a new missing location. Request body:
```json
{
  "name": "Prairie Sun Brewery",
  "category": "amenity",
  "subcategory": "pub",
  "lat": 52.1265,
  "lon": -106.6698,
  "address": "650 Quebec Ave, Saskatoon, SK",
  "phone": "+1-306-343-7000",
  "website": "https://prairiesun.ca",
  "notes": "Verified local business"
}
```

#### `GET /api/v1/submissions`
List all pending community submissions.

#### `POST /api/v1/submissions/:id/approve`
Approve a pending submission, immediately publishing it to the master places database and search index.

#### `POST /api/v1/submissions/:id/reject`
Reject an invalid or unverified submission.


