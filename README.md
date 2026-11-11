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
- `GET/POST /api/modules/data-centers`
- `GET/POST /api/modules/hrm`

### Service Job Order v2 (Group → Vessel → Project → Job)
ดู `docs/LEGACY_SUPPORT_PROCESS.md` §9–11 (design) และ `openapi.yaml` (สัญญาจริง)
```
GET  /api/v1/report-templates
GET  /api/v1/groups | POST                     GET/POST /api/v1/groups/:id/vessels
GET  /api/v1/vessels/:id                       GET/POST /api/v1/vessels/:id/projects
GET  /api/v1/vessels/:id/job-orders | POST     GET/POST /api/v1/vessels/:id/suspensions
GET  /api/v1/job-orders (process board) · /stats · /tree (working tree) · /calendar
GET  /api/v1/job-orders/:id                    POST /api/v1/job-orders/:id/{submit,verify,approve,complete,cancel,return,convert}
PUT  /api/v1/job-orders/:id/schedule           POST /api/v1/job-orders/:id/waivers
GET/POST /api/v1/job-orders/:id/attachments    GET/DELETE /api/v1/job-orders/:id/attachments/:aid
GET/PUT  /api/v1/job-orders/:id/report         POST /api/v1/job-orders/:id/report/submit
GET/POST /api/v1/job-orders/:id/materials      POST /api/v1/job-orders/:id/materials/returns
```

### Reports (Read-only)
- `GET /api/reports/system-overview`
- `GET /api/reports/inventory`
- `GET /api/reports/job-orders`
- `GET /api/reports/data-centers`
- `GET /api/reports/hrm`

## Demo Credentials

Accounts come from `scripts/seed_demo.sql` (no migration seeds a user - an empty
`users` table means nobody can log in until the seed or a manual `INSERT` runs):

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
