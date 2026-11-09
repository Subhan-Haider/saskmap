import { CoverageStats, DataSource, Place, RouteResult, SearchHit, UserSubmission } from '../types';

const API_BASE = '/api/v1';

export async function fetchSearch(query: string, category?: string | null): Promise<SearchHit[]> {
  const params = new URLSearchParams();
  if (query) params.set('q', query);
  if (category) params.set('category', category);
  params.set('limit', '30');

  const res = await fetch(`${API_BASE}/search?${params.toString()}`);
  if (!res.ok) throw new Error('Search failed');
  const json = await res.json();
  return json.data || [];
}

export async function fetchPlace(id: string): Promise<Place> {
  const res = await fetch(`${API_BASE}/places/${encodeURIComponent(id)}`);
  if (!res.ok) throw new Error('Failed to fetch place');
  const json = await res.json();
  return json.data;
}

export async function fetchDirections(
  fromLat: number,
  fromLon: number,
  toLat: number,
  toLon: number,
  mode: string
): Promise<RouteResult> {
  const params = new URLSearchParams({
    from_lat: fromLat.toString(),
    from_lon: fromLon.toString(),
    to_lat: toLat.toString(),
    to_lon: toLon.toString(),
    mode,
  });

  const res = await fetch(`${API_BASE}/directions?${params.toString()}`);
  if (!res.ok) {
    const err = await res.json().catch(() => ({}));
    throw new Error(err.error?.message || 'Could not calculate route');
  }
  const json = await res.json();
  return json.data;
}

export async function fetchCoverageStats(): Promise<CoverageStats> {
  const res = await fetch(`${API_BASE}/coverage/stats`);
  if (!res.ok) throw new Error('Failed to fetch coverage stats');
  const json = await res.json();
  return json.data;
}

export async function fetchCoverageSources(): Promise<DataSource[]> {
  const res = await fetch(`${API_BASE}/coverage/sources`);
  if (!res.ok) throw new Error('Failed to fetch sources');
  const json = await res.json();
  return json.data || [];
}

export async function submitMissingPlace(submission: {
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
  const res = await fetch(`${API_BASE}/submissions`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(submission),
  });
  if (!res.ok) throw new Error('Failed to submit place');
  const json = await res.json();
  return json.data;
}

export async function fetchSubmissions(status?: string): Promise<UserSubmission[]> {
  const params = new URLSearchParams();
  if (status) params.set('status', status);
  const res = await fetch(`${API_BASE}/submissions?${params.toString()}`);
  if (!res.ok) throw new Error('Failed to fetch submissions');
  const json = await res.json();
  return json.data || [];
}

export async function approveSubmission(id: string, notes?: string): Promise<Place> {
  const res = await fetch(`${API_BASE}/submissions/${encodeURIComponent(id)}/approve`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ reviewer_notes: notes }),
  });
  if (!res.ok) throw new Error('Failed to approve submission');
  const json = await res.json();
  return json.data;
}

export async function rejectSubmission(id: string, notes?: string): Promise<UserSubmission> {
  const res = await fetch(`${API_BASE}/submissions/${encodeURIComponent(id)}/reject`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ reviewer_notes: notes }),
  });
  if (!res.ok) throw new Error('Failed to reject submission');
  const json = await res.json();
  return json.data;
}
