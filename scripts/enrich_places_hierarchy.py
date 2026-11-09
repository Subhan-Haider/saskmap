import json
import os

def enrich_hierarchy():
    geojson_path = 'map-data/processed/places.geojson'
    if not os.path.exists(geojson_path):
        print("places.geojson not found!")
        return

    with open(geojson_path, 'r', encoding='utf-8') as f:
        data = json.load(f)

    # 1. Iconic Saskatoon Landmarks (Rank 1 - visible at city overview zoom 12.8+)
    rank1_keywords = [
        'university of saskatchewan', 'saskatchewan polytechnic', 'midtown', 'remai modern',
        'royal university hospital', "st. paul's hospital", 'saskatoon city hospital',
        'jim pattison', 'sasktel centre', 'western development museum', 'forestry farm',
        'diefenbaker', 'tcu place', 'the centre', 'lawson heights mall', 'confederation mall',
        'market mall', 'airport', 'merlis belsher', 'nutrien playland', 'broadway theatre',
        'roxy theatre', 'delta bessborough', 'shaw centre', 'city hall', 'frances morrison'
    ]

    # 2. Key Anchor Destinations (Rank 2 - visible at neighborhood zoom 14.3+)
    rank2_brands = [
        'superstore', 'costco', 'walmart', 'sobeys', 'save-on-foods', 'co-op',
        'freshco', 'no frills', 'canadian tire', 'home depot', 'best buy',
        'rona', 'petro-canada', 'shell', 'esso', 'holiday inn', 'sandman',
        'sheraton', 'hilton', 'kinsmen park', 'meewasin', 'rotary park', 'victoria park'
    ]
    rank2_subcats = {
        'supermarket', 'grocery_store', 'shopping_mall', 'department_store',
        'hotel', 'library', 'cinema', 'museum'
    }

    consumer_subcats = {
        'restaurant', 'cafe', 'fast_food', 'fast_food_restaurant', 'pub', 'bar',
        'bakery', 'coffee_shop', 'pizza_restaurant', 'ice_cream', 'diner',
        'clothing_store', 'clothes', 'convenience', 'shoes', 'bookstore',
        'electronics', 'pharmacy', 'clinic', 'dentist', 'optometrist', 'hospital',
        'park', 'gym', 'fitness_centre', 'sports_centre', 'bank', 'post_office'
    }

    counts = {1: 0, 2: 0, 3: 0, 4: 0}

    for feat in data['features']:
        props = feat['properties']
        name = (props.get('name') or '').strip()
        name_lower = name.lower()
        subcat = (props.get('subcategory') or '').lower()
        cat = (props.get('category') or '').lower()

        # Google Maps Style Typography Colors
        if cat == 'amenity' or any(w in subcat for w in ['restaurant', 'cafe', 'fast_food', 'food', 'pub', 'bar', 'bakery', 'coffee', 'pizza']):
            label_color = '#9a3412' # Dark warm amber
            icon_emoji = '☕' if 'cafe' in subcat or 'coffee' in subcat else '🍽️'
        elif cat == 'shop' or any(w in subcat for w in ['supermarket', 'grocery', 'mall', 'store', 'shop', 'clothing', 'retail']):
            label_color = '#1e40af' # Dark blue
            icon_emoji = '🛍️'
        elif cat == 'healthcare' or any(w in subcat for w in ['hospital', 'pharmacy', 'clinic', 'dentist', 'doctor', 'medical']):
            label_color = '#991b1b' # Dark red
            icon_emoji = '🏥'
        elif cat == 'leisure' or any(w in subcat for w in ['park', 'gym', 'fitness', 'sport', 'recreation', 'playground']):
            label_color = '#166534' # Dark green
            icon_emoji = '🌳'
        elif cat == 'tourism' or any(w in subcat for w in ['hotel', 'motel', 'museum', 'theatre', 'attraction']):
            label_color = '#6b21a8' # Dark purple
            icon_emoji = '🏨'
        elif cat == 'transit' or subcat == 'bus_stop':
            label_color = '#0369a1' # Dark cyan
            icon_emoji = '🚏'
        else:
            label_color = '#334155' # Dark slate
            icon_emoji = '📍'

        # Assign Prominence Rank
        if any(k in name_lower for k in rank1_keywords) or subcat in ['university', 'airport']:
            rank = 1
        elif any(b in name_lower for b in rank2_brands) or subcat in rank2_subcats:
            rank = 2
        elif subcat in consumer_subcats or cat in ['amenity', 'shop', 'healthcare']:
            rank = 3
        else:
            rank = 4

        counts[rank] += 1
        props['rank'] = rank
        props['label_color'] = label_color
        props['icon_emoji'] = icon_emoji

    with open(geojson_path, 'w', encoding='utf-8') as f:
        json.dump(data, f)

    print("Hierarchy updated. Total places:", len(data['features']))
    print("Rank breakdown:", counts)

if __name__ == '__main__':
    enrich_hierarchy()
