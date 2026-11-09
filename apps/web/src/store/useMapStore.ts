import { create } from 'zustand';
import { Coordinates, MapStyle, Place, RouteResult, SearchHit } from '../types';

interface MapState {
  currentStyle: MapStyle;
  is3DEnabled: boolean;
  pitch: number;
  bearing: number;
  selectedPlace: Place | null;
  selectedBuilding: any | null;
  searchQuery: string;
  searchResults: SearchHit[];
  isSearching: boolean;
  selectedCategory: string | null;
  
  // Layers visibility
  showBuildings: boolean;
  showParks: boolean;
  showRoads: boolean;
  showPlaces: boolean;
  showTransit: boolean;
  showLabels: boolean;

  // Live Location Tracking
  userLocation: Coordinates | null;
  isTrackingLocation: boolean;
  setUserLocation: (coords: Coordinates | null) => void;
  setIsTrackingLocation: (tracking: boolean) => void;

  // Directions
  isDirectionsOpen: boolean;
  originCoords: Coordinates | null;
  originLabel: string;
  destCoords: Coordinates | null;
  destLabel: string;
  travelMode: 'driving' | 'walking' | 'cycling';
  activeRoute: RouteResult | null;
  isRouting: boolean;

  // Actions
  setStyle: (style: MapStyle) => void;
  toggle3D: () => void;
  setPitch: (pitch: number) => void;
  setBearing: (bearing: number) => void;
  setSelectedPlace: (place: Place | null) => void;
  setSelectedBuilding: (bldg: any | null) => void;
  setSearchQuery: (q: string) => void;
  setSearchResults: (results: SearchHit[]) => void;
  setIsSearching: (isSearching: boolean) => void;
  setSelectedCategory: (cat: string | null) => void;
  
  toggleLayer: (layer: 'buildings' | 'parks' | 'roads' | 'places' | 'transit' | 'labels') => void;

  setDirectionsOpen: (open: boolean) => void;
  setOrigin: (coords: Coordinates | null, label?: string) => void;
  setDestination: (coords: Coordinates | null, label?: string) => void;
  setTravelMode: (mode: 'driving' | 'walking' | 'cycling') => void;
  setActiveRoute: (route: RouteResult | null) => void;
  setIsRouting: (isRouting: boolean) => void;
  clearDirections: () => void;
}

export const useMapStore = create<MapState>((set) => ({
  currentStyle: 'light',
  is3DEnabled: true,
  pitch: 45,
  bearing: -17,
  selectedPlace: null,
  selectedBuilding: null,
  searchQuery: '',
  searchResults: [],
  isSearching: false,
  selectedCategory: null,

  showBuildings: true,
  showParks: true,
  showRoads: true,
  showPlaces: true,
  showTransit: true,
  showLabels: true,

  userLocation: null,
  isTrackingLocation: false,
  setUserLocation: (userLocation) => set({ userLocation }),
  setIsTrackingLocation: (isTrackingLocation) => set({ isTrackingLocation }),

  isDirectionsOpen: false,
  originCoords: null,
  originLabel: '',
  destCoords: null,
  destLabel: '',
  travelMode: 'driving',
  activeRoute: null,
  isRouting: false,

  setStyle: (currentStyle) => set({ currentStyle }),
  toggle3D: () =>
    set((state) => ({
      is3DEnabled: !state.is3DEnabled,
      pitch: state.is3DEnabled ? 0 : 50,
    })),
  setPitch: (pitch) => set({ pitch }),
  setBearing: (bearing) => set({ bearing }),
  setSelectedPlace: (selectedPlace) => set({ selectedPlace, selectedBuilding: null }),
  setSelectedBuilding: (selectedBuilding) => set({ selectedBuilding, selectedPlace: null }),
  setSearchQuery: (searchQuery) => set({ searchQuery }),
  setSearchResults: (searchResults) => set({ searchResults }),
  setIsSearching: (isSearching) => set({ isSearching }),
  setSelectedCategory: (selectedCategory) => set({ selectedCategory }),

  toggleLayer: (layer) =>
    set((state) => {
      switch (layer) {
        case 'buildings': return { showBuildings: !state.showBuildings };
        case 'parks': return { showParks: !state.showParks };
        case 'roads': return { showRoads: !state.showRoads };
        case 'places': return { showPlaces: !state.showPlaces };
        case 'transit': return { showTransit: !state.showTransit };
        case 'labels': return { showLabels: !state.showLabels };
      }
    }),

  setDirectionsOpen: (isDirectionsOpen) => set({ isDirectionsOpen }),
  setOrigin: (originCoords, label = 'Custom Location') => set({ originCoords, originLabel: label }),
  setDestination: (destCoords, label = 'Custom Location') => set({ destCoords, destLabel: label }),
  setTravelMode: (travelMode) => set({ travelMode }),
  setActiveRoute: (activeRoute) => set({ activeRoute }),
  setIsRouting: (isRouting) => set({ isRouting }),
  clearDirections: () => set({
    isDirectionsOpen: false,
    originCoords: null,
    originLabel: '',
    destCoords: null,
    destLabel: '',
    activeRoute: null,
  }),
}));

