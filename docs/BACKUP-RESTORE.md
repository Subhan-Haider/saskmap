# Database Backup and Disaster Recovery

## PostgreSQL / PostGIS Backup

```bash
# Create timestamped compressed dump of PostGIS database
docker exec -t saskmap-postgis pg_dump -U saskmap -Fc saskmap > backup_saskmap_$(date +%Y%m%d_%H%M%S).dump
```

## Restore Procedure

```bash
# Drop and recreate empty database
docker exec -i saskmap-postgis psql -U saskmap -c "DROP DATABASE IF EXISTS saskmap;"
docker exec -i saskmap-postgis psql -U saskmap -c "CREATE DATABASE saskmap;"

# Restore from dump
docker exec -i saskmap-postgis pg_restore -U saskmap -d saskmap < backup_saskmap_latest.dump
```

## Preserving Processed GeoJSON & PBF Assets

The `map-data/processed` directory contains self-contained datasets. Back up this directory to secondary storage or object storage:
```bash
tar -czvf saskmap_processed_$(date +%Y%m%d).tar.gz map-data/processed/
```

