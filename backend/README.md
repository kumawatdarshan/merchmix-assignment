# Task API

Axum + SQLite task API with role-based access, 2FA challenges, and JWT access
tokens.

## Run

```bash
cargo run
```

Environment variables:

| Variable | Default |
|---|---|
| `DATABASE_URL` | `sqlite://todo.db` |
| `JWT_SECRET` | `dev-secret-change-me` |
| `REDIS_URL` | `redis://127.0.0.1:6379` |
| `ADDR` | `127.0.0.1:3000` |

The schema is applied automatically on startup from `migrations/` using
`sqlx::migrate!`.

The browser frontend lives in the separate `../frontend` project. This
repository serves the API, Swagger UI at `/api-docs`, and no application UI.

## Seed users

```bash
curl -X POST http://127.0.0.1:3000/seed/users
```

| User | Email | Password | Role |
|---|---|---|---|
| Admin | `admin@example.com` | `Admin123!` | `admin` |
| James Bond | `jamesbond@example.com` | `Bond123!` | `staff` |

Passwords are hashed with Argon2id using a per-user random salt. The raw hash and
the salt are stored separately in `users.hashed_password` and `users.salt`; the
salt column is added by `migrations/0002_add_password_salt.sql`.

## Validation flow

1. `POST /seed/users`
2. `POST /auth/login` with a seeded email/password.
3. `GET /dev/email-logs/latest` to read the generated 2FA code.
4. `POST /auth/verify-2fa` with `challenge_id` and `code` to get a JWT.
5. Send `Authorization: Bearer <token>` to the task endpoints.
6. As Admin, `POST /tasks` five times.
7. As Admin, `POST /tasks/assign` with three of those task IDs.
8. As James Bond, `GET /tasks/view-my-tasks`.

## Endpoints

| Method | Path | Access |
|---|---|---|
| `POST` | `/seed/users` | Development |
| `POST` | `/auth/login` | Public |
| `POST` | `/auth/verify-2fa` | Public |
| `GET` | `/dev/email-logs/latest` | Development |
| `POST` | `/tasks` | Admin |
| `POST` | `/tasks/assign` | Admin |
| `GET` | `/tasks/view-my-tasks` | Authenticated |

`GET /tasks/view-my-tasks` returns:

```json
{
  "user": { "email": "jamesbond@example.com", "role": "staff" },
  "tasks": [],
  "summary": { "total_assigned_tasks": 0 },
  "cache": { "hit": false }
}
```

Authenticated users are cached in Redis under `auth:user:{email}` for 5
minutes, so the auth middleware does not hit SQLite on every request. The TTL
is deliberately short because cached users are not revalidated against the
database. `cache.hit` reports whether the current user came from the cache.
Redis is optional: if it is unreachable the API logs a warning and falls back
to querying SQLite.

## Module layout

```text
src/
  main.rs          bootstrap
  lib.rs           AppState and app builder
  db.rs            SQLite connection and schema
  models.rs        database and API models
  auth.rs          JWT, bearer middleware, Argon2 password hashing
  error.rs         JSON API errors
  routes/          route wiring
  controller/      request handlers and SQL queries
migrations/        SQLx database migrations
```
