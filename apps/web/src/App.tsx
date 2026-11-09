import React from 'react';
import { MapView } from './components/Map';
import { SearchBar } from './components/SearchBar';
import { CategoryBar } from './components/CategoryBar';
import { MapControls } from './components/MapControls';
import { PlaceDetailPanel } from './components/PlaceDetailPanel';
import { DirectionsPanel } from './components/DirectionsPanel';
import { MapPin, Navigation, ShieldCheck } from 'lucide-react';
import { useMapStore } from './store/useMapStore';

export const App: React.FC = () => {
  const { isDirectionsOpen, setDirectionsOpen } = useMapStore();

  return (
    <div className="relative w-screen h-screen overflow-hidden bg-slate-100 dark:bg-slate-950">
      {/* Interactive Map Canvas */}
      <MapView />

      {/* Top Floating Header & Search Bar */}
      <div className="absolute top-4 left-4 right-4 md:left-6 md:right-auto md:w-[500px] z-30 flex flex-col gap-2.5 pointer-events-none">
        <div className="flex items-center gap-2 pointer-events-auto overflow-x-auto no-scrollbar py-0.5">
          {/* Logo Badge */}
          <div className="flex items-center gap-2 px-3.5 py-2 rounded-2xl bg-white/95 dark:bg-slate-900/95 backdrop-blur-md shadow-xl border border-slate-200/80 dark:border-slate-800">
            <div className="w-6 h-6 rounded-xl bg-gradient-to-tr from-emerald-600 to-teal-400 flex items-center justify-center text-white shadow-sm">
              <MapPin className="w-3.5 h-3.5" />
            </div>
            <span className="font-extrabold text-sm tracking-tight text-slate-900 dark:text-slate-100">
              Sask<span className="text-emerald-500">Map</span>
            </span>
          </div>

          {/* Directions Button */}
          <button
            onClick={() => setDirectionsOpen(!isDirectionsOpen)}
            className="flex items-center gap-1.5 px-3 py-2 rounded-2xl bg-white/95 dark:bg-slate-900/95 backdrop-blur-md shadow-xl border border-slate-200/80 dark:border-slate-800 text-xs font-semibold text-slate-700 dark:text-slate-200 hover:text-emerald-500 transition-colors"
          >
            <Navigation className="w-3.5 h-3.5 text-emerald-500" />
            <span>Directions</span>
          </button>
        </div>

        {/* Search Bar */}
        <div className="pointer-events-auto w-full">
          <SearchBar />
        </div>

        {/* Category Pills */}
        <div className="pointer-events-auto w-full">
          <CategoryBar />
        </div>
      </div>

      {/* Left Sidebar / Bottom Sheet for Details & Directions */}
      <div className="absolute left-4 right-4 bottom-4 md:right-auto md:w-96 md:top-4 md:left-6 md:bottom-auto md:mt-40 z-30 pointer-events-auto">
        <PlaceDetailPanel />
        <DirectionsPanel />
      </div>

      {/* Right Map Controls */}
      <div className="absolute right-4 top-4 md:top-6 z-30 pointer-events-auto">
        <MapControls />
      </div>

      {/* Bottom Attribution & Privacy Banner */}
      <div className="absolute bottom-2 left-4 z-20 pointer-events-none flex items-center gap-3 text-[10px] text-slate-500/80 dark:text-slate-400/80 font-medium">
        <span>
          ©{' '}
          <a
            href="https://www.openstreetmap.org/copyright"
            target="_blank"
            rel="noreferrer"
            className="underline hover:text-emerald-500 pointer-events-auto"
          >
            OpenStreetMap contributors
          </a>
          , © Overture Maps, © City of Saskatoon
        </span>
        <span>•</span>
        <span className="flex items-center gap-1">
          <ShieldCheck className="w-3 h-3 text-emerald-500" />
          <span>Zero Tracking</span>
        </span>
      </div>
    </div>
  );
};
export default App;
