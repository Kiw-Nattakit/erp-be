# Central API - Backend

Rust backend with DDD architecture, PostgreSQL database.

## Quick Start

```bash
# Start backend + database
docker compose up -d --build

# Check logs
docker compose logs -f api

# Stop
docker compose down
```

## Services

| Service | URL | Description |
|---------|-----|-------------|
| API | http://localhost:8080 | REST API |
| Health | http://localhost:8080/health | Health check |
| PostgreSQL | localhost:5433 | Database |

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| DATABASE_URL | postgres://postgres:postgres@postgres:5432/central_api | Database connection |
| SERVER_PORT | 8080 | Server port |
| RUST_LOG | info | Log level |

## API Endpoints

### Authentication
```
POST /api/auth/login
Body: {"username": "admin", "password": "admin123"}
```

### Modules
- `GET/POST /api/modules/inventory`
- `GET/POST /api/modules/job-orders`
- `GET/POST /api/modules/data-centers`
- `GET/POST /api/modules/hrm`

### Reports (Read-only)
- `GET /api/reports/system-overview`
- `GET /api/reports/inventory`
- `GET /api/reports/job-orders`
- `GET /api/reports/data-centers`
- `GET /api/reports/hrm`

## Demo Credentials

`admin/admin123` is created by the `m20240104_000002_seed_bootstrap_admin`
migration on a **empty** `users` table (override with `BOOTSTRAP_ADMIN_USERNAME` /
`BOOTSTRAP_ADMIN_PASSWORD`), so a freshly migrated database can log in without
any seed. Change that password on a real deployment.

The other accounts come from `scripts/seed_demo.sql`:

| Username | Password | Role |
|----------|----------|------|
| admin | admin123 | admin |
| inv_mgr | inv123 | manager |
| hrm_mgr | hrm123 | manager |
| readonly | read123 | readonly |

## Development

```bash
# Run locally (requires PostgreSQL)
export DATABASE_URL=postgres://postgres:postgres@localhost:5433/central_api
cargo run
```
