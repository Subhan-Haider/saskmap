import React, { useEffect, useState } from 'react';
import {
  X,
  Database,
  Layers,
  ShieldCheck,
  Building,
  Store,
  Trees,
  Bus,
  MapPin,
  CheckCircle2,
  ExternalLink,
  Loader2,
  GitMerge,
  HelpCircle,
} from 'lucide-react';
import { fetchCoverageSources, fetchCoverageStats } from '../api/client';
import { CoverageStats, DataSource } from '../types';

interface CoverageDashboardProps {
  isOpen: boolean;
  onClose: () => void;
}

export const CoverageDashboard: React.FC<CoverageDashboardProps> = ({ isOpen, onClose }) => {
  const [stats, setStats] = useState<CoverageStats | null>(null);
  const [sources, setSources] = useState<DataSource[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!isOpen) return;
    setLoading(true);
    Promise.all([fetchCoverageStats(), fetchCoverageSources()])
      .then(([st, src]) => {
        setStats(st);
        setSources(src);
      })
      .catch((err) => console.error('Failed to load coverage data:', err))
      .finally(() => setLoading(false));
  }, [isOpen]);

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/70 backdrop-blur-sm animate-in fade-in duration-200">
      <div className="relative w-full max-w-3xl max-h-[90vh] bg-white dark:bg-slate-900 rounded-3xl shadow-2xl border border-slate-200 dark:border-slate-800 overflow-hidden flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-6 border-b border-slate-100 dark:border-slate-800">
          <div className="flex items-center gap-3">
            <div className="p-2.5 rounded-2xl bg-emerald-100 dark:bg-emerald-950/60 text-emerald-600 dark:text-emerald-400">
              <Database className="w-5 h-5" />
            </div>
            <div>
              <h2 className="text-lg font-bold text-slate-900 dark:text-slate-100">
                SaskMap Geographic Coverage Dashboard
              </h2>
              <p className="text-xs text-slate-500 dark:text-slate-400">
                Independent multi-source geospatial data aggregation for Saskatoon, SK
              </p>
            </div>
          </div>
          <button
            onClick={onClose}
            className="p-2 text-slate-400 hover:text-slate-600 dark:hover:text-slate-200 rounded-full hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-6 space-y-6">
          {loading ? (
            <div className="flex flex-col items-center justify-center py-12 gap-3 text-slate-400">
              <Loader2 className="w-8 h-8 animate-spin text-emerald-500" />
              <span className="text-sm">Calculating real dataset metrics...</span>
            </div>
          ) : stats ? (
            <>
              {/* Metric Cards Grid */}
              <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
                <div className="p-4 rounded-2xl bg-slate-50 dark:bg-slate-800/60 border border-slate-100 dark:border-slate-800">
                  <div className="flex items-center justify-between text-slate-400 mb-1">
                    <span className="text-xs font-medium">Master Places</span>
                    <MapPin className="w-4 h-4 text-emerald-500" />
                  </div>
                  <div className="text-2xl font-black text-slate-900 dark:text-slate-100">
                    {stats.total_places.toLocaleString()}
                  </div>
                  <span className="text-[10px] text-emerald-600 dark:text-emerald-400 font-semibold">
                    100% verified locations
                  </span>
                </div>

                <div className="p-4 rounded-2xl bg-slate-50 dark:bg-slate-800/60 border border-slate-100 dark:border-slate-800">
                  <div className="flex items-center justify-between text-slate-400 mb-1">
                    <span className="text-xs font-medium">Buildings</span>
                    <Building className="w-4 h-4 text-blue-500" />
                  </div>
                  <div className="text-2xl font-black text-slate-900 dark:text-slate-100">
                    {stats.total_buildings.toLocaleString()}
                  </div>
                  <span className="text-[10px] text-slate-500">3D Extrusions</span>
                </div>

                <div className="p-4 rounded-2xl bg-slate-50 dark:bg-slate-800/60 border border-slate-100 dark:border-slate-800">
                  <div className="flex items-center justify-between text-slate-400 mb-1">
                    <span className="text-xs font-medium">Transit Stops</span>
                    <Bus className="w-4 h-4 text-sky-500" />
                  </div>
                  <div className="text-2xl font-black text-slate-900 dark:text-slate-100">
                    {stats.total_transit_stops.toLocaleString()}
                  </div>
                  <span className="text-[10px] text-slate-500">City GTFS & BRT</span>
                </div>

                <div className="p-4 rounded-2xl bg-slate-50 dark:bg-slate-800/60 border border-slate-100 dark:border-slate-800">
                  <div className="flex items-center justify-between text-slate-400 mb-1">
                    <span className="text-xs font-medium">Duplicates Merged</span>
                    <GitMerge className="w-4 h-4 text-purple-500" />
                  </div>
                  <div className="text-2xl font-black text-slate-900 dark:text-slate-100">
                    {stats.duplicates_merged.toLocaleString()}
                  </div>
                  <span className="text-[10px] text-purple-600 dark:text-purple-400">Entity Resolution</span>
                </div>
              </div>

              {/* Breakdown by Category */}
              <div className="space-y-3">
                <h3 className="text-xs font-bold uppercase tracking-wider text-slate-400 dark:text-slate-500">
                  Locations by Category
                </h3>
                <div className="grid grid-cols-2 sm:grid-cols-3 gap-2.5">
                  {Object.entries(stats.by_category).map(([cat, count]) => (
                    <div
                      key={cat}
                      className="flex items-center justify-between p-3 rounded-xl bg-slate-50 dark:bg-slate-800/40 text-xs border border-slate-100 dark:border-slate-800/60"
                    >
                      <span className="capitalize font-medium text-slate-700 dark:text-slate-300">
                        {cat === 'amenity' ? 'Food & Amenities' : cat}
                      </span>
                      <span className="font-bold text-slate-900 dark:text-slate-100">
                        {count.toLocaleString()}
                      </span>
                    </div>
                  ))}
                </div>
              </div>

              {/* Source Provenance Registry */}
              <div className="space-y-3">
                <div className="flex items-center justify-between">
                  <h3 className="text-xs font-bold uppercase tracking-wider text-slate-400 dark:text-slate-500">
                    Official Data Source Registry & Legal Provenance
                  </h3>
                  <span className="text-[11px] text-slate-400 flex items-center gap-1">
                    <ShieldCheck className="w-3.5 h-3.5 text-emerald-500" />
                    <span>Open Licences Only</span>
                  </span>
                </div>

                <div className="space-y-2">
                  {sources.map((src) => (
                    <div
                      key={src.source_id}
                      className="p-3.5 rounded-2xl bg-slate-50 dark:bg-slate-800/40 border border-slate-100 dark:border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-2 text-xs"
                    >
                      <div>
                        <div className="flex items-center gap-2">
                          <h4 className="font-bold text-slate-800 dark:text-slate-200">
                            {src.dataset_name}
                          </h4>
                          <span className="px-2 py-0.5 rounded-md bg-emerald-100 dark:bg-emerald-950/70 text-emerald-700 dark:text-emerald-400 font-mono text-[10px]">
                            {src.license}
                          </span>
                        </div>
                        <p className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5">
                          Publisher: {src.publisher} • {src.records_imported.toLocaleString()} records
                        </p>
                      </div>

                      <div className="flex items-center gap-2 self-start sm:self-auto">
                        <a
                          href={src.source_url}
                          target="_blank"
                          rel="noreferrer"
                          className="flex items-center gap-1 text-emerald-600 hover:underline text-[11px]"
                        >
                          <span>Portal</span>
                          <ExternalLink className="w-3 h-3" />
                        </a>
                      </div>
                    </div>
                  ))}
                </div>
              </div>

              {/* Explanation of measurement */}
              <div className="p-4 rounded-2xl bg-amber-50/70 dark:bg-amber-950/30 border border-amber-200/50 dark:border-amber-800/40 text-xs text-amber-900 dark:text-amber-200/90 space-y-1">
                <div className="font-bold flex items-center gap-1.5">
                  <HelpCircle className="w-4 h-4 text-amber-600 dark:text-amber-400" />
                  <span>Coverage Methodology & Lawful Data Integrity</span>
                </div>
                <p className="text-[11px] leading-relaxed text-amber-800/90 dark:text-amber-300/80">
                  SaskMap aggregates exclusively from open, legally redistributable sources: OpenStreetMap,
                  Overture Maps Foundation (CDLA-Permissive-2.0), City of Saskatoon Open Data, and Wikidata.
                  No proprietary Google Maps data or copyright-restricted databases are scraped or copied.
                  Locations are harmonized using geographic coordinate fusion and multi-criteria duplicate detection.
                </p>
              </div>
            </>
          ) : (
            <div className="text-center py-8 text-sm text-slate-400">
              Could not load coverage statistics.
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

