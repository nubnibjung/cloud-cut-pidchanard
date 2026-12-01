# CloudCut (Snipline)

A collaborative video editor that runs in the browser. You upload media, arrange it on a
multi-track timeline with effects, transitions and text, and export an MP4 rendered by
ffmpeg on the server. Changes reach the other people in the project in real time over Pusher.

The app's interface is branded **Snipline**. CloudCut is the name of the repository.

![Snipline editor](docs/screenshots/06-inspector.png)

## Pages

The app has three screens: sign in, projects and the editor. Moving between them doesn't
change the URL, and opening a project replaces the project list with the editor.

### 1. Sign in and sign up

| Sign in | Sign up |
|---|---|
| ![Sign in](docs/screenshots/01-sign-in.png) | ![Sign up](docs/screenshots/02-sign-up.png) |

- **Sign in:** email and password. The session is kept in `localStorage`, and the token
  is refreshed shortly before it expires, so an active user stays signed in.
- **Sign up:** name, email and a password of at least 8 characters. Signing up with an
  email that is already registered shows a clear error.
- The app pings `/health` as soon as it loads. On a sleeping free-tier server, the screen
  shows the server waking up instead of failing.
- The sun/moon button in the top right switches between dark and light themes.

### 2. Projects

![Projects](docs/screenshots/03-projects.png)

This is the first screen after sign-in. It lists the projects in the selected workspace.

- **Workspaces (left):** switch workspace, or create one with `+`. Each workspace's menu
  has Pin to top, Rename and Delete. Only the owner can delete a workspace, and never the
  last one they have.
- **Project grid:** shows each project's thumbnail (captured when you open it in the
  editor), name and last update. Click a card
  to open it in the editor. The `⋮` menu has Pin to top, Rename and Delete.
- **Search (top):** filters projects by name. Press `/` to jump to it.
- **Account (top right):** your name, and sign out.

**New project** asks only for a name. The project is created in the current workspace:

![New project](docs/screenshots/04-new-project.png)

### 3. Editor

![Editor](docs/screenshots/05-editor.png)

| Area | What it does |
|------|--------------|
| **Top bar** | Back to projects, project name, Undo / Redo (`Ctrl+Z` / `Ctrl+Shift+Z`), theme, **Export** |
| **Assets (left)** | Upload video, audio or images, and filter them by type. Drag an asset onto a track to add a clip |
| **Preview (centre)** | Plays the timeline at the playhead, with play/pause, seek and volume. Drag a clip in the preview to move it, pull a corner to resize, or use the round handle to rotate |
| **Inspector (right)** | Edits the selected clip. It shows "No clip selected" until you pick one |
| **Timeline (bottom)** | Tracks (V = video, A = audio) with lock, mute and hide toggles, plus clips you can drag, trim at either edge and snap. The toolbar has split at playhead, delete, and zoom; **Add track** sits below the tracks |

**Selecting a clip** opens it in the Inspector:
- **Clip:** name, duration, in point and out point.
- **Transform:** Center, Fit, rotate ±90°, position, scale, rotation and opacity.
- **Effects:** add brightness, contrast, saturation or blur, adjust the value, reset it or
  remove it.

**Export** renders the whole timeline to MP4 on the server. A progress card shows how far
along the render is, and **Cancel** stops it. When the render finishes, the file downloads
automatically.

![Export in progress](docs/screenshots/07-export.png)

When several people have the same project open, timeline changes reach the others over
Pusher. This covers adding, moving and deleting clips, effects and transitions. Pusher has
to be configured for this to work.

## Tech Stack

| Part      | Stack |
|-----------|-------|
| Backend   | Rust, Axum 0.7, SQLx 0.8 (PostgreSQL), JWT, Argon2, tower-http |
| Jobs      | PostgreSQL job table, ffmpeg / ffprobe, running inside the backend process |
| Storage   | Cloudflare R2 (presigned uploads); falls back to local `uploads/` |
| Realtime  | Pusher (optional; disabled when keys are unset) |
| Frontend  | React 19, TypeScript, Vite, Tailwind CSS, Zustand, Vitest |
| Deploy    | Docker, Render Blueprint (`render.yaml`), Vercel (`vercel.json`) |

## Getting Started

You need:
- Rust 1.88+
- Node.js 20+
- Docker, for PostgreSQL
- ffmpeg and ffprobe, either on `PATH` or set through `FFMPEG_PATH` / `FFPROBE_PATH`

```bash
# 1. Database
docker compose up -d postgres

# 2. Backend on http://localhost:8080
#    Migrations run on start, and the job worker starts with it.
cargo run -p backend

# 3. Frontend on http://localhost:5173
cd frontend
npm install
npm run dev
```

Migrations seed a demo account you can sign in with: `alice@cloudcut.test` /
`password123` (or `bob@cloudcut.test`).

You don't need `sqlx-cli`. On its own, the backend also renders exports.

To run exports in their own **export service**, start it next to the backend and point
the backend at it. The frontend still uses only the backend URL.

```bash
cargo run -p export-service                                  # http://127.0.0.1:8081
EXPORT_SERVICE_URL=http://127.0.0.1:8081 cargo run -p backend
```

To run the whole stack in Docker, use `docker compose up --build`. It starts the backend
and the export service as separate containers.

