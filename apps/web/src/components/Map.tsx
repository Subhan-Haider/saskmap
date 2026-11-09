import React, { useEffect, useRef } from 'react';
import maplibregl from 'maplibre-gl';
import { useMapStore } from '../store/useMapStore';

export const MapView: React.FC = () => {
  const mapContainer = useRef<HTMLDivElement>(null);
  const mapRef = useRef<maplibregl.Map | null>(null);
  const selectedMarkerRef = useRef<maplibregl.Marker | null>(null);
  const userMarkerRef = useRef<maplibregl.Marker | null>(null);
  const isInitialMount = useRef(true);

  const {
    currentStyle,
    is3DEnabled,
    pitch,
    bearing,
    selectedPlace,
    selectedCategory,
    userLocation,
    isTrackingLocation,
    activeRoute,
    showBuildings,
    showPlaces,
    setSelectedPlace,
    setSelectedBuilding,
    setPitch,
    setBearing,
  } = useMapStore();

  // Compute hierarchical POI filter (Google Maps / Apple Maps style labels)
  const getPlaceFilter = (catFilter: string | null): any => {
    if (!catFilter) {
      return [
        'any',
        ['==', ['get', 'rank'], 1],
        ['all', ['>=', ['zoom'], 14.3], ['==', ['get', 'rank'], 2]],
        ['all', ['>=', ['zoom'], 15.5], ['==', ['get', 'rank'], 3]],
        ['all', ['>=', ['zoom'], 17.0], ['==', ['get', 'rank'], 4]],
      ];
    }
    return [
      'all',
      ['==', ['get', 'category'], catFilter],
      [
        'any',
        ['<=', ['get', 'rank'], 2],
        ['>=', ['zoom'], 13.5],
      ],
    ];
  };

  // Helper to generate self-contained style specification
  const getStyleSpec = (styleName: string) => {
    const isDark = styleName === 'dark';
    const isMinimal = styleName === 'minimal';

    // Self-hosted OpenStreetMap tile cache served through saskmap-api
    const tileUrl = `${window.location.origin}/tiles/{z}/{x}/{y}.png`;

    return {
      version: 8,
      name: `SaskMap ${styleName}`,
      glyphs: 'https://demotiles.maplibre.org/font/{fontstack}/{range}.pbf',
      center: [-106.6700, 52.1332],
      zoom: 13,
      sources: {
        'base-tiles': {
          type: 'raster',
          tiles: [tileUrl],
          tileSize: 256,
          attribution: '© OpenStreetMap contributors',
        },
        'buildings': {
          type: 'geojson',
          data: '/api/v1/layers/buildings.geojson',
        },
        'places': {
          type: 'geojson',
          data: '/api/v1/layers/places.geojson',
        },
      },
      layers: [
        {
          id: 'background',
          type: 'background',
          paint: {
            'background-color': isDark ? '#0f172a' : '#f8fafc',
          },
        },
        {
          id: 'base-tiles-layer',
          type: 'raster',
          source: 'base-tiles',
          minzoom: 0,
          maxzoom: 19,
          paint: isDark
            ? {
                'raster-brightness-max': 0.65,
                'raster-contrast': 0.25,
                'raster-saturation': -0.85,
              }
            : isMinimal
            ? {
                'raster-saturation': -0.9,
                'raster-brightness-max': 0.95,
              }
            : {},
        },
        {
          id: 'buildings-3d',
          type: 'fill-extrusion',
          source: 'buildings',
          minzoom: 13,
          paint: {
            'fill-extrusion-color': [
              'interpolate', ['linear'], ['get', 'height'],
              0, isDark ? '#1e293b' : '#cbd5e1',
              15, isDark ? '#334155' : '#94a3b8',
              35, isDark ? '#475569' : '#64748b',
              70, isDark ? '#059669' : '#047857',
            ],
            'fill-extrusion-height': ['get', 'height'],
            'fill-extrusion-base': ['get', 'min_height'],
            'fill-extrusion-opacity': 0.88,
          },
        },
        // Google Maps & Apple Maps style clean typography labels (ZERO DOTS)
        {
          id: 'places-labels',
          type: 'symbol',
          source: 'places',
          minzoom: 13.0,
          filter: getPlaceFilter(selectedCategory),
          layout: {
            'text-field': ['get', 'name'],
            'text-font': ['Open Sans Semibold', 'Arial Unicode MS Bold'],
            'text-size': [
              'interpolate', ['linear'], ['zoom'],
              13, 10.5,
              15, 12,
              17, 13.5,
            ],
            'text-anchor': 'center',
            'text-max-width': 9,
            'text-optional': true,
          },
          paint: {
            'text-color': isDark ? '#f8fafc' : ['get', 'label_color'],
            'text-halo-color': isDark ? '#0f172a' : '#ffffff',
            'text-halo-width': 2.0,
            'text-halo-blur': 0.5,
          },
        },
      ],
    } as any;
  };

  const setupRouteLayer = (map: maplibregl.Map) => {
    if (!map.getSource('route')) {
      map.addSource('route', {
        type: 'geojson',
        data: {
          type: 'FeatureCollection',
          features: [],
        },
      });

      map.addLayer({
        id: 'route-casing',
        type: 'line',
        source: 'route',
        layout: {
          'line-join': 'round',
          'line-cap': 'round',
        },
        paint: {
          'line-color': '#064e3b',
          'line-width': 8,
        },
      });

      map.addLayer({
        id: 'route-line',
        type: 'line',
        source: 'route',
        layout: {
          'line-join': 'round',
          'line-cap': 'round',
        },
        paint: {
          'line-color': '#10b981',
          'line-width': 5,
        },
      });
    }
  };

  // Initialize Map
  useEffect(() => {
    if (!mapContainer.current || mapRef.current) return;

    const map = new maplibregl.Map({
      container: mapContainer.current,
      style: getStyleSpec(currentStyle),
      center: [-106.6700, 52.1332],
      zoom: 13.5,
      minZoom: 9,
      maxZoom: 19,
      pitch: pitch,
      bearing: bearing,
      fadeDuration: 0,
      maxBounds: [
        [-111.0, 49.0],
        [-101.0, 55.0],
      ],
    });

    (window as any)._saskMapInstance = map;
    map.addControl(new maplibregl.ScaleControl({ unit: 'metric' }), 'bottom-right');

    const handlePlaceClick = (e: any) => {
      if (!e.features || e.features.length === 0) return;
      const feat = e.features[0];
      const props = feat.properties as any;
      const geom = feat.geometry as any;

      setSelectedPlace({
        id: props.id,
        osm_id: props.osm_id || 0,
        name: props.name || 'Unnamed Place',
        category: props.category || 'amenity',
        subcategory: props.subcategory,
        coordinates: { lat: geom.coordinates[1], lon: geom.coordinates[0] },
        address: props.address,
        phone: props.phone,
        website: props.website,
        opening_hours: props.opening_hours,
        source: props.source || 'OpenStreetMap',
        provenance: props.provenance
          ? typeof props.provenance === 'string'
            ? JSON.parse(props.provenance)
            : props.provenance
          : ['OpenStreetMap'],
        last_updated: new Date().toISOString(),
        tags: {},
      });
    };

    map.on('load', () => {
      setupRouteLayer(map);

      // Handle clicks on place text labels
      map.on('click', 'places-labels', handlePlaceClick);

      // Handle building clicks
      map.on('click', 'buildings-3d', (e) => {
        if (!e.features || e.features.length === 0) return;
        const feat = e.features[0];
        const props = feat.properties as any;
        setSelectedBuilding(props);
      });

      // Pointer cursors
      map.on('mouseenter', 'places-labels', () => {
        map.getCanvas().style.cursor = 'pointer';
      });
      map.on('mouseleave', 'places-labels', () => {
        map.getCanvas().style.cursor = '';
      });
      map.on('mouseenter', 'buildings-3d', () => {
        map.getCanvas().style.cursor = 'pointer';
      });
      map.on('mouseleave', 'buildings-3d', () => {
        map.getCanvas().style.cursor = '';
      });

      map.on('rotate', () => setBearing(map.getBearing()));
      map.on('pitch', () => setPitch(map.getPitch()));
    });

    map.on('styledata', () => {
      setupRouteLayer(map);
    });

    map.on('error', (e) => {
      console.warn('Map notice:', e.error?.message || e);
    });

    mapRef.current = map;

    return () => {
      if (selectedMarkerRef.current) {
        selectedMarkerRef.current.remove();
        selectedMarkerRef.current = null;
      }
      if (userMarkerRef.current) {
        userMarkerRef.current.remove();
        userMarkerRef.current = null;
      }
      map.remove();
      mapRef.current = null;
      delete (window as any)._saskMapInstance;
    };
  }, []);

  // Update style when changed
  useEffect(() => {
    if (isInitialMount.current) {
      isInitialMount.current = false;
      return;
    }
    const map = mapRef.current;
    if (!map) return;
    map.setStyle(getStyleSpec(currentStyle));
  }, [currentStyle]);

  // Update Category Filter dynamically
  useEffect(() => {
    const map = mapRef.current;
    if (!map || !map.isStyleLoaded()) return;

    const filter = getPlaceFilter(selectedCategory);
    if (map.getLayer('places-labels')) {
      map.setFilter('places-labels', filter);
    }
  }, [selectedCategory]);

  // Render & track live pulsing blue dot (Google Maps style)
  useEffect(() => {
    const map = mapRef.current;
    if (!map) return;

    if (!userLocation) {
      if (userMarkerRef.current) {
        userMarkerRef.current.remove();
        userMarkerRef.current = null;
      }
      return;
    }

    if (!userMarkerRef.current) {
      const el = document.createElement('div');
      el.className = 'saskmap-live-location';
      el.innerHTML = `
        <div style="
          position: relative;
          width: 44px;
          height: 44px;
          display: flex;
          align-items: center;
          justify-content: center;
          pointer-events: none;
        ">
          <!-- Expanding pulsating radar ring -->
          <div style="
            position: absolute;
            width: 40px;
            height: 40px;
            border-radius: 50%;
            background: rgba(37, 99, 235, 0.28);
            border: 1.5px solid rgba(37, 99, 235, 0.55);
            animation: ping 2s cubic-bezier(0, 0, 0.2, 1) infinite;
          "></div>
          <!-- Solid central blue location beacon -->
          <div style="
            position: relative;
            width: 17px;
            height: 17px;
            border-radius: 50%;
            background: #2563eb;
            border: 3px solid #ffffff;
            box-shadow: 0 2px 10px rgba(0,0,0,0.4);
          "></div>
        </div>
      `;
      userMarkerRef.current = new maplibregl.Marker({ element: el, anchor: 'center' })
        .setLngLat([userLocation.lon, userLocation.lat])
        .addTo(map);
    } else {
      userMarkerRef.current.setLngLat([userLocation.lon, userLocation.lat]);
    }
  }, [userLocation]);

  // Update 3D Pitch
  useEffect(() => {
    const map = mapRef.current;
    if (!map) return;
    map.easeTo({
      pitch: is3DEnabled ? 50 : 0,
      duration: 1000,
    });
  }, [is3DEnabled]);

  // Update Selected Place: Dropping an authentic Google Maps Red Pin
  useEffect(() => {
    const map = mapRef.current;
    if (!map) return;

    if (!selectedPlace) {
      if (selectedMarkerRef.current) {
        selectedMarkerRef.current.remove();
        selectedMarkerRef.current = null;
      }
      return;
    }

    // Remove existing marker if any
    if (selectedMarkerRef.current) {
      selectedMarkerRef.current.remove();
    }

    // Create an authentic Google Maps style red teardrop location pin
    const el = document.createElement('div');
    el.className = 'saskmap-drop-pin';
    el.innerHTML = `
      <div style="
        width: 32px;
        height: 32px;
        background: #ef4444;
        border: 2.5px solid #ffffff;
        border-radius: 50% 50% 50% 0;
        transform: rotate(-45deg);
        box-shadow: 0 4px 12px rgba(0,0,0,0.35);
        display: flex;
        align-items: center;
        justify-content: center;
        cursor: pointer;
      ">
        <div style="
          width: 10px;
          height: 10px;
          background: #ffffff;
          border-radius: 50%;
          transform: rotate(45deg);
        "></div>
      </div>
    `;

    const marker = new maplibregl.Marker({ element: el, anchor: 'bottom' })
      .setLngLat([selectedPlace.coordinates.lon, selectedPlace.coordinates.lat])
      .addTo(map);

    selectedMarkerRef.current = marker;

    map.flyTo({
      center: [selectedPlace.coordinates.lon, selectedPlace.coordinates.lat],
      zoom: 16,
      pitch: is3DEnabled ? 50 : 0,
      essential: true,
      duration: 1200,
    });
  }, [selectedPlace]);

  // Update Route geometry
  useEffect(() => {
    const map = mapRef.current;
    if (!map) return;

    const routeSource = map.getSource('route') as maplibregl.GeoJSONSource | undefined;
    if (!routeSource) return;

    if (!activeRoute || activeRoute.geometry.length === 0) {
      routeSource.setData({
        type: 'FeatureCollection',
        features: [],
      });
      return;
    }

    const coordinates = activeRoute.geometry.map((c) => [c.lon, c.lat]);
    routeSource.setData({
      type: 'FeatureCollection',
      features: [
        {
          type: 'Feature',
          geometry: {
            type: 'LineString',
            coordinates,
          },
          properties: {},
        },
      ],
    });

    const bounds = new maplibregl.LngLatBounds(
      [activeRoute.bbox.min_lon, activeRoute.bbox.min_lat],
      [activeRoute.bbox.max_lon, activeRoute.bbox.max_lat]
    );

    map.fitBounds(bounds, {
      padding: { top: 80, bottom: 80, left: 380, right: 80 },
      duration: 1200,
    });
  }, [activeRoute]);

  // Toggle Layer visibility
  useEffect(() => {
    const map = mapRef.current;
    if (!map || !map.isStyleLoaded()) return;

    const setVis = (layerId: string, visible: boolean) => {
      if (map.getLayer(layerId)) {
        map.setLayoutProperty(layerId, 'visibility', visible ? 'visible' : 'none');
      }
    };

    setVis('buildings-3d', showBuildings && is3DEnabled);
    setVis('places-labels', showPlaces);
  }, [showBuildings, showPlaces, is3DEnabled]);

  return (
    <div className="absolute inset-0 w-full h-full overflow-hidden">
      <div ref={mapContainer} className="absolute inset-0 w-full h-full" />
    </div>
  );
};
