# Database Design

PostgreSQL 16. The schema comes from the SQL migrations in
[`backend/migrations/`](../backend/migrations/), which the backend runs automatically on
startup through `sqlx::migrate!`.

| Migration | Contents |
|-----------|----------|
| `0001_init.sql` | All core tables and the `operation_server_seq` sequence |
| `0002_indexes.sql` | Unique constraints and indexes |
| `0003_seed.sql` | Demo data: users `alice@cloudcut.test` / `bob@cloudcut.test` (password `password123`), the "Acme Studio" workspace and two projects |
| `0004_project_pins.sql` | `project_pins` |
| `0005_workspace_pins.sql` | `workspace_pins` |

Never edit a migration that has already run. To change the schema, add a new numbered file.

## Conventions

- **Primary keys:** `uuid`, defaulting to `gen_random_uuid()` from `pgcrypto`.
- **Timestamps:** `timestamptz`. Most tables have `created_at`, and those that can change
  also have `updated_at`.
- **Soft delete:** `users`, `workspaces`, `projects`, `assets` and `clips` have
  `deleted_at`. A row is deleted when `deleted_at` is set, and every read filters on
  `deleted_at IS NULL`. Partial indexes and unique constraints only cover rows that aren't
  deleted.
- **Ownership cascades:** child rows reference their parent with `ON DELETE CASCADE`. If a
  workspace is hard-deleted, its projects, tracks, clips and other children are deleted
  with it.
- **Enumerations:** fixed sets of values are `text` columns with a `CHECK` constraint, not
  Postgres enums.
- **JSONB:** used where the shape varies or the editor reads the value whole: project
  `settings`, asset `metadata`, clip `transform`, effect and transition `params`, overlay
  `position`, job and operation `payload`. Relationships and anything queried by value
  stay in ordinary columns.

## Entity relationships

```text
users ─┬─< workspace_members >── workspaces ─┬─< invitations
       │                                     ├─< workspace_pins >── users
       │                                     └─< projects ─┬─< project_pins >── users
       │                                                    ├─< assets ──< asset_variants
       │                                                    ├─< tracks ──< clips ──< clip_effects
       │                                                    │               │  └── assets (clip uses an asset)
       │                                                    ├─< transitions (from_clip, to_clip)
       │                                                    ├─< text_overlays
       │                                                    ├─< export_jobs
       │                                                    └─< operation_logs
       └── (created_by / uploaded_by / requested_by / user_id on many tables)

processing_jobs   standalone queue, linked to its work by ids inside `payload`
```

`──<` means one-to-many.

## Tables

### Users and workspaces

#### `users`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| email | text | Unique, ignoring case, among users that aren't deleted (`users_email_unique`) |
| password_hash | text | Argon2id |
| name | text | Defaults to the email at sign-up |
| avatar_url | text, null | |
| oauth_provider | text, null | Reserved. Not used yet |
| created_at, updated_at, deleted_at | timestamptz | |

#### `workspaces`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| name | text | 1–120 characters (checked by the API) |
| slug | text | Unique among workspaces that aren't deleted. Sign-up creates `ws-<userId>` |
| plan | text | `free` · `pro` · `team`. New workspaces are always `free` |
| owner_id | uuid → users | |
| created_at, updated_at, deleted_at | timestamptz | |

#### `workspace_members`
Each row says one user belongs to one workspace with one role. Every permission check in
the app comes from this table.

| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| workspace_id | uuid → workspaces | cascade |
| user_id | uuid → users | cascade |
| role | text | `owner` · `admin` · `editor` · `viewer` |
| created_at, updated_at | timestamptz | |

Unique on `(workspace_id, user_id)`.

#### `invitations`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| workspace_id | uuid → workspaces | cascade |
| email | text | |
| role | text | `admin` · `editor` · `viewer`. An invitation can't grant `owner` |
| status | text | `pending` · `accepted` · `expired` |
| token | text | |
| expires_at | timestamptz | 7 days after the invitation is created |
| created_at | timestamptz | |

#### `workspace_pins` / `project_pins`
Pins are per user: each person chooses their own.

