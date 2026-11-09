


"""
SaskMap Multi-Source Geographic Data Aggregation & Deduplication System
Aggregates authentic, legally reusable location data for Saskatoon from:
1. OpenStreetMap (ODbL 1.0)
2. Overture Maps Foundation (CDLA-Permissive-2.0)
3. City of Saskatoon Open Data & Transit (Open Government Licence - Saskatoon)
4. Wikidata (CC0 Public Domain)
"""

import os
import sys
import json
import math
import re
import urllib.request
import urllib.parse
from datetime import datetime, timezone

def utc_now_iso():
    return datetime.now(timezone.utc).isoformat()

BBOX = {
    'min_lon': -106.85,
    'min_lat': 52.03,
    'max_lon': -106.48,
    'max_lat': 52.24
}

PROCESSED_DIR = os.path.join(os.path.dirname(__file__), '..', 'map-data', 'processed')
os.makedirs(PROCESSED_DIR, exist_ok=True)

def haversine(lat1, lon1, lat2, lon2):
    R = 6371000.0  # Earth radius in meters
    phi1 = math.radians(lat1)
    phi2 = math.radians(lat2)
    delta_phi = math.radians(lat2 - lat1)
    delta_lambda = math.radians(lon2 - lon1)

    a = math.sin(delta_phi / 2.0)**2 + math.cos(phi1) * math.cos(phi2) * math.sin(delta_lambda / 2.0)**2
    c = 2.0 * math.atan2(math.sqrt(a), math.sqrt(1.0 - a))
    return R * c

def normalize_name(name):
    if not name:
        return ""
    s = name.lower()
    # Strip common legal entity suffixes
    s = re.sub(r'\b(inc|ltd|llc|corp|corporation|limited|co)\b\.?', '', s)
    # Standardize street types if in name
    s = re.sub(r'\bave\b\.?', 'avenue', s)
    s = re.sub(r'\bst\b\.?', 'street', s)
    s = re.sub(r'\brd\b\.?', 'road', s)
    s = re.sub(r'\bdr\b\.?', 'drive', s)
    s = re.sub(r'\bblvd\b\.?', 'boulevard', s)
    # Remove punctuation
    s = re.sub(r'[^\w\s]', '', s)
    return ' '.join(s.split())

def name_similarity(n1, n2):
    s1 = normalize_name(n1)
    s2 = normalize_name(n2)
    if not s1 or not s2:
        return 0.0
    if s1 == s2:
        return 1.0
    
    tokens1 = set(s1.split())
    tokens2 = set(s2.split())
    if not tokens1 or not tokens2:
        return 0.0
    
    intersection = tokens1.intersection(tokens2)
    union = tokens1.union(tokens2)
    jaccard = len(intersection) / len(union)
    
    # Prefix / substring bonus
    if s1 in s2 or s2 in s1:
        jaccard = max(jaccard, 0.75)
    return jaccard

def normalize_phone(phone):
    if not phone:
        return None
    digits = re.sub(r'\D', '', str(phone))
    if len(digits) == 10:
        return f"+1-{digits[:3]}-{digits[3:6]}-{digits[6:]}"
    elif len(digits) == 11 and digits.startswith('1'):
        return f"+1-{digits[1:4]}-{digits[4:7]}-{digits[7:]}"
    return phone

