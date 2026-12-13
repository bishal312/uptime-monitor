# Uptime Monitor

A self-hosted uptime monitoring service written in **Rust**, with **PostgreSQL** for storage and a ready-to-run **Prometheus + Grafana** stack for metrics and dashboards.

<!-- Add a screenshot of your Grafana dashboard here -->
<!-- ![Dashboard](docs/dashboard.png) -->

## Features

- Periodic health checks against your configured targets
- Check results stored in PostgreSQL
- Prometheus metrics exposed by the backend (telemetry)
- Pre-provisioned Grafana dashboard ("Pulse"), no manual setup
- One-command local environment with Docker Compose
- Demo target (`traefik/whoami`) included so you can see it working immediately

## Tech Stack

| Layer          | Technology                     |
| -------------- | ------------------------------ |
| Backend        | Rust                           |
| Database       | PostgreSQL 17                  |
| Metrics        | Prometheus v3.5                |
| Dashboards     | Grafana 12.1                   |
| Orchestration  | Docker Compose                 |

## Project Structure

```
uptime-monitor/
├── backend/
│   ├── migrations/        # SQL migrations
│   └── src/
│       ├── main.rs        # Entry point
│       ├── checker.rs     # Uptime check logic
│       ├── routes.rs      # HTTP routes
│       ├── state.rs       # Shared app state
│       ├── telemetry.rs   # Metrics / tracing
│       └── error.rs       # Error types
├── monitoring/
│   ├── prometheus.yml     # Prometheus scrape config
│   └── grafana/
│       ├── dashboards/    # Dashboard JSON (pulse.json)
│       └── provisioning/  # Auto-loaded datasources and dashboard providers
├── shared/                # Shared code
├── docker-compose.yml
├── db.sql
└── Cargo.toml
```

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (stable)
- [Docker](https://www.docker.com/) with Docker Compose

### 1. Clone the repo

```bash
git clone https://github.com/bishal312/uptime-monitor.git
cd uptime-monitor
```

### 2. Configure environment

Create a `.env` file in the project root:

```env
DATABASE_URL=postgres://<user>:<password>@localhost:5432/uptime-monitor
```

Use the same credentials you set in `docker-compose.yml` for the `db` service.

### 3. Start the infrastructure

```bash
docker compose up -d
```

This starts:

| Service    | URL                    | Purpose                        |
| ---------- | ---------------------- | ------------------------------ |
| PostgreSQL | `localhost:5432`       | Database                       |
| Demo app   | http://localhost:8080  | Sample target to monitor       |
| Prometheus | http://localhost:9090  | Metrics collection             |
| Grafana    | http://localhost:3001  | Dashboards (no login required) |

### 4. Run the backend

```bash
cargo run -p backend
```

> Adjust the package name if your `backend/Cargo.toml` uses a different one.

Prometheus reaches the backend on the host through `host.docker.internal`, so keep the backend running on the host while Compose is up.

## Monitoring

Grafana opens straight to the **Pulse** dashboard, which is loaded automatically from `monitoring/grafana/dashboards/pulse.json`. The Prometheus datasource is provisioned from `monitoring/grafana/provisioning/datasources/`.

> Anonymous admin access is enabled in Grafana for local convenience. **Turn this off before exposing the stack to a network.**

## Useful Commands

```bash
docker compose config      # Validate the compose file
docker compose logs -f     # Follow logs
docker compose down        # Stop the stack
docker compose down -v     # Stop and delete volumes (wipes the database)
```

## Roadmap

- [ ] Desktop app with Tauri
- [ ] Alerting (email / webhook)
- [ ] Status page

## Contributing

Issues and pull requests are welcome.

## License

MIT

---

Built by [Bishal](https://github.com/bishal312).