| Column | Type | Notes |
|--------|------|-------|
| user_id | uuid → users | cascade |
| workspace_id / project_id | uuid | cascade |
| created_at | timestamptz | Lists sort pins newest first |

The primary key is `(user_id, workspace_id)` or `(user_id, project_id)`.

### Projects and media

#### `projects`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| workspace_id | uuid → workspaces | cascade |
| name | text | |
| description | text, null | |
| settings | jsonb | Default `{"resolution":"1080p","fps":30,"aspect_ratio":"16:9"}` |
| created_by | uuid → users | |
| created_at, updated_at, deleted_at | timestamptz | `updated_at` orders the project list |

#### `assets`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| project_id | uuid → projects | cascade |
| uploaded_by | uuid → users | |
| type | text | `video` · `audio` · `image` |
| original_url | text | Must point to this server's storage (R2 or `/uploads`) |
| status | text | `uploading` · `processing` · `ready` · `failed` |
| metadata | jsonb | e.g. `duration_ms`, `width`, `height`, `codec`, `original_name` |
| created_at, updated_at, deleted_at | timestamptz | |

#### `asset_variants`
Files derived from an asset.

| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| asset_id | uuid → assets | cascade |
| type | text | `proxy` · `thumbnail_strip` · `waveform_data` |
| url | text | |
| metadata | jsonb | |
| created_at | timestamptz | |

Only the seed data fills this table. The current worker doesn't create variants.

### Timeline

#### `tracks`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| project_id | uuid → projects | cascade |
| type | text | `video` · `audio` |
| label | text | e.g. `V1`, `A1` |
| order_index | integer | Top-to-bottom order |
| is_locked, is_muted | boolean | Default `false` |
| color | text | Default `#64748b` |
| created_at, updated_at | timestamptz | |

#### `clips`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| project_id | uuid → projects | cascade. Stored on the clip so permission and IDOR checks need no join through `tracks` |
| track_id | uuid → tracks | cascade |
| asset_id | uuid → assets | |
| name | text | |
| track_position_ms | integer | Start on the timeline, `>= 0` |
| in_point_ms | integer | Start inside the source, `>= 0` |
| out_point_ms | integer | End inside the source, `> in_point_ms` |
| duration_ms | integer | `out_point_ms - in_point_ms`, `> 0` |
| transform | jsonb | Default `{"x":0,"y":0,"scale":1,"rotation":0,"opacity":1}` |
| version | integer | Starts at 1 and goes up on every update. Used to resolve concurrent edits |
| created_at, updated_at, deleted_at | timestamptz | |

#### `clip_effects`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| clip_id | uuid → clips | cascade |
| type | text | `brightness` · `contrast` · `saturation` · `blur` |
| order_index | integer | Position in the clip's effect stack |
| params | jsonb | e.g. `{"value":0.1}` |
| enabled | boolean | Default `true` |
| created_at, updated_at | timestamptz | |

#### `transitions`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| project_id | uuid → projects | cascade |
| from_clip_id, to_clip_id | uuid → clips | cascade |
| type | text | `dissolve` · `wipe_left` · `wipe_right` · `fade` |
| duration_ms | integer | `> 0` |
| params | jsonb | |
| created_at, updated_at | timestamptz | |

#### `text_overlays`
| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| project_id | uuid → projects | cascade |
| track_position_ms, duration_ms | integer | |
| content | text | |
| font_family | text | Default `Inter` |
| font_size | integer | Default `32` |
| font_color | text | Default `#ffffff` |
| position | jsonb | Default `{"x":0.5,"y":0.5}` (a fraction of the frame) |
| alignment | text | Default `center` |
| background_color | text, null | Not set by the API yet |
| background_opacity | numeric | Default `0` |
| animation | text | `fade_in` · `typewriter` · `none` |
| created_at, updated_at | timestamptz | |

### Background work

#### `export_jobs`
One row per export the user asks for. The client polls this table through `GET /exports/:id`.

| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| project_id | uuid → projects | cascade |
| requested_by | uuid → users | |
| format | text | `mp4` · `webm` |
| resolution | text | `720p` · `1080p` · `4k` |
| quality | text | `draft` · `standard` · `high` |
| status | text | `queued` → `processing` → `completed`, or `failed` / `cancelled` (`uploading` is allowed but not used) |
| progress_percent | integer | 0–100 |
| output_url | text, null | Set when the export completes |
| output_file_size | bigint, null | Not filled in yet |
| started_at, completed_at, expires_at | timestamptz, null | `expires_at` is 7 days after creation |
| error_message | text, null | |
| idempotency_key | text | Unique. A retry with the same key returns the same export |
| created_at, updated_at | timestamptz | |

#### `processing_jobs`
The job queue. The worker inside the backend polls it.

| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| kind | text | Used: `extract_metadata`, `render_export`. Allowed but unused: `generate_proxy`, `generate_thumbnails`, `extract_waveform`, `cleanup` |
| status | text | `queued` · `processing` · `completed` · `failed` · `dead_letter` |
| payload | jsonb | e.g. `export_id`, `project_id`, `timeline_clips` |
| attempts / max_attempts | integer | Incremented each time the worker claims the job. Default max is 4, and a job at the max is never claimed again |
| next_run_at | timestamptz | The job isn't claimed before this time |
| error_message | text, null | |
| idempotency_key | text | Unique, so the same work is never queued twice |
| created_at, updated_at | timestamptz | |

When the worker starts, it does three things:
- Jobs that a crash left in `processing` go back to `queued`, so they run again.
- Exports stuck mid-render are marked `failed`.
- Queued `render_export` jobs whose export is already `failed` or `cancelled` become
  `dead_letter`, so they never run.

A job that errors is marked `failed` and isn't retried automatically.

### Collaboration

#### `operation_logs`
An append-only history of timeline edits. A client that reconnects uses it to fetch the
edits it missed.

| Column | Type | Notes |
|--------|------|-------|
| id | uuid PK | |
| project_id | uuid → projects | cascade |
| user_id | uuid → users | |
| operation_type | text | e.g. `clip.add`, `clip.move`, `clip.split`, `effect.update`, `transition.add` |
| payload | jsonb | The ids and values involved |
| client_seq | bigint, null | The client's own counter, echoed back |
| server_seq | bigint | Taken from the `operation_server_seq` sequence, so it increases across the whole database |
| created_at | timestamptz | |

The row is written in the same transaction as the edit it records, so the log and the
timeline can't drift apart.

## Indexes

| Index | Columns | Used for |
|-------|---------|----------|
| `users_email_unique` | `lower(email)` where not deleted | One account per email, and login lookup |
| `workspaces_slug_unique` | `slug` where not deleted | Stable workspace slugs |
| `workspace_members_workspace_user_unique` | `(workspace_id, user_id)` | No duplicate memberships. Permission checks |
| `idx_projects_workspace_updated` | `(workspace_id, updated_at DESC)` where not deleted | Project list paging |
| `idx_assets_project_status` | `(project_id, status)` where not deleted | Asset browser and status updates |
| `idx_tracks_project_order` | `(project_id, order_index)` | Loading tracks in order |
| `idx_clips_project_track_position` | `(project_id, track_id, track_position_ms)` where not deleted | Loading the timeline and ordering the export |
| `idx_clip_effects_clip_order` | `(clip_id, order_index)` | Effect stack order |
| `idx_operation_logs_project_server_seq` | `(project_id, server_seq)` | Reconnect sync (`afterSeq`) |
| `idx_operation_logs_project_created` | `(project_id, created_at)` | Time-based history queries |
| `idx_export_jobs_project_created` | `(project_id, created_at DESC)` | Export history |
| `export_jobs_idempotency_unique` | `idempotency_key` | No duplicate exports |
| `processing_jobs_idempotency_unique` | `idempotency_key` | No duplicate jobs |
| `idx_processing_jobs_poll` | `(status, next_run_at, created_at)` | The worker finding the next due job |
| `project_pins_project_id_idx`, `workspace_pins_workspace_id_idx` | | Joins from a project or workspace to its pins |

## Known gaps

- `clip_effects` has no `deleted_at`. When a clip is soft-deleted, its effects stay, and
  the project load query (`load_document`) still returns them.
- Roles and other fixed values are text with `CHECK` constraints. A typed enum in Rust
  would catch typos at compile time.
- Rows that are soft-deleted are never purged. There is no retention job yet.
