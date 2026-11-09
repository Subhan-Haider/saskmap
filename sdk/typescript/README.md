# @saskmap/sdk

Official TypeScript/JavaScript SDK for **SaskMap** — the self-hosted mapping and geospatial platform for Saskatoon, Saskatchewan, Canada.

## Features

- Complete TypeScript definitions.
- Works in modern browsers, Node.js, Next.js, Vite, and React Native.
- MapLibre GL JS integration helper (`createMap`).
- Full API access:
  - Place search with typo tolerance and category filtering.
  - Reverse and forward geocoding.
  - Directions & turn-by-turn routing (driving, walking, cycling).
  - Nearby amenities search.
  - 3D building data access.

## Installation

```bash
npm install @saskmap/sdk maplibre-gl
```

## Quick Start: Interactive Map

```typescript
import { createMap } from '@saskmap/sdk';
import 'maplibre-gl/dist/maplibre-gl.css';

const map = await createMap({
  container: 'map-container',
  center: [-106.6700, 52.1332], // Downtown Saskatoon
  zoom: 13,
  style: 'light', // 'light' | 'dark' | 'minimal' | 'detailed'
  config: {
    apiBaseUrl: 'http://localhost:8080/api/v1',
  },
});
```

## API Client

```typescript
import { SaskMapClient } from '@saskmap/sdk';

const client = new SaskMapClient({
  apiBaseUrl: 'http://localhost:8080/api/v1',
});

// Search for places in Saskatoon
const { hits } = await client.searchPlaces({
  q: 'Broadway Cafe',
});
console.log(hits);

// Find places near University of Saskatchewan
const nearby = await client.getNearbyPlaces({
  lat: 52.1332,
  lon: -106.6310,
  radius: 1000,
  category: 'amenity',
});

// Calculate routes
const route = await client.getDirections({
  from: { lat: 52.1332, lon: -106.6310 },
  to: { lat: 52.1180, lon: -106.6570 },
  mode: 'driving', // 'driving' | 'walking' | 'cycling'
});
console.log(`Distance: ${route.distance_meters}m, Duration: ${route.duration_seconds}s`);
```

## License

MIT OR Apache-2.0

