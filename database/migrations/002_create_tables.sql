-- SaskMap Database Schema for Saskatoon, SK

CREATE TABLE IF NOT EXISTS data_sources (
    id VARCHAR(64) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    publisher VARCHAR(255) NOT NULL,
    source_url TEXT NOT NULL,
    license VARCHAR(255) NOT NULL,
    download_date TIMESTAMPTZ NOT NULL,
    last_update TIMESTAMPTZ NOT NULL,
    feature_count INT DEFAULT 0
);

CREATE TABLE IF NOT EXISTS import_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    started_at TIMESTAMPTZ NOT NULL,
    completed_at TIMESTAMPTZ,
    status VARCHAR(32) NOT NULL,
    area VARCHAR(255) NOT NULL,
    report JSONB
);

CREATE TABLE IF NOT EXISTS places (
    id VARCHAR(64) PRIMARY KEY,
    osm_id BIGINT,
    name VARCHAR(255) NOT NULL,
    category VARCHAR(64) NOT NULL,
    subcategory VARCHAR(64),
    geom GEOMETRY(Point, 4326) NOT NULL,
    address TEXT,
    phone VARCHAR(64),
    website TEXT,
    opening_hours TEXT,
    description TEXT,
    wheelchair VARCHAR(32),
    source VARCHAR(64) NOT NULL,
    last_updated TIMESTAMPTZ NOT NULL,
    tags JSONB
);

CREATE TABLE IF NOT EXISTS buildings (
    id VARCHAR(64) PRIMARY KEY,
    osm_id BIGINT,
    name VARCHAR(255),
    building_type VARCHAR(64) NOT NULL,
    height DOUBLE PRECISION,
    levels INT,
    min_height DOUBLE PRECISION DEFAULT 0.0,
    min_level INT DEFAULT 0,
    geom GEOMETRY(Polygon, 4326) NOT NULL,
    address TEXT,
    source VARCHAR(64) NOT NULL
);

CREATE TABLE IF NOT EXISTS roads (
    id VARCHAR(64) PRIMARY KEY,
    osm_id BIGINT,
    name VARCHAR(255),
    highway_type VARCHAR(64) NOT NULL,
    oneway BOOLEAN DEFAULT false,
    maxspeed INT,
    surface VARCHAR(64),
    lanes INT,
    geom GEOMETRY(LineString, 4326) NOT NULL,
    length_meters DOUBLE PRECISION NOT NULL,
    source VARCHAR(64) NOT NULL
);

CREATE TABLE IF NOT EXISTS parks (
    id VARCHAR(64) PRIMARY KEY,
    osm_id BIGINT,
    name VARCHAR(255),
    leisure_type VARCHAR(64) NOT NULL,
    geom GEOMETRY(Polygon, 4326) NOT NULL,
    area_sqm DOUBLE PRECISION,
    source VARCHAR(64) NOT NULL
);

CREATE TABLE IF NOT EXISTS transit_stops (
    id VARCHAR(64) PRIMARY KEY,
    osm_id BIGINT,
    name VARCHAR(255) NOT NULL,
    stop_type VARCHAR(32) NOT NULL,
    operator VARCHAR(128),
    geom GEOMETRY(Point, 4326) NOT NULL,
    wheelchair VARCHAR(32),
    ref_code VARCHAR(32),
    source VARCHAR(64) NOT NULL
);

CREATE TABLE IF NOT EXISTS transit_routes (
    id VARCHAR(64) PRIMARY KEY,
    osm_id BIGINT,
    name VARCHAR(255) NOT NULL,
    route_type VARCHAR(32) NOT NULL,
    ref_code VARCHAR(32),
    operator VARCHAR(128),
    from_terminal VARCHAR(255),
    to_terminal VARCHAR(255)
);

