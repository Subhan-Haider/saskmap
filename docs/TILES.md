# Vector Tile Infrastructure

## Vector Tile Server: Martin

SaskMap uses [Martin](https://maplibre.org/martin/) as its high-performance vector tile server.

### Features Supported

- PostGIS-backed dynamic MVT (Mapbox Vector Tile) generation.
- PMTiles archive serving for offline / static hosting.
- MBTiles archive serving.
- TileJSON 3.0.0 metadata endpoints.

### Tile URLs

```
# Vector tile requests:
GET /tiles/{source}/{z}/{x}/{y}.mvt

# Metadata:
GET /tiles/metadata.json
GET /api/v1/tiles/metadata.json
```

### Self-Hosted GeoJSON Layers

For development and edge environments where Martin is not running, the SaskMap API natively serves optimized GeoJSON layers with Gzip compression:

```
GET /api/v1/layers/buildings.geojson
GET /api/v1/layers/roads.geojson
GET /api/v1/layers/parks.geojson
GET /api/v1/layers/places.geojson
GET /api/v1/layers/transit.geojson
```

### Custom Map Styles

Map styles conforming to the MapLibre Style Specification (v8) are served from `/api/v1/styles/{name}.json`:
- `light`: Clean, high-contrast light style.
- `dark`: Low-light OLED dark mode style.
- `minimal`: Grayscale roads and buildings for data overlays.
- `detailed`: Full detail with 3D buildings, transit stops, and green spaces.

