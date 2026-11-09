export interface Coordinates {
  lat: number;
  lon: number;
}

export interface Place {
  id: string;
  osm_id: number;
  name: string;
  category: string;
  subcategory?: string;
  coordinates: Coordinates;
  address?: string;
  phone?: string;
  website?: string;
  opening_hours?: string;
  description?: string;
  wheelchair?: string;
  source: string;
  provenance?: string[];
  last_updated: string;
  tags?: Record<string, string>;
}

export interface SearchHit {
  place: Place;
  score: number;
  distance_meters?: number;
}

export interface DirectionStep {
  instruction: string;
  distance_meters: number;
  duration_seconds: number;
  coordinates: Coordinates;
  maneuver: string;
}

export interface RouteResult {
  distance_meters: number;
  duration_seconds: number;
  mode: 'driving' | 'walking' | 'cycling';
  geometry: Coordinates[];
  steps: DirectionStep[];
  bbox: {
    min_lon: number;
    min_lat: number;
    max_lon: number;
    max_lat: number;
  };
}

export interface DataSource {
  source_id: string;
  dataset_name: string;
  publisher: string;
  source_url: string;
  license: string;
  commercial_reuse: boolean;
  redistribution: boolean;
  attribution: string;
  records_imported: number;
  last_sync: string;
}

export interface CoverageStats {
  total_places: number;
  total_buildings: number;
  total_roads: number;
  total_parks: number;
  total_transit_stops: number;
  duplicates_merged: number;
  pending_submissions: number;
  by_category: Record<string, number>;
  by_source: Record<string, number>;
  coverage_area: string;
  last_updated: string;
}

export interface UserSubmission {
  id: string;
  name: string;
  category: string;
  subcategory?: string;
  coordinates: Coordinates;
  address?: string;
  phone?: string;
  website?: string;
  description?: string;
  evidence?: string;
  status: 'pending' | 'approved' | 'rejected';
  submitted_at: string;
  reviewer_notes?: string;
}

export type MapStyle = 'light' | 'dark' | 'minimal' | 'detailed';
