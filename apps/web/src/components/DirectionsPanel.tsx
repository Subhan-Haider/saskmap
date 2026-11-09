import React, { useEffect, useState } from 'react';
import {
  X,
  Car,
  Footprints,
  Bike,
  ArrowRight,
  ArrowUpDown,
  Locate,
  Loader2,
  Navigation,
} from 'lucide-react';
import { useMapStore } from '../store/useMapStore';
import { fetchDirections } from '../api/client';

export const DirectionsPanel: React.FC = () => {
  const {
    isDirectionsOpen,
    userLocation,
    originCoords,
    originLabel,
    destCoords,
    destLabel,
    travelMode,
    activeRoute,
    isRouting,
    setUserLocation,
    setTravelMode,
    setActiveRoute,
    setIsRouting,
    clearDirections,
    setOrigin,
    setDestination,
  } = useMapStore();

  const [isLocating, setIsLocating] = useState(false);

  // Auto-set origin to user location and auto-calculate route when destinations are set
  useEffect(() => {
    if (!isDirectionsOpen) return;

    if (!originCoords) {
      if (userLocation) {
        setOrigin(userLocation, 'Your Location');
      } else if (navigator.geolocation) {
        setIsLocating(true);
        navigator.geolocation.getCurrentPosition(
          (pos) => {
            const loc = { lat: pos.coords.latitude, lon: pos.coords.longitude };
            setUserLocation(loc);
            setOrigin(loc, 'Your Location');
            setIsLocating(false);
          },
          () => {
            // Fallback to Saskatoon Core if GPS unavailable
            const fallback = { lat: 52.1332, lon: -106.6700 };
            setOrigin(fallback, 'Downtown Saskatoon');
            setIsLocating(false);
          },
          { enableHighAccuracy: true, timeout: 6000 }
        );
      }
    }
  }, [isDirectionsOpen]);

  // Auto-calculate route whenever coordinates change
  useEffect(() => {
    if (isDirectionsOpen && originCoords && destCoords) {
      handleCalculateRoute();
    }
  }, [originCoords, destCoords, travelMode]);

  const handleUseCurrentLocation = () => {
    if (userLocation) {
      setOrigin(userLocation, 'Your Location');
      return;
    }

    if (navigator.geolocation) {
      setIsLocating(true);
      navigator.geolocation.getCurrentPosition(
        (pos) => {
          const loc = { lat: pos.coords.latitude, lon: pos.coords.longitude };
          setUserLocation(loc);
          setOrigin(loc, 'Your Location');
          setIsLocating(false);
        },
        () => {
          const fallback = { lat: 52.1332, lon: -106.6700 };
          setOrigin(fallback, 'Downtown Saskatoon');
          setIsLocating(false);
        },
        { enableHighAccuracy: true, timeout: 5000 }
      );
    }
  };

  const handleSwap = () => {
    if (!originCoords && !destCoords) return;
    const tempCoords = originCoords;
    const tempLabel = originLabel;
    setOrigin(destCoords, destLabel || 'Destination');
    setDestination(tempCoords, tempLabel || 'Starting Point');
  };

  const handleCalculateRoute = async (modeOverride?: 'driving' | 'walking' | 'cycling') => {
    const mode = modeOverride || travelMode;
    const start = originCoords || userLocation || { lat: 52.1332, lon: -106.6700 };
    const end = destCoords || { lat: 52.1290, lon: -106.6660 };

    setIsRouting(true);
    try {
      const route = await fetchDirections(start.lat, start.lon, end.lat, end.lon, mode);
      setActiveRoute(route);
    } catch (err: any) {
      console.warn('Routing notice:', err.message);
    } finally {
      setIsRouting(false);
    }
  };

  if (!isDirectionsOpen) return null;

  const formatDistance = (meters: number) => {
    if (meters < 1000) return `${Math.round(meters)} m`;
    return `${(meters / 1000).toFixed(1)} km`;
  };

  const formatDuration = (seconds: number) => {
    const mins = Math.round(seconds / 60);
    if (mins < 60) return `${mins} min`;
    const hours = Math.floor(mins / 60);
    const rem = mins % 60;
    return `${hours} hr ${rem} min`;
  };

  const isOriginCurrentLocation = originLabel === 'Your Location';

  return (
    <div className="w-full md:w-96 bg-white/95 dark:bg-slate-900/95 backdrop-blur-md md:rounded-3xl shadow-2xl border border-slate-200/80 dark:border-slate-800 p-5 flex flex-col gap-4 animate-in fade-in slide-in-from-left duration-200 max-h-[85vh] overflow-y-auto">
      {/* Header */}
      <div className="flex items-center justify-between border-b border-slate-100 dark:border-slate-800 pb-3">
        <div className="flex items-center gap-2">
          <div className="p-2 rounded-xl bg-emerald-100 dark:bg-emerald-950/60 text-emerald-600 dark:text-emerald-400">
            <Navigation className="w-5 h-5" />
          </div>
          <h3 className="font-bold text-slate-800 dark:text-slate-100 text-base">
            Saskatoon Directions
          </h3>
        </div>
        <button
          onClick={clearDirections}
          className="p-1.5 text-slate-400 hover:text-slate-600 dark:hover:text-slate-200 rounded-full hover:bg-slate-100 dark:hover:bg-slate-800"
        >
          <X className="w-4 h-4" />
        </button>
      </div>

      {/* Travel Mode Switcher */}
      <div className="grid grid-cols-3 gap-2">
        {[
          { id: 'driving', label: 'Drive', icon: Car },
          { id: 'walking', label: 'Walk', icon: Footprints },
          { id: 'cycling', label: 'Bike', icon: Bike },
        ].map((m) => {
          const Icon = m.icon;
          const isActive = travelMode === m.id;
          return (
            <button
              key={m.id}
              onClick={() => {
                setTravelMode(m.id as any);
                handleCalculateRoute(m.id as any);
              }}
              className={`flex items-center justify-center gap-1.5 py-2 px-3 rounded-2xl text-xs font-semibold transition-all ${
                isActive
                  ? 'bg-emerald-600 text-white shadow-md shadow-emerald-600/30'
                  : 'bg-slate-100 dark:bg-slate-800 text-slate-600 dark:text-slate-400 hover:bg-slate-200 dark:hover:bg-slate-700'
              }`}
            >
              <Icon className="w-4 h-4" />
              <span>{m.label}</span>
            </button>
          );
        })}
      </div>

      {/* Origin & Destination Inputs with Live Location and Swap */}
      <div className="relative space-y-2 text-xs">
        {/* Origin Row */}
        <div className="flex items-center justify-between gap-2 px-3 py-2.5 rounded-2xl bg-slate-100 dark:bg-slate-800 border border-transparent focus-within:border-emerald-500">
          <div className="flex items-center gap-2 min-w-0 flex-1">
            <div className={`w-2.5 h-2.5 rounded-full shrink-0 ${isOriginCurrentLocation ? 'bg-blue-600 animate-pulse' : 'bg-emerald-500'}`} />
            <input
              type="text"
              value={originLabel || 'Choose starting point...'}
              readOnly
              className="w-full bg-transparent text-slate-800 dark:text-slate-200 focus:outline-none truncate font-semibold"
            />
          </div>
          {/* Use Current Location Quick Action */}
          <button
            title="Use My Live Location"
            onClick={handleUseCurrentLocation}
            disabled={isLocating}
            className={`flex items-center gap-1 px-2.5 py-1 rounded-xl text-[11px] font-semibold shrink-0 transition-colors ${
              isOriginCurrentLocation
                ? 'bg-blue-100 dark:bg-blue-950/60 text-blue-600 dark:text-blue-400'
                : 'bg-white dark:bg-slate-700 text-slate-600 dark:text-slate-300 hover:text-emerald-500 shadow-sm'
            }`}
          >
            {isLocating ? (
              <Loader2 className="w-3 h-3 animate-spin text-emerald-500" />
            ) : (
              <Locate className="w-3 h-3 text-blue-600 dark:text-blue-400" />
            )}
            <span>Live GPS</span>
          </button>
        </div>

        {/* Swap Origin / Destination Button */}
        <div className="absolute right-8 top-[38px] z-10">
          <button
            title="Reverse Route"
            onClick={handleSwap}
            className="p-1.5 rounded-full bg-white dark:bg-slate-700 shadow-md border border-slate-200 dark:border-slate-600 text-slate-500 hover:text-emerald-500 transition-colors"
          >
            <ArrowUpDown className="w-3.5 h-3.5" />
          </button>
        </div>

        {/* Destination Row */}
        <div className="flex items-center gap-2 px-3 py-2.5 rounded-2xl bg-slate-100 dark:bg-slate-800">
          <div className="w-2.5 h-2.5 rounded-full bg-red-500 shrink-0" />
          <input
            type="text"
            value={destLabel || 'Select destination on map...'}
            readOnly
            className="w-full bg-transparent text-slate-800 dark:text-slate-200 focus:outline-none truncate font-semibold"
          />
        </div>
      </div>

      {/* Find / Recalculate Route Button */}
      <button
        onClick={() => handleCalculateRoute()}
        disabled={isRouting}
        className="w-full flex items-center justify-center gap-2 py-3 rounded-2xl bg-emerald-600 hover:bg-emerald-500 disabled:opacity-50 text-white font-medium text-xs shadow-lg shadow-emerald-600/20 transition-colors"
      >
        {isRouting ? (
          <>
            <Loader2 className="w-4 h-4 animate-spin" />
            <span>Calculating Best Route...</span>
          </>
        ) : (
          <>
            <Navigation className="w-4 h-4" />
            <span>Find Best Route</span>
          </>
        )}
      </button>

      {/* Route Summary & Turn-by-Turn Steps */}
      {activeRoute && (
        <div className="space-y-3 pt-3 border-t border-slate-100 dark:border-slate-800 text-xs">
          <div className="flex items-center justify-between p-3 rounded-2xl bg-emerald-50 dark:bg-emerald-950/40 border border-emerald-200/50 dark:border-emerald-800/40">
            <div>
              <div className="text-base font-bold text-emerald-800 dark:text-emerald-300">
                {formatDuration(activeRoute.duration_seconds)}
              </div>
              <div className="text-[11px] text-emerald-600 dark:text-emerald-400 font-medium">
                Distance: {formatDistance(activeRoute.distance_meters)}
              </div>
            </div>
            <div className="text-right text-[11px] text-slate-400">
              Via Saskatoon Road Network
            </div>
          </div>

          {/* Turn-by-turn instruction list */}
          <div className="space-y-1.5 max-h-60 overflow-y-auto pr-1">
            <div className="font-semibold text-slate-400 text-[11px] uppercase tracking-wider mb-1">
              Turn-by-Turn Navigation ({activeRoute.steps.length} Steps)
            </div>
            {activeRoute.steps.map((step, idx) => (
              <div
                key={idx}
                className="flex items-start gap-2.5 p-2 rounded-xl hover:bg-slate-50 dark:hover:bg-slate-800/50 transition-colors"
              >
                <div className="mt-0.5 p-1 rounded-lg bg-slate-100 dark:bg-slate-800 text-slate-500 shrink-0">
                  <ArrowRight className="w-3.5 h-3.5" />
                </div>
                <div className="flex-1 min-w-0">
                  <p className="font-medium text-slate-800 dark:text-slate-200 text-xs leading-snug">
                    {step.instruction}
                  </p>
                  <p className="text-[11px] text-slate-400 mt-0.5">
                    {formatDistance(step.distance_meters)} ({formatDuration(step.duration_seconds)})
                  </p>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};