def map_overture_category(basic_cat, taxonomy):
    primary = ""
    if taxonomy and isinstance(taxonomy, dict):
        primary = taxonomy.get('primary') or ""
    cat_str = f"{basic_cat or ''} {primary}".lower()

    if any(k in cat_str for k in ['restaurant', 'cafe', 'coffee', 'fast_food', 'bar', 'bakery', 'pub', 'bistro', 'food', 'diner']):
        return ('amenity', primary or 'restaurant')
    elif any(k in cat_str for k in ['shop', 'store', 'market', 'retail', 'supermarket', 'mall', 'boutique', 'grocery']):
        return ('shop', primary or 'retail')
    elif any(k in cat_str for k in ['health', 'medical', 'hospital', 'clinic', 'pharmacy', 'dentist', 'doctor']):
        return ('healthcare', primary or 'clinic')
    elif any(k in cat_str for k in ['park', 'gym', 'fitness', 'sport', 'recreation', 'golf', 'swimming']):
        return ('leisure', primary or 'sports_centre')
    elif any(k in cat_str for k in ['hotel', 'motel', 'tourism', 'museum', 'art_gallery', 'theatre', 'attraction']):
        return ('tourism', primary or 'hotel')
    elif any(k in cat_str for k in ['bank', 'atm', 'credit_union']):
        return ('amenity', 'bank')
    elif any(k in cat_str for k in ['school', 'university', 'college', 'education', 'library']):
        return ('amenity', primary or 'school')
    elif any(k in cat_str for k in ['government', 'post_office', 'police', 'fire_station', 'civic']):
        return ('amenity', primary or 'government')
    else:
        return ('amenity', primary or basic_cat or 'business')

def fetch_overture_places():
    print("Extracting Overture Maps Places for Saskatoon...")
    try:
        import overturemaps
        table = overturemaps.record_batch_reader(
            'place',
            bbox=(BBOX['min_lon'], BBOX['min_lat'], BBOX['max_lon'], BBOX['max_lat'])
        ).read_all()
        
        places = []
        rows = table.to_pylist()
        print(f"Overture returned {len(rows)} raw records.")
        for row in rows:
            name_obj = row.get('names') or {}
            primary_name = name_obj.get('primary')
            if not primary_name:
                continue

            bbox = row.get('bbox') or {}
            lon = (bbox.get('xmin', 0.0) + bbox.get('xmax', 0.0)) / 2.0
            lat = (bbox.get('ymin', 0.0) + bbox.get('ymax', 0.0)) / 2.0
            if not (BBOX['min_lat'] <= lat <= BBOX['max_lat'] and BBOX['min_lon'] <= lon <= BBOX['max_lon']):
                continue

            addr_list = row.get('addresses') or []
            addr = None
            if addr_list and isinstance(addr_list[0], dict):
                freeform = addr_list[0].get('freeform')
                postcode = addr_list[0].get('postcode')
                if freeform:
                    addr = f"{freeform}, Saskatoon, SK" if 'Saskatoon' not in freeform else freeform
                    if postcode:
                        addr += f" {postcode}"

            websites = row.get('websites') or []
            website = websites[0] if websites else None

            phones = row.get('phones') or []
            phone = normalize_phone(phones[0]) if phones else None

            cat, subcat = map_overture_category(row.get('basic_category'), row.get('taxonomy'))

            places.append({
                'id': f"ovtr_{row.get('id')}",
                'osm_id': 0,
                'name': primary_name,
                'category': cat,
                'subcategory': subcat,
                'coordinates': {'lat': lat, 'lon': lon},
                'address': addr,
                'phone': phone,
                'website': website,
                'opening_hours': None,
                'description': None,
                'wheelchair': None,
                'source': 'Overture Maps',
                'confidence': row.get('confidence', 0.8),
                'last_updated': utc_now_iso(),
                'tags': {'source_id': str(row.get('id')), 'dataset': 'overture_places'}
            })
        print(f"Validated {len(places)} places from Overture Maps.")
        return places
    except Exception as e:
        print(f"Warning: Failed to fetch Overture places: {e}")
        return []

