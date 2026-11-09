import React, { useState } from 'react';
import {
  X,
  Navigation,
  Copy,
  Check,
  Share2,
  ExternalLink,
  Clock,
  Phone,
  Globe,
  MapPin,
  Building2,
  Info,
} from 'lucide-react';
import { useMapStore } from '../store/useMapStore';

export const PlaceDetailPanel: React.FC = () => {
  const {
    selectedPlace,
    selectedBuilding,
    setSelectedPlace,
    setSelectedBuilding,
    setDirectionsOpen,
    setDestination,
  } = useMapStore();

  const [copied, setCopied] = useState(false);
  const [shared, setShared] = useState(false);

  if (!selectedPlace && !selectedBuilding) return null;

  const handleCopy = (text: string) => {
    navigator.clipboard.writeText(text);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const handleShare = () => {
    navigator.clipboard.writeText(window.location.href);
    setShared(true);
    setTimeout(() => setShared(false), 2000);
  };

  if (selectedBuilding) {
    return (
      <div className="w-full md:w-96 bg-white/95 dark:bg-slate-900/95 backdrop-blur-md md:rounded-3xl shadow-2xl border border-slate-200/80 dark:border-slate-800 p-5 flex flex-col gap-4 animate-in fade-in slide-in-from-left duration-200">
        <div className="flex items-start justify-between">
          <div className="flex items-center gap-2">
            <div className="p-2.5 rounded-2xl bg-indigo-50 dark:bg-indigo-950/50 text-indigo-600 dark:text-indigo-400">
              <Building2 className="w-5 h-5" />
            </div>
            <div>
              <h3 className="font-bold text-slate-800 dark:text-slate-100 text-base">
                {selectedBuilding.name || 'Building'}
              </h3>
              <p className="text-xs text-slate-500 capitalize">
                {selectedBuilding.building_type || 'Commercial / Residential'}
              </p>
            </div>
          </div>
          <button
            onClick={() => setSelectedBuilding(null)}
            className="p-1.5 text-slate-400 hover:text-slate-600 dark:hover:text-slate-200 rounded-full hover:bg-slate-100 dark:hover:bg-slate-800"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="space-y-2 text-xs text-slate-600 dark:text-slate-300">
          <div className="flex justify-between py-1 border-b border-slate-100 dark:border-slate-800">
            <span className="text-slate-400">Estimated Height:</span>
            <span className="font-medium">{selectedBuilding.height ? `${selectedBuilding.height}m` : '8m (fallback)'}</span>
          </div>
          <div className="flex justify-between py-1 border-b border-slate-100 dark:border-slate-800">
            <span className="text-slate-400">Levels / Floors:</span>
            <span className="font-medium">{selectedBuilding.levels || '1-2'}</span>
          </div>
          {selectedBuilding.address && (
            <div className="flex justify-between py-1 border-b border-slate-100 dark:border-slate-800">
              <span className="text-slate-400">Address:</span>
              <span className="font-medium">{selectedBuilding.address}</span>
            </div>
          )}
        </div>

        <div className="text-[11px] text-slate-400 flex items-center gap-1">
          <Info className="w-3.5 h-3.5" />
          <span>Source: OpenStreetMap Contributors</span>
        </div>
      </div>
    );
  }

  const p = selectedPlace!;
  const coordStr = `${p.coordinates.lat.toFixed(5)}, ${p.coordinates.lon.toFixed(5)}`;

  return (
    <div className="w-full md:w-96 bg-white/95 dark:bg-slate-900/95 backdrop-blur-md md:rounded-3xl shadow-2xl border border-slate-200/80 dark:border-slate-800 p-5 flex flex-col gap-4 animate-in fade-in slide-in-from-left duration-200">
      {/* Header */}
      <div className="flex items-start justify-between">
        <div className="flex-1 pr-2">
          <span className="inline-block px-2.5 py-0.5 rounded-full text-xs font-semibold bg-emerald-100 dark:bg-emerald-950/60 text-emerald-700 dark:text-emerald-400 uppercase tracking-wide mb-1">
            {p.subcategory || p.category}
          </span>
          <h2 className="text-lg font-bold text-slate-900 dark:text-slate-100 leading-tight">
            {p.name}
          </h2>
          {p.address && (
            <p className="text-xs text-slate-500 dark:text-slate-400 mt-1 flex items-center gap-1">
              <MapPin className="w-3.5 h-3.5 text-slate-400 shrink-0" />
              <span>{p.address}</span>
            </p>
          )}
        </div>
        <button
          onClick={() => setSelectedPlace(null)}
          className="p-1.5 text-slate-400 hover:text-slate-600 dark:hover:text-slate-200 rounded-full hover:bg-slate-100 dark:hover:bg-slate-800"
        >
          <X className="w-4 h-4" />
        </button>
      </div>

      {/* Action Buttons */}
      <div className="grid grid-cols-2 gap-2">
        <button
          onClick={() => {
            const state = useMapStore.getState();
            if (state.userLocation) {
              state.setOrigin(state.userLocation, 'Your Location');
            } else if (navigator.geolocation) {
              navigator.geolocation.getCurrentPosition(
                (pos) => {
                  const loc = { lat: pos.coords.latitude, lon: pos.coords.longitude };
                  state.setUserLocation(loc);
                  state.setOrigin(loc, 'Your Location');
                },
                () => {
                  state.setOrigin({ lat: 52.1332, lon: -106.6700 }, 'Downtown Saskatoon');
                }
              );
            }
            setDestination(p.coordinates, p.name);
            setDirectionsOpen(true);
          }}
          className="flex items-center justify-center gap-2 py-2.5 px-4 rounded-2xl bg-emerald-600 hover:bg-emerald-500 text-white font-medium text-xs shadow-lg shadow-emerald-600/20 transition-colors"
        >
          <Navigation className="w-4 h-4" />
          <span>Directions</span>
        </button>

        <button
          onClick={() => handleCopy(p.address || coordStr)}
          className="flex items-center justify-center gap-2 py-2.5 px-4 rounded-2xl bg-slate-100 dark:bg-slate-800 hover:bg-slate-200 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-300 font-medium text-xs transition-colors"
        >
          {copied ? <Check className="w-4 h-4 text-emerald-500" /> : <Copy className="w-4 h-4" />}
          <span>{copied ? 'Copied!' : 'Copy Info'}</span>
        </button>
      </div>

      {/* Details List */}
      <div className="space-y-2.5 pt-2 border-t border-slate-100 dark:border-slate-800 text-xs">
        <div className="flex items-center justify-between text-slate-600 dark:text-slate-300">
          <span className="text-slate-400 flex items-center gap-1.5">
            <MapPin className="w-3.5 h-3.5" /> Coordinates
          </span>
          <span className="font-mono text-[11px]">{coordStr}</span>
        </div>

        {p.phone && (
          <div className="flex items-center justify-between text-slate-600 dark:text-slate-300">
            <span className="text-slate-400 flex items-center gap-1.5">
              <Phone className="w-3.5 h-3.5" /> Phone
            </span>
            <a href={`tel:${p.phone}`} className="text-emerald-600 hover:underline">
              {p.phone}
            </a>
          </div>
        )}

        {p.website && (
          <div className="flex items-center justify-between text-slate-600 dark:text-slate-300">
            <span className="text-slate-400 flex items-center gap-1.5">
              <Globe className="w-3.5 h-3.5" /> Website
            </span>
            <a
              href={p.website.startsWith('http') ? p.website : `https://${p.website}`}
              target="_blank"
              rel="noopener noreferrer"
              className="text-emerald-600 hover:underline flex items-center gap-1 truncate max-w-[180px]"
            >
              <span className="truncate">{p.website}</span>
              <ExternalLink className="w-3 h-3 shrink-0" />
            </a>
          </div>
        )}

        {p.opening_hours && (
          <div className="flex items-start justify-between text-slate-600 dark:text-slate-300">
            <span className="text-slate-400 flex items-center gap-1.5">
              <Clock className="w-3.5 h-3.5" /> Hours
            </span>
            <span className="text-right max-w-[200px]">{p.opening_hours}</span>
          </div>
        )}
      </div>

      {/* Footer Info */}
      <div className="flex items-center justify-between pt-2 border-t border-slate-100 dark:border-slate-800 text-[11px] text-slate-400">
        <span>Source: OpenStreetMap</span>
        <button
          onClick={handleShare}
          className="flex items-center gap-1 hover:text-emerald-500 transition-colors"
        >
          <Share2 className="w-3 h-3" />
          <span>Share</span>
        </button>
      </div>
    </div>
  );
};