### Tests

```bash
cargo test -p backend
cd frontend && npm test
```

## Environment

Every variable is listed in [`.env.example`](.env.example). The defaults work for local
development without any `.env` file.

| Variable | Default | Purpose |
|----------|---------|---------|
| `DATABASE_URL` | `postgres://cloudcut:cloudcut@localhost:5432/cloudcut` | PostgreSQL connection |
| `JWT_SECRET` | `dev-secret-change-me` | Signs access tokens. **Change this in production** |
| `API_ADDR` | `127.0.0.1:8080` | Address the backend listens on |
| `STORAGE_PUBLIC_BASE_URL` | `http://localhost:8080/uploads` | Public URL for locally stored files |
| `R2_ACCOUNT_ID`, `R2_BUCKET`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_PUBLIC_URL` | unset | Use Cloudflare R2. R2 is only used when all five are set |
| `PUSHER_APP_ID`, `PUSHER_KEY`, `PUSHER_SECRET`, `PUSHER_CLUSTER` | unset | Realtime events |
| `EXPORT_HEIGHT` | `1080` | Export height in pixels. Use `720` on a 512 MB server |
| `EXPORT_SERVICE_URL` | unset | Backend only. Forwards export requests to the export service at this URL. Unset means the backend renders exports itself |
| `EXPORT_ADDR` | `127.0.0.1:8081` | Export service only. The address it listens on |
| `FFMPEG_PATH`, `FFPROBE_PATH` | auto-detected | ffmpeg binaries |
| `VITE_API_BASE` | `http://localhost:8080` | Backend URL used by the frontend |
| `VITE_PUSHER_KEY`, `VITE_PUSHER_CLUSTER` | unset | Pusher on the frontend |

## Project Layout

```text
backend/          core API (Rust), plus the job worker that runs inside it
export-service/   optional separate service for video exports (export API + ffmpeg render)
frontend/         React editor
worker/           older standalone worker crate (nothing uses it any more)
docs/             architecture, database design, API spec
```

The backend is a layered modular monolith:

```text
backend/src/
├── app/       router, middleware, AppState
├── modules/   features: auth, workspaces, projects, timeline, assets,
│              exports, uploads, collaboration
├── shared/    cross-module rules: authz, operation_log, job_queue
├── infra/     external systems: db, realtime (Pusher), storage (R2 / local)
├── core/      config, error
└── worker/    job loop, ffmpeg, jobs (extract_metadata, render_export)
```

Calls only go downward: `app → modules → shared → infra → core`. Each module splits
its code the same way:

- `routes`
- thin `handlers`
- `service`: permissions, validation, transactions, realtime
- `repository`: SQL only

[`backend/DESIGN.md`](backend/DESIGN.md) has the full rules and explains how to add an
endpoint.

### Request flow

```text
React editor ──HTTP──> core API ──> PostgreSQL <────────────────────┐
     ▲                   │  │                                       │
     │                   │  └── /exports ──> export service ──> processing_jobs ──> render worker ──> ffmpeg ──> R2 / uploads/
     └──── Pusher <──────┘
```

The core API handles everything except exports, which it forwards to the export
service. Both share one database. Without an export service, the core API does both
jobs itself.

## API Overview

All routes except `/health` and `/auth/*` need `Authorization: Bearer <token>`.

| Area | Routes |
|------|--------|
| Auth | `POST /auth/register`, `/auth/login`, `/auth/refresh`, `GET /auth/me` |
| Workspaces | `/workspaces`, `/workspaces/:id`, `/pin`, `/members`, `/invite`, `/members/:user_id` |
| Projects | `/projects`, `/projects/:id`, `/duplicate`, `/pin` |
| Timeline | `/projects/:id/tracks`, `/clips`, `/clips/batch`, `/clips/:id/split`, `/clips/:id/effects`, `/transitions`, `/text-overlays` |
| Assets | `POST /assets/presigned-url`, `/assets/confirm-upload`, `GET /assets`, `/assets/:id` |
| Exports | `/projects/:id/exports`, `/exports/:id` |
| Sync | `GET /projects/:id/operations` |

[`docs/api-spec.md`](docs/api-spec.md) explains the endpoints and the upload, export and
sync flows. [`docs/openapi.yaml`](docs/openapi.yaml) is the full OpenAPI 3.1 spec, which you
can open in Swagger Editor or import into Postman.

### Permissions

- Workspace roles are `owner`, `admin`, `editor` and `viewer`.
- Editing the timeline needs `editor` or above.
- Managing members needs `owner` or `admin`. Nobody can change or remove the owner.
- A clip, track or asset id from another project returns `404`.

## Deploying to Render

1. Create a Blueprint from this repository. It reads [`render.yaml`](render.yaml).
2. Set `DATABASE_URL`, for example a Supabase session-pooler URL.
3. Set the five `R2_*` variables. Without them, uploads and exports are lost every time
   Render restarts the instance.

The free 512 MB instance exports at 720p (`EXPORT_HEIGHT=720`).

## Known Limitations

- Concurrent edits are last-write-wins, using clip versions plus an operation log. There is
  no CRDT yet.
- The only tests are unit tests. There are no integration tests against a real database,
  and no E2E tests.
- Workspace roles are plain strings rather than a typed enum.
