# Tiny Tracker

An action item tracker for small teams that work with outside vendors. Staff
track the work each vendor owes, keep a risk register about each vendor's
hardware, and give vendor contacts a read-only portal onto their own open
items.

It is full-stack Rust and ships as one binary: an Axum API server with the
Yew/WASM single-page app embedded in it, backed by PostgreSQL.

## What it does

- **Action items per vendor**, with IDs like `AD-001`. Each has a description,
  category, priority, notes, and a status that is derived from a full history
  of status changes.
- **Risk register.** Programme-wide risks (`RISK-034`) with severity,
  likelihood, a computed score and level, trend, notes and change history.
  Risks link many-to-many to the action items that retire them. Staff only.
- **Vendor portal.** A vendor contact signs in with an emailed magic link and
  sees that vendor's open items, including each item's description, notes and
  status history. Read-only. Anything written on an open item is visible to
  that vendor; risks never are.
- **Staff sign-in with Google OAuth**, optionally limited to allowed email
  domains. Deleting is restricted to an admin allowlist and is a soft delete.
- **API tokens and a CLI** (`action-tracker-cli`) for scripts and agents, using
  the same HTTP API and rules as the web UI.

## Layout

```
backend/      Axum server and API (binary: action-tracker)
frontend/     Yew SPA, compiled to WASM with Trunk
shared/       API types used by the backend, frontend and CLI
cli/          action-tracker-cli: HTTP client, plus direct-DB admin commands
migrations/   Diesel SQL migrations
Dockerfile    Multi-stage build to a slim runtime image
```

## Running locally

You need Rust, Docker, [Trunk](https://trunkrs.dev), the `wasm32-unknown-unknown`
target, and `diesel_cli` built with the `postgres` feature.

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
cargo install diesel_cli --no-default-features --features postgres

./dev.sh start              # local Postgres, .env from .env.example, migrations, dev user and vendor
cargo run -p backend        # API on http://localhost:8080
cd frontend && trunk serve  # SPA with hot reload, proxying the API
./dev.sh stop
```

With `DEV_MODE=true` (the default in `.env.example`) sign-in is bypassed and
you act as a local dev user with admin rights. Mail goes to the log instead of
being sent.

## Checks

CI runs these on every pull request, plus a Docker build:

```bash
cargo fmt --all -- --check
mkdir -p frontend/dist   # the backend embeds this directory, so it must exist
cargo clippy -p backend -p shared -p cli --all-targets -- -D warnings
cargo clippy -p frontend --target wasm32-unknown-unknown -- -D warnings
cargo test -p backend -p shared -p cli
```

## Using the CLI

```bash
export TRACKER_URL=https://tracker.example.org
export TRACKER_TOKEN_FILE=/run/secrets/agent-token

action-tracker-cli whoami
action-tracker-cli items list --vendor NEU --status "In Progress" --json
action-tracker-cli items create --vendor NEU --title "Re-run TVAC" --category Thermal --priority high
action-tracker-cli items status NEU-012 in_progress --comment "Started"
action-tracker-cli risks update RISK-034 --likelihood 2 --trend improving --comment "Bench test passed"
```

Tokens are `email=secret` pairs set on the server in `API_TOKENS` or
`API_TOKENS_FILE`. Admin commands such as `create-user`, `restore-item` and
`import-risks-csv` talk to `DATABASE_URL` directly.

## Deploying

Merging to `main` builds the image and pushes it to
`ghcr.io/cosmicfrontierlabs/tiny-tracker`. The container runs pending
migrations and then serves the app on port 8080. How the image is run
(compose file, reverse proxy, secrets, updates) lives outside this repository.

The minimum production configuration is `DATABASE_URL`, `PUBLIC_URL`, a JWT
secret (`JWT_SECRET` or `JWT_SECRET_FILE`), `GOOGLE_CLIENT_ID`,
`GOOGLE_CLIENT_SECRET`, and `MAIL_FROM` with a working mail backend. Startup
fails if the mail configuration is incomplete. After changing mail settings,
send a test email from the staff UI: a container that starts is not proof that
mail is delivered.

## Further reading

[`AGENTS.md`](AGENTS.md) (the same file as `.claude/CLAUDE.md`) is the detailed
reference: every environment variable and API route, the auth and vendor
portal design, soft-delete rules, the risk register, and the reasons behind
them. [`CHANGELOG.md`](CHANGELOG.md) lists notable changes, including anything that
needs a deployment change.
