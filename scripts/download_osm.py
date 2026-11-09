"""
SaskMap OSM Regional Data Downloader
Downloads OpenStreetMap regional extract (Saskatchewan) from Geofabrik.
"""

import os
import sys
import urllib.request
import hashlib
import time

URL = "https://download.geofabrik.de/north-america/canada/saskatchewan-latest.osm.pbf"
MD5_URL = "https://download.geofabrik.de/north-america/canada/saskatchewan-latest.osm.pbf.md5"
DEST_DIR = os.path.join(os.path.dirname(__file__), "..", "map-data", "downloads")
DEST_FILE = os.path.join(DEST_DIR, "saskatchewan-latest.osm.pbf")
MD5_FILE = os.path.join(DEST_DIR, "saskatchewan-latest.osm.pbf.md5")

def download_file(url, dest_path):
    print(f"Downloading {url} -> {dest_path}")
    os.makedirs(os.path.dirname(dest_path), exist_ok=True)
    req = urllib.request.Request(url, headers={"User-Agent": "SaskMap/1.0 (saskatoon-gis)"})
    
    start_time = time.time()
    with urllib.request.urlopen(req) as response, open(dest_path, "wb") as out_file:
        total_size = int(response.headers.get("Content-Length", 0))
        downloaded = 0
        chunk_size = 1024 * 512 # 512 KB
        
        while True:
            chunk = response.read(chunk_size)
            if not chunk:
                break
            out_file.write(chunk)
            downloaded += len(chunk)
            
            elapsed = time.time() - start_time
            speed = (downloaded / 1024 / 1024) / max(elapsed, 0.1)
            percent = (downloaded / total_size * 100) if total_size > 0 else 0
            sys.stdout.write(f"\rDownloaded {downloaded / 1024 / 1024:.1f} MB / {total_size / 1024 / 1024:.1f} MB ({percent:.1f}%) at {speed:.2f} MB/s")
            sys.stdout.flush()
    print("\nDownload complete.")

def verify_md5():
    if not os.path.exists(DEST_FILE) or not os.path.exists(MD5_FILE):
        return False
    with open(MD5_FILE, "r") as f:
        expected = f.read().split()[0].strip()
    hasher = hashlib.md5()
    with open(DEST_FILE, "rb") as f:
        while chunk := f.read(1024 * 1024):
            hasher.update(chunk)
    actual = hasher.hexdigest()
    print(f"MD5 Check: expected={expected}, actual={actual}")
    return expected.lower() == actual.lower()

if __name__ == "__main__":
    download_file(MD5_URL, MD5_FILE)
    if os.path.exists(DEST_FILE):
        print("PBF file already exists. Checking hash...")
        if verify_md5():
            print("File verified successfully!")
            sys.exit(0)
        else:
            print("MD5 mismatch or corrupted, redownloading...")
    download_file(URL, DEST_FILE)
    if verify_md5():
        print("PBF file verified successfully against MD5 checksum.")
    else:
        print("Warning: MD5 verification failed or could not be completed.")