def fetch_wikidata_places():
    print("Fetching Saskatoon places from Wikidata SPARQL...")
    query = """
    SELECT ?item ?itemLabel ?coord ?typeLabel ?website ?street WHERE {
      ?item wdt:P131* wd:Q10566 ;
            wdt:P625 ?coord .
      OPTIONAL { ?item wdt:P31 ?type . }
      OPTIONAL { ?item wdt:P856 ?website . }
      OPTIONAL { ?item wdt:P669 ?street . }
      SERVICE wikibase:label { bd:serviceParam wikibase:language "en". }
    } LIMIT 1000
    """
    url = 'https://query.wikidata.org/sparql?query=' + urllib.parse.quote(query) + '&format=json'
    req = urllib.request.Request(url, headers={'User-Agent': 'SaskMapPlatform/1.0 (contact@saskmap.local)'})
    places = []
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            data = json.loads(resp.read().decode('utf-8'))
            bindings = data.get('results', {}).get('bindings', [])
            print(f"Wikidata returned {len(bindings)} records.")

            for b in bindings:
                name = b.get('itemLabel', {}).get('value')
                coord_str = b.get('coord', {}).get('value', '')
                if not name or 'Point(' not in coord_str:
                    continue

                # Point(lon lat)
                coords = coord_str.replace('Point(', '').replace(')', '').split()
                if len(coords) < 2:
                    continue
                lon = float(coords[0])
                lat = float(coords[1])

                if not (BBOX['min_lat'] <= lat <= BBOX['max_lat'] and BBOX['min_lon'] <= lon <= BBOX['max_lon']):
                    continue

                type_label = b.get('typeLabel', {}).get('value', '').lower()
                website = b.get('website', {}).get('value')
                qid = b.get('item', {}).get('value', '').split('/')[-1]

                # Map type
                if any(k in type_label for k in ['hospital', 'clinic', 'health']):
                    cat, subcat = ('healthcare', type_label or 'hospital')
                elif any(k in type_label for k in ['school', 'university', 'college', 'faculty']):
                    cat, subcat = ('amenity', type_label or 'school')
                elif any(k in type_label for k in ['park', 'garden', 'recreation', 'nature']):
                    cat, subcat = ('leisure', type_label or 'park')
                elif any(k in type_label for k in ['museum', 'historic', 'monument', 'library', 'theatre', 'building']):
                    cat, subcat = ('tourism', type_label or 'landmark')
                else:
                    cat, subcat = ('amenity', type_label or 'civic')

                places.append({
                    'id': f"wiki_{qid}",
                    'osm_id': 0,
                    'name': name,
                    'category': cat,
                    'subcategory': subcat,
                    'coordinates': {'lat': lat, 'lon': lon},
                    'address': 'Saskatoon, SK',
                    'phone': None,
                    'website': website,
                    'opening_hours': None,
                    'description': f"Wikidata entity {qid} ({type_label})",
                    'wheelchair': None,
                    'source': 'Wikidata',
                    'confidence': 0.95,
                    'last_updated': utc_now_iso(),
                    'tags': {'wikidata_id': qid, 'type': type_label}
                })
        print(f"Validated {len(places)} places from Wikidata.")
    except Exception as e:
        print(f"Warning: Failed to fetch Wikidata places: {e}")
    return places

