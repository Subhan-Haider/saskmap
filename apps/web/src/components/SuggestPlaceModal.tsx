import React, { useState, useEffect } from 'react';
import {
  X,
  PlusCircle,
  MapPin,
  CheckCircle2,
  AlertCircle,
  Loader2,
  ShieldAlert,
  Check,
  Ban,
} from 'lucide-react';
import {
  approveSubmission,
  fetchSubmissions,
  rejectSubmission,
  submitMissingPlace,
} from '../api/client';
import { UserSubmission } from '../types';

interface SuggestPlaceModalProps {
  isOpen: boolean;
  onClose: () => void;
  defaultCoords?: { lat: number; lon: number };
}

export const SuggestPlaceModal: React.FC<SuggestPlaceModalProps> = ({
  isOpen,
  onClose,
  defaultCoords,
}) => {
  const [activeTab, setActiveTab] = useState<'submit' | 'review'>('submit');

  // Form State
  const [name, setName] = useState('');
  const [category, setCategory] = useState('amenity');
  const [subcategory, setSubcategory] = useState('restaurant');
  const [lat, setLat] = useState(defaultCoords ? defaultCoords.lat.toString() : '52.1332');
  const [lon, setLon] = useState(defaultCoords ? defaultCoords.lon.toString() : '-106.6700');
  const [address, setAddress] = useState('');
  const [phone, setPhone] = useState('');
  const [website, setWebsite] = useState('');
  const [description, setDescription] = useState('');
  const [evidence, setEvidence] = useState('');

  const [submitting, setSubmitting] = useState(false);
  const [successMsg, setSuccessMsg] = useState(false);
  const [errorMsg, setErrorMsg] = useState('');

  // Review State
  const [submissions, setSubmissions] = useState<UserSubmission[]>([]);
  const [loadingReview, setLoadingReview] = useState(false);

  useEffect(() => {
    if (defaultCoords) {
      setLat(defaultCoords.lat.toFixed(5));
      setLon(defaultCoords.lon.toFixed(5));
    }
  }, [defaultCoords]);

  useEffect(() => {
    if (activeTab === 'review') {
      loadPendingSubmissions();
    }
  }, [activeTab]);

  const loadPendingSubmissions = () => {
    setLoadingReview(true);
    fetchSubmissions('pending')
      .then((data) => setSubmissions(data))
      .catch((err) => console.error('Failed to load submissions:', err))
      .finally(() => setLoadingReview(false));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) {
      setErrorMsg('Please enter a place name.');
      return;
    }

    const latNum = parseFloat(lat);
    const lonNum = parseFloat(lon);
    if (isNaN(latNum) || isNaN(lonNum)) {
      setErrorMsg('Invalid coordinates.');
      return;
    }

    setSubmitting(true);
    setErrorMsg('');
    try {
      await submitMissingPlace({
        name: name.trim(),
        category,
        subcategory: subcategory.trim() || undefined,
        lat: latNum,
        lon: lonNum,
        address: address.trim() || undefined,
        phone: phone.trim() || undefined,
        website: website.trim() || undefined,
        description: description.trim() || undefined,
        evidence: evidence.trim() || undefined,
      });

      setSuccessMsg(true);
      setName('');
      setAddress('');
      setPhone('');
      setWebsite('');
      setDescription('');
      setEvidence('');
      setTimeout(() => setSuccessMsg(false), 4000);
    } catch (err: any) {
      setErrorMsg(err.message || 'Submission failed.');
    } finally {
      setSubmitting(false);
    }
  };

  const handleApprove = async (id: string) => {
    try {
      await approveSubmission(id, 'Approved via moderator console');
      loadPendingSubmissions();
      alert('Submission approved and merged into live Saskatoon places!');
    } catch (err: any) {
      alert('Error approving submission: ' + err.message);
    }
  };

  const handleReject = async (id: string) => {
    try {
      await rejectSubmission(id, 'Insufficient evidence or duplicate');
      loadPendingSubmissions();
    } catch (err: any) {
      alert('Error rejecting submission: ' + err.message);
    }
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/70 backdrop-blur-sm animate-in fade-in duration-200">
      <div className="relative w-full max-w-xl max-h-[90vh] bg-white dark:bg-slate-900 rounded-3xl shadow-2xl border border-slate-200 dark:border-slate-800 overflow-hidden flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-6 border-b border-slate-100 dark:border-slate-800">
          <div className="flex items-center gap-3">
            <div className="p-2.5 rounded-2xl bg-emerald-100 dark:bg-emerald-950/60 text-emerald-600 dark:text-emerald-400">
              <PlusCircle className="w-5 h-5" />
            </div>
            <div>
              <h2 className="text-lg font-bold text-slate-900 dark:text-slate-100">
                Community Place Contributions
              </h2>
              <p className="text-xs text-slate-500 dark:text-slate-400">
                Suggest a missing Saskatoon place or review pending submissions
              </p>
            </div>
          </div>
          <button
            onClick={onClose}
            className="p-2 text-slate-400 hover:text-slate-600 dark:hover:text-slate-200 rounded-full hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Tabs */}
        <div className="flex border-b border-slate-100 dark:border-slate-800 px-6 bg-slate-50/60 dark:bg-slate-900/40">
          <button
            onClick={() => setActiveTab('submit')}
            className={`py-3 px-4 text-xs font-bold border-b-2 transition-colors ${
              activeTab === 'submit'
                ? 'border-emerald-500 text-emerald-600 dark:text-emerald-400'
                : 'border-transparent text-slate-500 hover:text-slate-700 dark:hover:text-slate-300'
            }`}
          >
            Suggest Missing Place
          </button>
          <button
            onClick={() => setActiveTab('review')}
            className={`py-3 px-4 text-xs font-bold border-b-2 transition-colors ${
              activeTab === 'review'
                ? 'border-emerald-500 text-emerald-600 dark:text-emerald-400'
                : 'border-transparent text-slate-500 hover:text-slate-700 dark:hover:text-slate-300'
            }`}
          >
            Moderation Queue ({submissions.length})
          </button>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-6">
          {activeTab === 'submit' ? (
            <form onSubmit={handleSubmit} className="space-y-4 text-xs">
              {successMsg && (
                <div className="flex items-center gap-2 p-3.5 rounded-2xl bg-emerald-50 dark:bg-emerald-950/60 text-emerald-700 dark:text-emerald-300 border border-emerald-200/50">
                  <CheckCircle2 className="w-5 h-5 shrink-0 text-emerald-500" />
                  <span>
                    Thank you! Your suggestion has been queued for moderation review.
                  </span>
                </div>
              )}

              {errorMsg && (
                <div className="flex items-center gap-2 p-3.5 rounded-2xl bg-red-50 dark:bg-red-950/60 text-red-700 dark:text-red-300 border border-red-200/50">
                  <AlertCircle className="w-5 h-5 shrink-0 text-red-500" />
                  <span>{errorMsg}</span>
                </div>
              )}

              <div>
                <label className="block font-medium text-slate-700 dark:text-slate-300 mb-1">
                  Place Name *
                </label>
                <input
                  type="text"
                  required
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="e.g. Homestead Ice Cream, Saskatoon Shingle Clinic"
                  className="w-full px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-800 text-slate-800 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-emerald-500/40"
                />
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="block font-medium text-slate-700 dark:text-slate-300 mb-1">
                    Category *
                  </label>
                  <select
                    value={category}
                    onChange={(e) => setCategory(e.target.value)}
                    className="w-full px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-800 text-slate-800 dark:text-slate-200 focus:outline-none"
                  >
                    <option value="amenity">Food & Amenities</option>
                    <option value="shop">Shopping & Retail</option>
                    <option value="healthcare">Healthcare & Medical</option>
                    <option value="leisure">Parks & Recreation</option>
                    <option value="tourism">Tourism & Culture</option>
                    <option value="transit">Transportation</option>
                  </select>
                </div>

                <div>
                  <label className="block font-medium text-slate-700 dark:text-slate-300 mb-1">
                    Specific Subcategory
                  </label>
                  <input
                    type="text"
                    value={subcategory}
                    onChange={(e) => setSubcategory(e.target.value)}
                    placeholder="e.g. cafe, pharmacy, bakery"
                    className="w-full px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-800 text-slate-800 dark:text-slate-200 focus:outline-none"
                  />
                </div>
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="block font-medium text-slate-700 dark:text-slate-300 mb-1">
                    Latitude *
                  </label>
                  <input
                    type="number"
                    step="any"
                    required
                    value={lat}
                    onChange={(e) => setLat(e.target.value)}
                    className="w-full px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-800 text-slate-800 dark:text-slate-200 focus:outline-none"
                  />
                </div>
                <div>
                  <label className="block font-medium text-slate-700 dark:text-slate-300 mb-1">
                    Longitude *
                  </label>
                  <input
                    type="number"
                    step="any"
                    required
                    value={lon}
                    onChange={(e) => setLon(e.target.value)}
                    className="w-full px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-800 text-slate-800 dark:text-slate-200 focus:outline-none"
                  />
                </div>
              </div>

              <div>
                <label className="block font-medium text-slate-700 dark:text-slate-300 mb-1">
                  Civic Address
                </label>
                <input
                  type="text"
                  value={address}
                  onChange={(e) => setAddress(e.target.value)}
                  placeholder="e.g. 822 Victoria Ave, Saskatoon, SK"
                  className="w-full px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-800 text-slate-800 dark:text-slate-200 focus:outline-none"
                />
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="block font-medium text-slate-700 dark:text-slate-300 mb-1">
                    Phone Number
                  </label>
                  <input
                    type="tel"
                    value={phone}
                    onChange={(e) => setPhone(e.target.value)}
                    placeholder="+1-306-xxx-xxxx"
                    className="w-full px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-800 text-slate-800 dark:text-slate-200 focus:outline-none"
                  />
                </div>
                <div>
                  <label className="block font-medium text-slate-700 dark:text-slate-300 mb-1">
                    Website URL
                  </label>
                  <input
                    type="url"
                    value={website}
                    onChange={(e) => setWebsite(e.target.value)}
                    placeholder="https://..."
                    className="w-full px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-800 text-slate-800 dark:text-slate-200 focus:outline-none"
                  />
                </div>
              </div>

              <div>
                <label className="block font-medium text-slate-700 dark:text-slate-300 mb-1">
                  Evidence / Verification Source
                </label>
                <input
                  type="text"
                  value={evidence}
                  onChange={(e) => setEvidence(e.target.value)}
                  placeholder="e.g. Official business storefront sign, municipal registry"
                  className="w-full px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-800 text-slate-800 dark:text-slate-200 focus:outline-none"
                />
              </div>

              <button
                type="submit"
                disabled={submitting}
                className="w-full py-3 rounded-2xl bg-emerald-600 hover:bg-emerald-500 disabled:opacity-50 text-white font-semibold text-xs shadow-lg shadow-emerald-600/20 transition-all flex items-center justify-center gap-2"
              >
                {submitting ? (
                  <>
                    <Loader2 className="w-4 h-4 animate-spin" />
                    <span>Submitting...</span>
                  </>
                ) : (
                  <>
                    <PlusCircle className="w-4 h-4" />
                    <span>Submit Missing Place</span>
                  </>
                )}
              </button>
            </form>
          ) : (
            <div className="space-y-3">
              {loadingReview ? (
                <div className="text-center py-8 text-slate-400">Loading queue...</div>
              ) : submissions.length === 0 ? (
                <div className="text-center py-8 text-slate-400 text-xs">
                  No pending submissions in the moderation queue.
                </div>
              ) : (
                submissions.map((sub) => (
                  <div
                    key={sub.id}
                    className="p-4 rounded-2xl bg-slate-50 dark:bg-slate-800/40 border border-slate-200 dark:border-slate-800 space-y-2 text-xs"
                  >
                    <div className="flex items-start justify-between">
                      <div>
                        <h4 className="font-bold text-slate-900 dark:text-slate-100 text-sm">
                          {sub.name}
                        </h4>
                        <span className="text-[11px] px-2 py-0.5 rounded-full bg-emerald-100 dark:bg-emerald-950/60 text-emerald-700 dark:text-emerald-400 font-semibold uppercase">
                          {sub.subcategory || sub.category}
                        </span>
                      </div>
                      <div className="flex items-center gap-1">
                        <button
                          onClick={() => handleApprove(sub.id)}
                          title="Approve & Publish to Map"
                          className="flex items-center gap-1 px-3 py-1.5 rounded-xl bg-emerald-600 hover:bg-emerald-500 text-white font-medium text-[11px]"
                        >
                          <Check className="w-3.5 h-3.5" />
                          <span>Approve</span>
                        </button>
                        <button
                          onClick={() => handleReject(sub.id)}
                          title="Reject"
                          className="p-1.5 text-slate-400 hover:text-red-500 rounded-xl hover:bg-slate-200 dark:hover:bg-slate-700"
                        >
                          <Ban className="w-4 h-4" />
                        </button>
                      </div>
                    </div>

                    <div className="text-slate-600 dark:text-slate-300 space-y-0.5 text-[11px]">
                      {sub.address && <p>📍 {sub.address}</p>}
                      {sub.phone && <p>📞 {sub.phone}</p>}
                      {sub.website && <p>🌐 {sub.website}</p>}
                      {sub.evidence && <p className="italic">Evidence: {sub.evidence}</p>}
                      <p className="text-slate-400 text-[10px]">
                        Coordinates: {sub.coordinates.lat.toFixed(5)}, {sub.coordinates.lon.toFixed(5)} • Submitted: {new Date(sub.submitted_at).toLocaleDateString()}
                      </p>
                    </div>
                  </div>
                ))
              )}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

