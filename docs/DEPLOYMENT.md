# Production Deployment Guide

## Docker Compose Quickstart

### 1. Core Stack (Immediate Startup)

Starts Nginx Gateway, Web Frontend, Rust API, PostGIS, Martin Vector Tile Server, and Redis:
```bash
docker compose up -d
```

### 2. Full Stack (Including Nominatim and Valhalla)

```bash
docker compose --profile all up -d
```

### 3. Verification

```bash
# Verify health
curl -f http://localhost/health
curl -f http://localhost/api/v1/health

# Open web frontend in browser
open http://localhost/
```

## Running Natively (Without Docker)

### 1. Build and Run Backend API
```bash
cargo run --release -p saskmap-api
```
The API server starts on `http://localhost:8080`.

### 2. Run Web Frontend
```bash
cd apps/web
npm install
npm run dev
```
The frontend starts on `http://localhost:5173` with proxying to `http://localhost:8080`.