def fetch_saskatoon_city_transit():
    print("Fetching City of Saskatoon Official Transit Stops & BRT Stations...")
    places = []
    
    # 1. Transit Stops
    url = 'https://services2.arcgis.com/eJz9754Ox6TaFSC2/arcgis/rest/services/Transit_Stops/FeatureServer/0/query?where=1%3D1&outFields=*&f=geojson&resultRecordCount=2000'
    req = urllib.request.Request(url, headers={'User-Agent': 'SaskMap/1.0'})
    try:
        with urllib.request.urlopen(req, timeout=15) as resp:
            data = json.loads(resp.read().decode('utf-8'))
            feats = data.get('features', [])
            print(f"City Transit FeatureServer returned {len(feats)} stops.")
            for f in feats:
                props = f.get('properties', {}) or {}
                geom = f.get('geometry')
                if not geom:
                    # In some ArcGIS feature queries, coordinates are in props: stop_lon, stop_lat
                    lon = props.get('stop_lon')
                    lat = props.get('stop_lat')
                else:
                    coords = geom.get('coordinates', [])
                    if len(coords) < 2:
                        continue
                    lon, lat = coords[0], coords[1]

                if lon is None or lat is None:
                    continue
                name = props.get('stop_name') or f"Bus Stop {props.get('stop_code')}"
                code = str(props.get('stop_code') or '')

                places.append({
                    'id': f"cos_transit_{code or props.get('ObjectId')}",
                    'osm_id': 0,
                    'name': name,
                    'category': 'transit',
                    'subcategory': 'bus_stop',
                    'coordinates': {'lat': lat, 'lon': lon},
                    'address': f"Stop #{code}, Saskatoon, SK" if code else 'Saskatoon, SK',
                    'phone': '+1-306-975-3100',
                    'website': 'https://transit.saskatoon.ca',
                    'opening_hours': None,
                    'description': f"Saskatoon Transit Stop #{code}",
                    'wheelchair': 'yes' if props.get('wheelchair_boarding') == 1 else None,
                    'source': 'City of Saskatoon Open Data',
                    'confidence': 0.99,
                    'last_updated': utc_now_iso(),
                    'tags': {'stop_code': code, 'operator': 'Saskatoon Transit'}
                })
    except Exception as e:
        print(f"Warning: Failed to fetch City Transit stops: {e}")

    # 2. BRT Stations
    url2 = 'https://services2.arcgis.com/eJz9754Ox6TaFSC2/arcgis/rest/services/BRT_Stations/FeatureServer/0/query?where=1%3D1&outFields=*&f=geojson'
    req2 = urllib.request.Request(url2, headers={'User-Agent': 'SaskMap/1.0'})
    try:
        with urllib.request.urlopen(req2, timeout=10) as resp:
            data2 = json.loads(resp.read().decode('utf-8'))
            feats2 = data2.get('features', [])
            print(f"City BRT FeatureServer returned {len(feats2)} stations.")
            for f in feats2:
                props = f.get('properties', {})
                coords = f.get('geometry', {}).get('coordinates', [])
                if len(coords) < 2:
                    continue
                name = f"BRT Station: {props.get('RefName') or 'Station'}"
                places.append({
                    'id': f"cos_brt_{props.get('FID')}",
                    'osm_id': 0,
                    'name': name,
                    'category': 'transit',
                    'subcategory': 'rapid_transit_station',
                    'coordinates': {'lat': coords[1], 'lon': coords[0]},
                    'address': 'Saskatoon, SK',
                    'phone': '+1-306-975-3100',
                    'website': 'https://saskatoon.ca/brt',
                    'opening_hours': None,
                    'description': 'Saskatoon Bus Rapid Transit (BRT) Station',
                    'wheelchair': 'yes',
                    'source': 'City of Saskatoon Open Data',
                    'confidence': 0.99,
                    'last_updated': utc_now_iso(),
                    'tags': {'station': props.get('RefName', '')}
                })
    except Exception as e:
        print(f"Warning: Failed to fetch BRT stations: {e}")

    return places

