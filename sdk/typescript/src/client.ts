import {
  ApiResponse,
  Category,
  CoverageStats,
  DataSource,
  DirectionsOptions,
  GeocodeResult,
  NearbyOptions,
  Place,
  RouteResult,
  SaskMapConfig,
  SearchHit,
  SearchOptions,
  UserSubmission,
} from './types';

export class SaskMapClient {
  private apiBaseUrl: string;
  private tileBaseUrl: string;

  constructor(config?: SaskMapConfig) {
    this.apiBaseUrl = config?.apiBaseUrl || 'http://localhost:8080/api/v1';
    this.tileBaseUrl = config?.tileBaseUrl || 'http://localhost:8080/tiles';
  }

  getApiBaseUrl(): string {
    return this.apiBaseUrl;
  }

  getTileBaseUrl(): string {
    return this.tileBaseUrl;
  }

  async getHealth(): Promise<{ status: string; city: string }> {
    const res = await fetch(`${this.apiBaseUrl}/health`);
    if (!res.ok) throw new Error(`Health check failed with HTTP ${res.status}`);
    return res.json();
  }

  async getCategories(): Promise<Category[]> {
    const res = await fetch(`${this.apiBaseUrl}/categories`);
    const json: ApiResponse<Category[]> = await res.json();
    if (!json.success || !json.data) {
      throw new Error(json.error?.message || 'Failed to fetch categories');
    }
    return json.data;
  }

  async searchPlaces(options: SearchOptions): Promise<{ hits: SearchHit[]; total: number }> {
    const params = new URLSearchParams();
    if (options.q) params.set('q', options.q);
    if (options.category) params.set('category', options.category);
    if (options.lat !== undefined) params.set('lat', options.lat.toString());
    if (options.lon !== undefined) params.set('lon', options.lon.toString());
    if (options.radius !== undefined) params.set('radius', options.radius.toString());
    if (options.page !== undefined) params.set('page', options.page.toString());
    if (options.limit !== undefined) params.set('limit', options.limit.toString());

    const res = await fetch(`${this.apiBaseUrl}/search?${params.toString()}`);
    const json: ApiResponse<SearchHit[]> = await res.json();
    if (!json.success || !json.data) {
      throw new Error(json.error?.message || 'Search failed');
    }
    return {
      hits: json.data,
      total: json.metadata.count || json.data.length,
    };
  }

  async getPlace(id: string): Promise<Place> {
    const res = await fetch(`${this.apiBaseUrl}/places/${encodeURIComponent(id)}`);
    const json: ApiResponse<Place> = await res.json();
    if (!json.success || !json.data) {
      throw new Error(json.error?.message || `Place ${id} not found`);
    }
    return json.data;
  }

  async getNearbyPlaces(options: NearbyOptions): Promise<{ hits: SearchHit[]; total: number }> {
    const params = new URLSearchParams();
    params.set('lat', options.lat.toString());
    params.set('lon', options.lon.toString());
    if (options.radius !== undefined) params.set('radius', options.radius.toString());
    if (options.category) params.set('category', options.category);
    if (options.page !== undefined) params.set('page', options.page.toString());
    if (options.limit !== undefined) params.set('limit', options.limit.toString());

    const res = await fetch(`${this.apiBaseUrl}/nearby?${params.toString()}`);
    const json: ApiResponse<SearchHit[]> = await res.json();
    if (!json.success || !json.data) {
      throw new Error(json.error?.message || 'Nearby query failed');
    }
    return {
      hits: json.data,
      total: json.metadata.count || json.data.length,
    };
  }

  async geocode(query: string): Promise<GeocodeResult[]> {
    const res = await fetch(`${this.apiBaseUrl}/geocode?q=${encodeURIComponent(query)}`);
    const json: ApiResponse<GeocodeResult[]> = await res.json();
    if (!json.success || !json.data) {
      throw new Error(json.error?.message || 'Geocode failed');
    }
    return json.data;
  }

  async reverseGeocode(lat: number, lon: number): Promise<GeocodeResult | null> {
    const res = await fetch(`${this.apiBaseUrl}/reverse-geocode?lat=${lat}&lon=${lon}`);
    const json: ApiResponse<GeocodeResult | null> = await res.json();
    if (!json.success) {
      throw new Error(json.error?.message || 'Reverse geocode failed');
    }
    return json.data || null;
  }

  async getDirections(options: DirectionsOptions): Promise<RouteResult> {
    const params = new URLSearchParams({
      from_lat: options.from.lat.toString(),
      from_lon: options.from.lon.toString(),
      to_lat: options.to.lat.toString(),
      to_lon: options.to.lon.toString(),
      mode: options.mode || 'driving',
    });

    const res = await fetch(`${this.apiBaseUrl}/directions?${params.toString()}`);
    const json: ApiResponse<RouteResult> = await res.json();
    if (!json.success || !json.data) {
      throw new Error(json.error?.message || 'Directions request failed');
    }
    return json.data;
  }

  async getCoverageStats(): Promise<CoverageStats> {
    const res = await fetch(`${this.apiBaseUrl}/coverage/stats`);
    const json: ApiResponse<CoverageStats> = await res.json();
    if (!json.success || !json.data) {
      throw new Error(json.error?.message || 'Failed to fetch coverage stats');
    }
    return json.data;
  }

  async getCoverageSources(): Promise<DataSource[]> {
    const res = await fetch(`${this.apiBaseUrl}/coverage/sources`);
    const json: ApiResponse<DataSource[]> = await res.json();
    if (!json.success || !json.data) {
      throw new Error(json.error?.message || 'Failed to fetch data sources');
    }
    return json.data;
  }

  async submitPlace(submission: {
    name: string;
    category: string;
    subcategory?: string;
    lat: number;
    lon: number;
    address?: string;
    phone?: string;
    website?: string;
    description?: string;
    evidence?: string;
  }): Promise<UserSubmission> {
    const res = await fetch(`${this.apiBaseUrl}/submissions`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(submission),
    });
    const json: ApiResponse<UserSubmission> = await res.json();
    if (!json.success || !json.data) {
      throw new Error(json.error?.message || 'Failed to submit place');
    }
    return json.data;
  }
}
