# uni-coat-of-arms

A small REST API written in Rust, packaged with Docker and wired into a full observability stack (Prometheus, Grafana, Graylog and Zabbix). It was built as a university project (RTU MIREA, group ИКБО-10-23) and serves two purposes:

- a CRUD service for **users**, **items** and **categories** backed by PostgreSQL;
- a hands-on playground for **metrics, centralized logging and monitoring** of a containerized service;
- a sandbox for **load testing** the API with [Goose](https://github.com/tag1consulting/goose).

The service also serves the MIREA coat of arms as a static image.

## Tech stack

| Area | Technology |
| --- | --- |
| Language | Rust (edition 2024) |
| Web framework | [Axum](https://github.com/tokio-rs/axum) 0.7 on Tokio |
| Database | PostgreSQL 16 via [SQLx](https://github.com/launchbadge/sqlx) 0.7 |
| Metrics | `axum-prometheus`, scraped by Prometheus, visualized in Grafana |
| Logging | `tracing` + `tracing-gelf`, shipped to Graylog over GELF/UDP |
| Monitoring | Zabbix (server, web UI, agent) |
| Load testing | [Goose](https://github.com/tag1consulting/goose) 0.19 (separate `loadtest` crate) |
| Packaging | Multi-stage Dockerfile (Alpine/musl build, `scratch` runtime), Docker Compose |

## Architecture

![Architecture diagram](/images/architecture.png)

All services share one Docker network (`monitoring_net`) and reach each other by service name.

## Getting started

### Prerequisites

- Docker and Docker Compose
- About 4 GB of free RAM (Graylog, Elasticsearch and Zabbix are heavy)

### Run everything

```bash
git clone https://github.com/DucZuyVuTM/uni-coat-of-arms
cd uni-coat-of-arms
docker compose up -d --build
```

The first build downloads the Rust toolchain image and the coat-of-arms picture from `mirea.ru`, so it takes a few minutes. When the app is ready it prints a startup message and listens on **http://localhost:8000**.

The app creates its tables automatically on startup, so no manual migration is needed.

> **Run it through Docker Compose.** The Graylog address (`graylog:12201`), the Graylog API URL and the database host are written for the Compose network. Running the binary directly on your machine with `cargo run` will not work unless those hosts are resolvable.

### Quick check

```bash
curl http://localhost:8000/users
# []
```

## Services and ports

| Service | URL | Notes |
| --- | --- | --- |
| Rust app | http://localhost:8000 | Container port 8080 |
| Adminer | http://localhost:8080 | DB UI. System: PostgreSQL, server: `postgres`, user/password/db: `user` / `password` / `db` |
| Prometheus | http://localhost:9090 | Scrapes `app:8080/metrics` every second |
| Grafana | http://localhost:3000 | Login `admin` / `admin` |
| Graylog | http://localhost:9000 | Login `admin` / `admin` |
| Zabbix web | http://localhost:8081 | Default login `Admin` / `zabbix` |
| PostgreSQL | localhost:5432 | `user` / `password`, database `db` |

> The credentials above are development defaults from `docker-compose.yml`. Change them before exposing anything beyond your own machine.

## API reference

Request and response bodies are JSON. IDs are integers.

### Users: `/users`

| Method | Path | Body | Success | Errors |
| --- | --- | --- | --- | --- |
| POST | `/users` | `{"username": "...", "email": "..."}` | 200 + user | 409 if username or email already exists |
| GET | `/users` | | 200 + list | |
| GET | `/users/{id}` | | 200 + user | 404 |
| PUT | `/users/{id}` | `{"username": "...", "email": "..."}` | 200 + user | |
| DELETE | `/users/{id}` | | 204 | 404 |

### Categories: `/categories`

| Method | Path | Body | Success | Errors |
| --- | --- | --- | --- | --- |
| POST | `/categories` | `{"name": "...", "description": "..."}` (`description` optional) | 200 + category | 409 if name already exists |
| GET | `/categories` | | 200 + list | |
| GET | `/categories/{id}` | | 200 + category | 404 |
| PUT | `/categories/{id}` | `{"name": "...", "description": "..."}` | 200 + category | |
| DELETE | `/categories/{id}` | | 204 | 404 |

### Items: `/items`

| Method | Path | Body | Success | Errors |
| --- | --- | --- | --- | --- |
| POST | `/items` | `{"user_id": 1, "name": "...", "description": "..."}` (`user_id`, `description` optional) | 200 + item | |
| GET | `/items` | | 200 + list | |
| GET | `/items/{id}` | | 200 + item | 404 |
| PUT | `/items/{id}` | `{"name": "...", "description": "..."}` (`user_id` is not changed) | 200 + item | |
| DELETE | `/items/{id}` | | 204 | 404 |
| POST | `/items/{item_id}/categories/{category_id}` | | 201 | 404 if item or category does not exist, 409 if already assigned |
| GET | `/items/{item_id}/categories` | | 200 + list of categories | |

### Other endpoints

| Method | Path | Description |
| --- | --- | --- |
| GET | `/` | Returns welcoming sentence, proves that the backend is still working |
| GET | `/metrics` | Prometheus metrics (request counts, latencies, and so on) |
| GET | `/logs/export` | Downloads the logs stored in Graylog as `graylog_logs.csv` |
| GET | `/mirea-gerb` | The static coat-of-arms image |

### Example session

```bash
# Create a user, a category and an item
curl -X POST localhost:8000/users \
  -H 'Content-Type: application/json' \
  -d '{"username": "duc", "email": "duc@example.com"}'

curl -X POST localhost:8000/categories \
  -H 'Content-Type: application/json' \
  -d '{"name": "Books", "description": "Printed and digital books"}'

curl -X POST localhost:8000/items \
  -H 'Content-Type: application/json' \
  -d '{"user_id": 1, "name": "The Rust Book"}'

# Assign the category to the item and read it back
curl -X POST localhost:8000/items/1/categories/1
curl localhost:8000/items/1/categories
```

On Windows PowerShell, `curl` is an alias for another command. Use `curl.exe` and escape the quotes in JSON, or run the examples in Git Bash.

## Data model

![Data model diagram](/images/data-model.png)

| Table | Columns |
| --- | --- |
| `users` | `id`, `username` (unique), `email` (unique), `created_at` |
| `categories` | `id`, `name` (unique, up to 100 chars), `description` (nullable), `created_at` |
| `items` | `id`, `user_id` (nullable, FK to `users`, `ON DELETE CASCADE`), `name`, `description` (nullable), `created_at` |
| `item_categories` | `item_id` (FK), `category_id` (FK), primary key on both; links items and categories many-to-many |

Deleting a user also deletes their items, and deleting an item or category removes its links.

## Monitoring and logging setup

The Compose file starts every tool, but a few steps are done once in each web UI.

### Prometheus and Grafana

1. Open Prometheus at http://localhost:9090 and check **Status > Targets**. The `rust_app` target should be `UP`.
2. In Grafana, add a data source: **Connections > Data sources > Prometheus**, URL `http://prometheus:9090`.
3. Build a dashboard on the metrics exposed at `/metrics`.

### Graylog

1. Open http://localhost:9000 and log in.
2. Go to **System > Inputs**, launch a **GELF UDP** input and bind it to port `12201`.
3. Restart or send a request to the app. Its logs appear under **Search**.
4. `GET /logs/export` then returns these logs as a CSV file. The endpoint authenticates to the Graylog API as `admin` / `admin`.

### Zabbix

1. Open http://localhost:8081 and log in.
2. Add a host for the agent: **Data collection > Hosts > Create host**, host name `zabbix-agent`, agent interface DNS name `zabbix-agent`, port `10050`.

## Load testing

The `loadtest/` directory is a separate Rust crate built on [Goose](https://github.com/tag1consulting/goose), a load-testing framework for Rust (similar in spirit to Locust for Python). Test scenarios are plain Rust code that compiles into a standalone load-testing binary. It is not part of the application image.

Start the application first, then run the test from the `loadtest` directory:

```bash
docker compose up -d --build
cd loadtest
cargo run --release -- --host http://localhost:8000 -u 10 -r 2 -t 30s --report-file report.html
```

| Flag | Meaning |
| --- | --- |
| `--host` | Base URL of the service under test |
| `-u` | Number of simulated users |
| `-r` | How many users are started per second |
| `-t` | How long the test runs, for example `30s` or `5m` |
| `--report-file` | Writes an HTML report (`loadtest/report.html`, ignored by Git) |

Always use `--release` for real runs: a debug build is slow and skews the results. Run `cargo run --release -- --help` to see every option.

The current scenario, `LoadtestTransactions`, is a minimal starting point: a single transaction (`loadtest_index`) that sends `GET /`. Extend `loadtest/src/main.rs` with transactions for the real endpoints, such as `/users`, `/items` and `/categories`, to get meaningful numbers. While a test runs, watch the request metrics in Prometheus and Grafana to see how the service behaves under load.

## Project structure

```txt
.
├── Cargo.toml              # Dependencies
├── Dockerfile              # Multi-stage build: Alpine builder -> scratch runtime
├── docker-compose.yml      # App + PostgreSQL + Adminer + Prometheus + Grafana + Graylog + Zabbix
├── prometheus.yml          # Scrape configuration (1 s interval)
├── README.md
├── images/                 # Architecture and data model diagrams
├── loadtest/               # Goose load tests (separate crate)
│   ├── Cargo.toml
│   └── src/main.rs         # Scenarios and transactions
└── src/
    ├── main.rs             # Startup: Graylog logger, DB pool, router, server on :8080
    ├── state.rs            # Shared application state (DB pool)
    ├── routes/             # URL -> handler mapping, one module per resource
    ├── handlers/           # HTTP layer: parsing, status codes
    ├── models/             # Data structures (rows and request bodies)
    └── db/
        ├── mod.rs          # Table creation at startup
        └── queries/        # SQL queries, one module per resource
```

## Docker image notes

- The build stage compiles a static musl binary and downloads the coat-of-arms picture.
- The runtime stage is `scratch`: it contains only the binary and the `static/` folder, and it runs as a non-root user (`1000:1000`).
- The image exposes port 8080 and reads `DATABASE_URL` from the environment (set in `docker-compose.yml`).

## Known limitations

- `PUT` on an ID that does not exist returns `500` instead of `404`.
- `POST /items` with an unknown `user_id` returns `500` instead of a clear client error.
- Hosts, ports and credentials for Graylog are hard-coded, so the app is meant to run inside the Compose network.
- There is no authentication on the API.

## Author

Vu Duc Zuy – [DucZuyVuTM](https://github.com/DucZuyVuTM), group ИКБО-10-23, RTU MIREA