def run_deduplication(sources_places):
    print("\nRunning Multi-Criteria Duplicate Detection & Fusion Engine...")
    master_places = []
    # Spatial grid index for fast distance candidates (approx 100m grid cells)
    grid = {}
    duplicates_detected = 0

    def grid_key(lat, lon):
        return (int(lat * 1000), int(lon * 1000))

    for p in sources_places:
        lat = p['coordinates']['lat']
        lon = p['coordinates']['lon']
        gk = grid_key(lat, lon)

        # Check neighbor grid cells
        candidates = []
        for dlat in (-1, 0, 1):
            for dlon in (-1, 0, 1):
                candidates.extend(grid.get((gk[0] + dlat, gk[1] + dlon), []))

        matched_idx = None
        best_score = 0.0

        for idx in candidates:
            existing = master_places[idx]
            dist = haversine(lat, lon, existing['coordinates']['lat'], existing['coordinates']['lon'])

            if dist > 60.0:  # Beyond 60 meters, unlikely duplicate
                continue

            sim = name_similarity(p['name'], existing['name'])
            confidence = sim

            # Boost exact website or phone match
            if p.get('website') and existing.get('website') and p['website'].rstrip('/') == existing['website'].rstrip('/'):
                confidence += 0.25
            if p.get('phone') and existing.get('phone') and p['phone'] == existing['phone']:
                confidence += 0.25

            # Distance proximity factor
            dist_factor = max(0.0, 1.0 - (dist / 60.0))
            final_match_score = (confidence * 0.75) + (dist_factor * 0.25)

            if final_match_score >= 0.82 and final_match_score > best_score:
                best_score = final_match_score
                matched_idx = idx

        if matched_idx is not None:
            # Merge into existing record
            existing = master_places[matched_idx]
            duplicates_detected += 1
            # Merge fields if missing
            if not existing.get('address') and p.get('address'):
                existing['address'] = p['address']
            if not existing.get('phone') and p.get('phone'):
                existing['phone'] = p['phone']
            if not existing.get('website') and p.get('website'):
                existing['website'] = p['website']
            if not existing.get('opening_hours') and p.get('opening_hours'):
                existing['opening_hours'] = p['opening_hours']

            # Record provenance
            if 'provenance' not in existing:
                existing['provenance'] = [existing['source']]
            if p['source'] not in existing['provenance']:
                existing['provenance'].append(p['source'])
        else:
            # New unique entity
            p['provenance'] = [p['source']]
            new_idx = len(master_places)
            master_places.append(p)
            if gk not in grid:
                grid[gk] = []
            grid[gk].append(new_idx)

    print(f"Duplicate Detection Complete. Processed {len(sources_places)} inputs, detected and merged {duplicates_detected} duplicates.")
    print(f"Master unique places count: {len(master_places)}")
    return master_places, duplicates_detected

