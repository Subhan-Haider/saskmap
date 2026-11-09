import React from 'react';
import { Utensils, ShoppingBag, HeartPulse, Trees, Bus, Landmark, Compass } from 'lucide-react';
import { useMapStore } from '../store/useMapStore';

const CATEGORIES = [
  { id: null, label: 'All Places', icon: Compass },
  { id: 'amenity', label: 'Food & Dining', icon: Utensils },
  { id: 'shop', label: 'Shopping', icon: ShoppingBag },
  { id: 'healthcare', label: 'Health & Medical', icon: HeartPulse },
  { id: 'leisure', label: 'Parks & Rec', icon: Trees },
  { id: 'transit', label: 'Transit', icon: Bus },
  { id: 'tourism', label: 'Culture & Tourism', icon: Landmark },
];

export const CategoryBar: React.FC = () => {
  const { selectedCategory, setSelectedCategory } = useMapStore();

  return (
    <div className="flex items-center gap-2 overflow-x-auto py-1 no-scrollbar">
      {CATEGORIES.map((cat) => {
        const Icon = cat.icon;
        const isActive = selectedCategory === cat.id;
        return (
          <button
            key={cat.id || 'all'}
            onClick={() => setSelectedCategory(isActive && cat.id !== null ? null : cat.id)}
            className={`flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-medium whitespace-nowrap shadow-sm backdrop-blur-md transition-all ${
              isActive
                ? 'bg-emerald-600 text-white shadow-emerald-600/30 font-semibold ring-2 ring-emerald-500/20'
                : 'bg-white/90 dark:bg-slate-900/90 text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800 border border-slate-200/80 dark:border-slate-800'
            }`}
          >
            <Icon className="w-3.5 h-3.5" />
            <span>{cat.label}</span>
          </button>
        );
      })}
    </div>
  );
};

