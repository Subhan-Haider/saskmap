import React, { useState, useEffect, useRef } from 'react';
import { Search, X, MapPin, Navigation, Loader2 } from 'lucide-react';
import { useMapStore } from '../store/useMapStore';
import { fetchSearch } from '../api/client';

export const SearchBar: React.FC = () => {
  const {
    searchQuery,
    searchResults,
    isSearching,
    selectedCategory,
    setSearchQuery,
    setSearchResults,
    setIsSearching,
    setSelectedPlace,
    setDirectionsOpen,
    setDestination,
  } = useMapStore();

  const [isOpen, setIsOpen] = useState(false);
  const dropdownRef = useRef<HTMLDivElement>(null);

  // Debounced search
  useEffect(() => {
    if (!searchQuery.trim() && !selectedCategory) {
      setSearchResults([]);
      setIsOpen(false);
      return;
    }

    const timer = setTimeout(async () => {
      setIsSearching(true);
      try {
        const hits = await fetchSearch(searchQuery, selectedCategory);
        setSearchResults(hits);
        setIsOpen(true);
      } catch (err) {
        console.error('Search error:', err);
      } finally {
        setIsSearching(false);
      }
    }, 250);

    return () => clearTimeout(timer);
  }, [searchQuery, selectedCategory]);

  // Click outside to close
  useEffect(() => {
    const handleClickOutside = (e: MouseEvent) => {
      if (dropdownRef.current && !dropdownRef.current.contains(e.target as Node)) {
        setIsOpen(false);
      }
    };
    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, []);

  return (
    <div ref={dropdownRef} className="relative w-full max-w-md">
      <div className="relative flex items-center bg-white/95 dark:bg-slate-900/95 backdrop-blur-md rounded-2xl shadow-xl border border-slate-200/80 dark:border-slate-800 transition-all duration-200 focus-within:ring-2 focus-within:ring-emerald-500/50">
        <div className="pl-4 text-slate-400">
          {isSearching ? (
            <Loader2 className="w-5 h-5 animate-spin text-emerald-500" />
          ) : (
            <Search className="w-5 h-5" />
          )}
        </div>
        <input
          type="text"
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          onFocus={() => {
            if (searchResults.length > 0) setIsOpen(true);
          }}
          placeholder="Search places, streets, addresses in Saskatoon..."
          className="w-full py-3.5 pl-3 pr-10 bg-transparent text-slate-800 dark:text-slate-100 placeholder-slate-400 dark:placeholder-slate-500 text-sm focus:outline-none"
        />
        {searchQuery && (
          <button
            onClick={() => {
              setSearchQuery('');
              setSearchResults([]);
              setIsOpen(false);
            }}
            className="p-1 mr-2 text-slate-400 hover:text-slate-600 dark:hover:text-slate-200 rounded-full"
          >
            <X className="w-4 h-4" />
          </button>
        )}
      </div>

      {/* Results Dropdown */}
      {isOpen && searchResults.length > 0 && (
        <div className="absolute left-0 right-0 top-full mt-2 max-h-96 overflow-y-auto bg-white/95 dark:bg-slate-900/95 backdrop-blur-md rounded-2xl shadow-2xl border border-slate-200/80 dark:border-slate-800 py-2 z-50">
          <div className="px-3 py-1.5 text-xs font-semibold text-slate-400 dark:text-slate-500 uppercase tracking-wider">
            Saskatoon Results ({searchResults.length})
          </div>
          {searchResults.map((hit) => {
            const p = hit.place;
            return (
              <div
                key={p.id}
                onClick={() => {
                  setSelectedPlace(p);
                  setIsOpen(false);
                }}
                className="group flex items-start gap-3 px-4 py-2.5 hover:bg-emerald-50/70 dark:hover:bg-slate-800/70 cursor-pointer transition-colors"
              >
                <div className="mt-0.5 p-2 rounded-xl bg-slate-100 dark:bg-slate-800 group-hover:bg-emerald-100 dark:group-hover:bg-emerald-950/60 text-emerald-600 dark:text-emerald-400">
                  <MapPin className="w-4 h-4" />
                </div>
                <div className="flex-1 min-w-0">
                  <div className="flex items-center justify-between">
                    <h4 className="text-sm font-medium text-slate-800 dark:text-slate-200 truncate group-hover:text-emerald-600 dark:group-hover:text-emerald-400">
                      {p.name}
                    </h4>
                    <span className="text-xs px-2 py-0.5 rounded-full bg-slate-100 dark:bg-slate-800 text-slate-500 dark:text-slate-400 capitalize">
                      {p.subcategory || p.category}
                    </span>
                  </div>
                  <p className="text-xs text-slate-500 dark:text-slate-400 truncate mt-0.5">
                    {p.address || 'Saskatoon, Saskatchewan'}
                  </p>
                </div>
                <button
                  title="Directions"
                  onClick={(e) => {
                    e.stopPropagation();
                    setDestination(p.coordinates, p.name);
                    setDirectionsOpen(true);
                    setIsOpen(false);
                  }}
                  className="p-1.5 text-slate-400 hover:text-emerald-600 dark:hover:text-emerald-400 hover:bg-slate-200 dark:hover:bg-slate-700 rounded-lg transition-colors"
                >
                  <Navigation className="w-4 h-4" />
                </button>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};