def main():
    print("==========================================================")
    print("SaskMap Multi-Source Location Coverage Maximizer")
    print(f"Area: Saskatoon, Saskatchewan, Canada")
    print("==========================================================")

    all_raw_places = []

    # 1. Existing OpenStreetMap places
    osm_file = os.path.join(PROCESSED_DIR, 'saskatoon_places.json')
    if os.path.exists(osm_file):
        with open(osm_file, 'r', encoding='utf-8') as f:
            osm_places = json.load(f)
            print(f"Loaded {len(osm_places)} places from OpenStreetMap baseline.")
            all_raw_places.extend(osm_places)

    # 2. Overture Maps
    ovtr_places = fetch_overture_places()
    all_raw_places.extend(ovtr_places)

    # 3. Wikidata
    wiki_places = fetch_wikidata_places()
    all_raw_places.extend(wiki_places)

    # 4. City of Saskatoon Official Transit & BRT
    transit_places = fetch_saskatoon_city_transit()
    all_raw_places.extend(transit_places)

    # Deduplicate and Fuse
    master_places, duplicates_count = run_deduplication(all_raw_places)

    # Save Master places JSON
    master_json_path = os.path.join(PROCESSED_DIR, 'saskatoon_places.json')
    with open(master_json_path, 'w', encoding='utf-8') as f:
        json.dump(master_places, f, ensure_ascii=False)
    print(f"Saved master places ({len(master_places)}) to {master_json_path}")

    # Save places.geojson for MapLibre
    features = []
    for p in master_places:
        features.append({
            'type': 'Feature',
            'geometry': {
                'type': 'Point',
                'coordinates': [p['coordinates']['lon'], p['coordinates']['lat']]
            },
            'properties': {
                'id': p['id'],
                'name': p['name'],
                'category': p['category'],
                'subcategory': p.get('subcategory'),
                'address': p.get('address'),
                'phone': p.get('phone'),
                'website': p.get('website'),
                'opening_hours': p.get('opening_hours'),
                'source': p.get('source'),
                'provenance': p.get('provenance', [p.get('source')])
            }
        })
    geojson_path = os.path.join(PROCESSED_DIR, 'places.geojson')
    with open(geojson_path, 'w', encoding='utf-8') as f:
        json.dump({'type': 'FeatureCollection', 'features': features}, f, ensure_ascii=False)
    print(f"Saved GeoJSON places to {geojson_path}")

    # Generate Source Registry & Provenance Manifest
    registry = [
        {
            'source_id': 'overture_maps',
            'dataset_name': 'Overture Maps Places (Saskatoon)',
            'publisher': 'Overture Maps Foundation',
            'source_url': 'https://overturemaps.org',
            'license': 'CDLA-Permissive-2.0',
            'commercial_reuse': True,
            'redistribution': True,
            'attribution': '© Overture Maps Foundation contributors',
            'records_imported': len(ovtr_places),
            'last_sync': utc_now_iso()
        },
        {
            'source_id': 'openstreetmap',
            'dataset_name': 'OpenStreetMap Saskatchewan Extract',
            'publisher': 'OpenStreetMap Community & Geofabrik',
            'source_url': 'https://download.geofabrik.de/north-america/canada/saskatchewan.html',
            'license': 'ODbL 1.0',
            'commercial_reuse': True,
            'redistribution': True,
            'attribution': '© OpenStreetMap contributors',
            'records_imported': len(osm_places) if os.path.exists(osm_file) else 0,
            'last_sync': utc_now_iso()
        },
        {
            'source_id': 'city_of_saskatoon',
            'dataset_name': 'Saskatoon Transit Stops & BRT Network',
            'publisher': 'City of Saskatoon',
            'source_url': 'https://data-saskatoon.opendata.arcgis.com',
            'license': 'Open Government Licence - City of Saskatoon',
            'commercial_reuse': True,
            'redistribution': True,
            'attribution': 'Contains information licensed under the Open Government Licence – City of Saskatoon.',
            'records_imported': len(transit_places),
            'last_sync': utc_now_iso()
        },
        {
            'source_id': 'wikidata',
            'dataset_name': 'Wikidata Entities (Saskatoon)',
            'publisher': 'Wikimedia Foundation / Wikidata Contributors',
            'source_url': 'https://www.wikidata.org',
            'license': 'CC0 1.0 Universal Public Domain',
            'commercial_reuse': True,
            'redistribution': True,
            'attribution': 'Data from Wikidata under Creative Commons CC0 License.',
            'records_imported': len(wiki_places),
            'last_sync': utc_now_iso()
        }
    ]
    with open(os.path.join(PROCESSED_DIR, 'source_registry.json'), 'w', encoding='utf-8') as f:
        json.dump(registry, f, indent=2)

    # Coverage statistics breakdown
    cat_counts = {}
    src_counts = {}
    for p in master_places:
        cat = p.get('category', 'other')
        cat_counts[cat] = cat_counts.get(cat, 0) + 1
        src = p.get('source', 'unknown')
        src_counts[src] = src_counts.get(src, 0) + 1

    coverage_report = {
        'total_places': len(master_places),
        'duplicates_merged': duplicates_count,
        'by_category': cat_counts,
        'by_source': src_counts,
        'sources_registry': registry,
        'last_updated': utc_now_iso()
    }
    with open(os.path.join(PROCESSED_DIR, 'coverage_report.json'), 'w', encoding='utf-8') as f:
        json.dump(coverage_report, f, indent=2)

    print("\n==========================================================")
    print(f"Aggregation Finished! Total Saskatoon Master Places: {len(master_places)}")
    print(f"Duplicates Merged: {duplicates_count}")
    print("Category Breakdown:", cat_counts)
    print("Source Breakdown:", src_counts)
    print("==========================================================")

if __name__ == '__main__':
    main()
