import { SaskMapConfig } from './types';

export interface SaskMapOptions {
  container: string | HTMLElement;
  center?: [number, number]; // [lon, lat]
  zoom?: number;
  pitch?: number;
  bearing?: number;
  style?: 'light' | 'dark' | 'minimal' | 'detailed' | string;
  config?: SaskMapConfig;
}

/**
 * Factory helper to initialize a MapLibre map configured with SaskMap styles and tile services
 */
export async function createMap(options: SaskMapOptions): Promise<any> {
  const maplibre = (window as any).maplibregl || await import('maplibre-gl');
  const apiBase = options.config?.apiBaseUrl || 'http://localhost:8080/api/v1';
  const styleName = options.style || 'light';
  const styleUrl = `${apiBase}/styles/${styleName}.json`;

  const map = new maplibre.Map({
    container: options.container,
    style: styleUrl,
    center: options.center || [-106.6700, 52.1332], // Saskatoon downtown
    zoom: options.zoom || 13,
    pitch: options.pitch || 0,
    bearing: options.bearing || 0,
    maxBounds: [
      [-107.10, 51.90], // Southwest
      [-106.20, 52.35], // Northeast
    ],
  });

  return map;
}

