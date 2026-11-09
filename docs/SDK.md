# SaskMap TypeScript SDK (`@saskmap/sdk`)

The `@saskmap/sdk` package provides typed access to the SaskMap API and MapLibre GL JS integration.

## Installation

```bash
npm install @saskmap/sdk maplibre-gl
```

## Initializing an Embedded Map

```typescript
import { createMap } from '@saskmap/sdk';

const map = await createMap({
  container: 'map-container',
  center: [-106.6700, 52.1332], // Downtown Saskatoon
  zoom: 13,
  pitch: 45, // 3D Tilt
  style: 'light', // 'light' | 'dark' | 'minimal' | 'detailed'
  config: {
    apiBaseUrl: 'http://localhost:8080/api/v1',
  },
});
```

## API Client Usage

```typescript
import { SaskMapClient } from '@saskmap/sdk';

const client = new SaskMapClient({
  apiBaseUrl: 'http://localhost:8080/api/v1',
});

// 1. Search places
const searchRes = await client.searchPlaces({
  q: 'Hospital',
});

// 2. Query nearby amenities
const nearbyRes = await client.getNearbyPlaces({
  lat: 52.1332,
  lon: -106.6310,
  radius: 1500,
  category: 'amenity',
});

// 3. Routing
const route = await client.getDirections({
  from: { lat: 52.1332, lon: -106.6310 },
  to: { lat: 52.1180, lon: -106.6570 },
  mode: 'cycling',
});
```

