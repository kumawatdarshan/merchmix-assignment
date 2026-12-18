# Todo App

Rust (Axum + SQLite) backend in `backend/`, React (Vite + TanStack Router) frontend in `frontend/`.

## 1. Start the backend

```bash
cd backend
direnv allow          # or: nix develop    (enter the dev shell)
cargo run             # serves the API on http://127.0.0.1:3000
```

Optional(requires nix flake setup):

- Redis for the auth cache (the API falls back to SQLite if it is unavailable):
  ```bash
  process-compose up   # starts Redis on 127.0.0.1:6379 from the dev shell
  ```
- Seed the demo users:
  ```bash
  curl -X POST http://127.0.0.1:3000/seed/users
  ```

Swagger UI is at <http://127.0.0.1:3000/api-docs>.

The API reads these environment variables (all optional):

| Variable       | Default                    |
| -------------- | -------------------------- |
| `ADDR`         | `127.0.0.1:3000`            |
| `DATABASE_URL` | `sqlite://todo.db`         |
| `JWT_SECRET`   | `dev-secret-change-me`     |
| `REDIS_URL`    | `redis://127.0.0.1:6379`    |

## 2. Start the frontend

In a second terminal:

```bash
cd frontend
pnpm install
pnpm dev              # Vite dev server on http://localhost:5173
```

## 3. How they connect

In development nothing needs to be configured. The frontend calls `/api/*` on
its own origin, and the Vite dev proxy (`frontend/vite.config.ts`) forwards
those requests to the backend at `http://localhost:3000`, so no CORS setup is
needed. Just keep the backend on port 3000 and open
<http://localhost:5173>.

If you need to override the defaults, copy `frontend/.env.example` to
`frontend/.env`:

- `VITE_PROXY_TARGET` – where the dev proxy forwards `/api` (default
  `http://localhost:3000`).
- `VITE_API_URL` – backend base URL that bypasses the proxy (used for
  production builds).
