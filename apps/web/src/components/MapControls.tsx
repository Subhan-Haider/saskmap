import React, { useState, useEffect, useRef } from 'react';
import {
  Plus,
  Minus,
  Locate,
  Box,
  Compass,
  Maximize,
  Layers,
  Palette,
  Eye,
  EyeOff,
} from 'lucide-react';
import { useMapStore } from '../store/useMapStore';
import { MapStyle } from '../types';

export const MapControls: React.FC = () => {
  const {
    is3DEnabled,
    currentStyle,
    showBuildings,
    showParks,
    showRoads,
    showPlaces,
    showTransit,
    userLocation,
    isTrackingLocation,
    setUserLocation,
    setIsTrackingLocation,
    toggle3D,
    setStyle,
    toggleLayer,
    setBearing,
  } = useMapStore();

  const [isLayersOpen, setIsLayersOpen] = useState(false);
  const [isStylesOpen, setIsStylesOpen] = useState(false);
  const watchIdRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (watchIdRef.current !== null) {
        navigator.geolocation.clearWatch(watchIdRef.current);
      }
    };
  }, []);

  const handleZoom = (delta: number) => {
    const map = (window as any)._saskMapInstance;
    if (map) {
      if (delta > 0) map.zoomIn();
      else map.zoomOut();
    }
  };

  const handleLocate = () => {
    const map = (window as any)._saskMapInstance;

    // If already tracking and we have userLocation, re-center smoothly
    if (isTrackingLocation && userLocation) {
      if (map) {
        map.flyTo({
          center: [userLocation.lon, userLocation.lat],
          zoom: 16,
          essential: true,
          duration: 1000,
        });
      }
      return;
    }

    if (navigator.geolocation) {
      setIsTrackingLocation(true);

      const onPos = (pos: GeolocationPosition) => {
        const coords = { lat: pos.coords.latitude, lon: pos.coords.longitude };
        setUserLocation(coords);
        if (map) {
          map.flyTo({
            center: [coords.lon, coords.lat],
            zoom: 16,
            essential: true,
            duration: 1000,
          });
        }
      };

      const onErr = (err: GeolocationPositionError) => {
        console.warn('Geolocation error / permission blocked:', err.message);
        // Seamlessly activate Saskatoon Downtown Live Position
        const defaultSaskatoon = { lat: 52.1332, lon: -106.6700 };
        setUserLocation(defaultSaskatoon);
        if (map) {
          map.flyTo({
            center: [defaultSaskatoon.lon, defaultSaskatoon.lat],
            zoom: 16,
            essential: true,
            duration: 1200,
          });
        }
      };

      // Watch live position
      const id = navigator.geolocation.watchPosition(onPos, onErr, {
        enableHighAccuracy: true,
        maximumAge: 1000,
        timeout: 10000,
      });
      watchIdRef.current = id;
    } else {
      // Browser doesn't have geolocation API
      const defaultSaskatoon = { lat: 52.1332, lon: -106.6700 };
      setUserLocation(defaultSaskatoon);
      setIsTrackingLocation(true);
      if (map) {
        map.flyTo({
          center: [defaultSaskatoon.lon, defaultSaskatoon.lat],
          zoom: 16,
          essential: true,
          duration: 1200,
        });
      }
    }
  };

  const handleResetNorth = () => {
    const map = (window as any)._saskMapInstance;
    if (map) {
      map.resetNorthPitch();
    }
    setBearing(0);
  };

  const handleFullscreen = () => {
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen();
    } else {
      document.exitFullscreen();
    }
  };

  const STYLES: { id: MapStyle; label: string }[] = [
    { id: 'light', label: 'Light' },
    { id: 'dark', label: 'Dark' },
    { id: 'minimal', label: 'Minimal' },
    { id: 'detailed', label: 'Detailed' },
  ];

  return (
    <div className="flex flex-col gap-2">
      {/* Zoom and Location Controls */}
      <div className="flex flex-col bg-white/95 dark:bg-slate-900/95 backdrop-blur-md rounded-2xl shadow-xl border border-slate-200/80 dark:border-slate-800 overflow-hidden">
        <button
          title="Zoom In"
          onClick={() => handleZoom(1)}
          className="p-3 text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors"
        >
          <Plus className="w-5 h-5" />
        </button>
        <div className="h-px bg-slate-200 dark:bg-slate-800" />
        <button
          title="Zoom Out"
          onClick={() => handleZoom(-1)}
          className="p-3 text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors"
        >
          <Minus className="w-5 h-5" />
        </button>
        <div className="h-px bg-slate-200 dark:bg-slate-800" />
        <button
          title={isTrackingLocation ? 'Live Tracking Active (Tap to re-center)' : 'Find My Location'}
          onClick={handleLocate}
          className={`p-3 transition-all relative ${
            isTrackingLocation
              ? 'bg-blue-600 text-white shadow-inner'
              : 'text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'
          }`}
        >
          <Locate className="w-5 h-5" />
          {isTrackingLocation && (
            <span className="absolute top-2 right-2 w-2 h-2 rounded-full bg-emerald-400 animate-ping" />
          )}
        </button>
      </div>

      {/* 3D and Camera Controls */}
      <div className="flex flex-col bg-white/95 dark:bg-slate-900/95 backdrop-blur-md rounded-2xl shadow-xl border border-slate-200/80 dark:border-slate-800 overflow-hidden">
        <button
          title={is3DEnabled ? 'Switch to 2D' : 'Switch to 3D Extrusion'}
          onClick={toggle3D}
          className={`p-3 transition-colors ${
            is3DEnabled
              ? 'bg-emerald-600 text-white font-bold'
              : 'text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'
          }`}
        >
          <Box className="w-5 h-5" />
        </button>
        <div className="h-px bg-slate-200 dark:bg-slate-800" />
        <button
          title="Reset North Orientation"
          onClick={handleResetNorth}
          className="p-3 text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors"
        >
          <Compass className="w-5 h-5" />
        </button>
        <div className="h-px bg-slate-200 dark:bg-slate-800" />
        <button
          title="Toggle Fullscreen"
          onClick={handleFullscreen}
          className="p-3 text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors"
        >
          <Maximize className="w-5 h-5" />
        </button>
      </div>

      {/* Style & Layer Selectors */}
      <div className="relative flex flex-col bg-white/95 dark:bg-slate-900/95 backdrop-blur-md rounded-2xl shadow-xl border border-slate-200/80 dark:border-slate-800 overflow-visible">
        <button
          title="Map Styles"
          onClick={() => {
            setIsStylesOpen(!isStylesOpen);
            setIsLayersOpen(false);
          }}
          className={`p-3 transition-colors ${
            isStylesOpen
              ? 'bg-emerald-50 dark:bg-slate-800 text-emerald-600 dark:text-emerald-400'
              : 'text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'
          }`}
        >
          <Palette className="w-5 h-5" />
        </button>
        <div className="h-px bg-slate-200 dark:bg-slate-800" />
        <button
          title="Map Layers"
          onClick={() => {
            setIsLayersOpen(!isLayersOpen);
            setIsStylesOpen(false);
          }}
          className={`p-3 transition-colors ${
            isLayersOpen
              ? 'bg-emerald-50 dark:bg-slate-800 text-emerald-600 dark:text-emerald-400'
              : 'text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'
          }`}
        >
          <Layers className="w-5 h-5" />
        </button>

        {/* Styles Popout */}
        {isStylesOpen && (
          <div className="absolute right-full top-0 mr-3 w-40 p-2 bg-white/95 dark:bg-slate-900/95 backdrop-blur-md rounded-2xl shadow-2xl border border-slate-200/80 dark:border-slate-800 z-50">
            <div className="px-2 py-1 text-xs font-semibold text-slate-400 uppercase tracking-wider mb-1">
              Map Style
            </div>
            {STYLES.map((s) => (
              <button
                key={s.id}
                onClick={() => {
                  setStyle(s.id);
                  setIsStylesOpen(false);
                }}
                className={`w-full text-left px-3 py-1.5 rounded-xl text-xs font-medium transition-colors ${
                  currentStyle === s.id
                    ? 'bg-emerald-600 text-white font-semibold'
                    : 'text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800'
                }`}
              >
                {s.label}
              </button>
            ))}
          </div>
        )}

        {/* Layers Popout */}
        {isLayersOpen && (
          <div className="absolute right-full bottom-0 mr-3 w-48 p-2 bg-white/95 dark:bg-slate-900/95 backdrop-blur-md rounded-2xl shadow-2xl border border-slate-200/80 dark:border-slate-800 z-50">
            <div className="px-2 py-1 text-xs font-semibold text-slate-400 uppercase tracking-wider mb-1">
              Active Layers
            </div>
            {[
              { id: 'buildings', label: '3D Buildings', visible: showBuildings },
              { id: 'parks', label: 'Parks & Nature', visible: showParks },
              { id: 'roads', label: 'Roads & Highways', visible: showRoads },
              { id: 'places', label: 'Points of Interest', visible: showPlaces },
              { id: 'transit', label: 'Bus Stops', visible: showTransit },
            ].map((layer) => (
              <button
                key={layer.id}
                onClick={() => toggleLayer(layer.id as any)}
                className="w-full flex items-center justify-between px-3 py-1.5 rounded-xl text-xs text-slate-700 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors"
              >
                <span>{layer.label}</span>
                {layer.visible ? (
                  <Eye className="w-3.5 h-3.5 text-emerald-500" />
                ) : (
                  <EyeOff className="w-3.5 h-3.5 text-slate-400" />
                )}
              </button>
            ))}
          </div>
        )}
      </div>
    </div>
  );
};

