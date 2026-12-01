# API Reference

The full machine-readable spec is in [`openapi.yaml`](openapi.yaml), written in OpenAPI 3.1.
You can open it in [Swagger Editor](https://editor.swagger.io), or import it into Postman or
Insomnia. This page gives an overview and covers the flows that span several calls.

- **Base URL:** `http://localhost:8080` locally, `https://cloudcut-backend.onrender.com` on Render
- **Bodies:** JSON (`Content-Type: application/json`). `POST /upload` is the only exception
  and takes multipart.
- **Field names:** snake_case, except the query parameters `workspaceId`, `projectId` and
  `afterSeq`.
- **IDs:** UUIDs. **Times:** milliseconds (`*_ms`) on the timeline, ISO 8601 for timestamps.

## Authentication

1. `POST /auth/register` or `POST /auth/login` returns `{ access_token, user }`.
2. Send `Authorization: Bearer <access_token>` on every other request.
3. Tokens last **30 minutes**. Call `POST /auth/refresh` with a token that is still valid to
   get a new one.

`/health`, `/auth/register` and `/auth/login` are the only routes that need no token.

## Permissions

| Role | Can do |
|------|--------|
| `viewer` | Read workspaces, members, projects, assets and exports |
| `editor` | All of the above, plus create and edit projects, the timeline, assets and exports |
| `admin` | All of the above, plus rename the workspace, invite members, change roles and remove members |
| `owner` | All of the above, plus delete the workspace. The owner's role can't be changed and the owner can't be removed |

If a request uses an id from **another project**, for example moving a clip onto someone
else's track, the API answers `404`. It never answers `403` in that case, so a caller can't
probe which ids exist.

## Errors

Every error has the same body:

```json
{
  "statusCode": 400,
  "error": "Validation",
  "message": "type must be video or audio",
  "requestId": "req_unavailable"
}
```

| Status | `error` | When |
|--------|---------|------|
| 400 | `Validation` | Invalid input, or a rule was broken (e.g. deleting your only workspace) |
| 401 | `Unauthorized` | Missing, invalid or expired token, or wrong email/password |
| 403 | `Forbidden` | Not a member, or the role is too low |
| 404 | `NotFound` | Doesn't exist, or belongs to another project |
| 500 | `Internal` | Server failure. The message is always generic |
| 502 | `BadGateway` | Export routes only: the core API couldn't reach the separate export service |

If the request body isn't valid JSON, or doesn't fit the expected shape, Axum rejects it
before the handler runs. Those errors come back as plain text, not the JSON body above.

## Endpoints

### Auth
| Method | Path | Description |
|--------|------|-------------|
| POST | `/auth/register` | Create an account (`email`, `password` ≥ 8, `name` optional). Also creates a personal workspace |
| POST | `/auth/login` | Sign in |
| POST | `/auth/refresh` | Get a fresh token |
| GET | `/auth/me` | Current user |

### Workspaces
| Method | Path | Who | Description |
|--------|------|-----|-------------|
| GET | `/workspaces` | any | My workspaces, pinned first |
| POST | `/workspaces` | any | Create a workspace (`name`, `slug`). The plan is always `free` |
| GET | `/workspaces/:id` | member | Get a workspace |
| PATCH | `/workspaces/:id` | admin+ | Rename it (1–120 characters) |
| DELETE | `/workspaces/:id` | owner | Soft-delete it and all its projects. Not allowed for your only workspace |
| PUT / DELETE | `/workspaces/:id/pin` | member | Pin or unpin it, for you only |
| GET | `/workspaces/:id/members` | member | List members |
| POST | `/workspaces/:id/invite` | admin+ | Invite by `email` and `role`. The invitation expires in 7 days |
| PATCH | `/workspaces/:id/members/:userId` | admin+ | Change a member's role (`admin`, `editor` or `viewer`) |
| DELETE | `/workspaces/:id/members/:userId` | admin+ | Remove a member |

### Projects
| Method | Path | Who | Description |
|--------|------|-----|-------------|
| GET | `/projects?workspaceId=…` | member | List projects, pinned first. Paging is described below |
| POST | `/projects` | editor+ | Create a project (`workspace_id`, `name`, `description`) |
| GET | `/projects/:id` | member | Open it: `{ project, tracks, clips, effects }` |
| PATCH | `/projects/:id` | editor+ | Update `name`, `description` or `settings` |
| DELETE | `/projects/:id` | editor+ | Soft-delete it |
| POST | `/projects/:id/duplicate` | editor+ | Copy it |
| PUT / DELETE | `/projects/:id/pin` | member | Pin or unpin it, for you only |

The project list has two paging modes:
- **Numbered:** `?page=1&limit=20` returns `{ items, total, page, page_size }`. `limit`
  defaults to 20, with a maximum of 50.
- **Cursor:** leave out `page`, then pass the previous response's `next_cursor` as
  `?cursor=`.

`?q=` filters projects by name, ignoring case.

### Timeline (all need editor or above)
| Method | Path | Description |
|--------|------|-------------|
| POST | `/projects/:id/tracks` | Add a track (`type`: `video` or `audio`, `label`, optional `order_index` and `color`) |
| PATCH | `/projects/:id/tracks/:trackId` | Update `label`, `order_index`, `is_locked`, `is_muted` or `color` |
| DELETE | `/projects/:id/tracks/:trackId` | Delete the track and its clips |
| POST | `/projects/:id/clips` | Add a clip (`track_id`, `asset_id`, `name`, `track_position_ms`, `in_point_ms`, `out_point_ms`) |
| PATCH | `/projects/:id/clips/:clipId` | Move, trim, rename or transform a clip. Each update increments `version` |
| DELETE | `/projects/:id/clips/:clipId` | Delete a clip (soft delete) |
| POST | `/projects/:id/clips/:clipId/split` | Split at `at_time_ms`, which must be inside the clip. Returns `[left, right]` |
| POST | `/projects/:id/clips/batch` | Move several clips at once: `[{ clip_id, track_position_ms?, track_id? }]`. All succeed or none do |
| POST | `/projects/:id/clips/:clipId/effects` | Add an effect (`type`: `brightness`, `contrast`, `saturation` or `blur`, plus `params` and `enabled`) |
| PATCH | `/projects/:id/clips/:clipId/effects/:effectId` | Update `params` or `enabled` |
| DELETE | `/projects/:id/clips/:clipId/effects/:effectId` | Remove an effect |
| PATCH | `/projects/:id/clips/:clipId/effects/reorder` | Set the order: `{ effect_ids: [...] }` |
| POST | `/projects/:id/transitions` | Add a transition (`from_clip_id`, `to_clip_id`, `type`: `dissolve`, `wipe_left`, `wipe_right` or `fade`, `duration_ms`) |
| PATCH / DELETE | `/projects/:id/transitions/:transitionId` | Update or remove a transition |
| POST | `/projects/:id/text-overlays` | Add a text overlay (`track_position_ms`, `duration_ms`, `content`, plus optional styling) |
| PATCH / DELETE | `/projects/:id/text-overlays/:overlayId` | Update or remove a text overlay |

A clip's `transform` is `{ x, y, scale, rotation, opacity }`. `x` and `y` are offsets in
pixels from the centre of the frame, and `rotation` is in degrees.

### Assets and uploads
| Method | Path | Description |
|--------|------|-------------|
| POST | `/assets/presigned-url` | Step 1: find out where to send the file |
| POST | `/upload` | Fallback when R2 isn't configured: a multipart `file` field, up to 4 GB |
| POST | `/assets/confirm-upload` | Step 2: record the asset |
| GET | `/assets?projectId=…` | List a project's assets |
| GET | `/assets/:id` | Get an asset |
| DELETE | `/assets/:id` | Delete an asset (editor or above) |

### Exports
| Method | Path | Description |
|--------|------|-------------|
| POST | `/projects/:id/exports` | Start an export (`format`, `resolution`, `quality`, `idempotency_key`, `timeline_clips`) |
| GET | `/projects/:id/exports` | List a project's exports |
| GET | `/exports/:id` | Check an export's status |
| DELETE | `/exports/:id` | Cancel an export. Only works while it is `queued` or `processing` |

### Sync and health
| Method | Path | Description |
|--------|------|-------------|
| GET | `/projects/:id/operations?afterSeq=N` | Edits made after sequence number N. A client that reconnects uses this to catch up |
| GET | `/health` | Returns `ok` |

## Flows

### Uploading a file

```text
POST /assets/presigned-url  { project_id, filename, content_type }
  ├─ direct: true   → PUT the file to upload_url (R2)    → url = public_url
  └─ direct: false  → POST /upload (multipart "file")     → url = response.url
POST /assets/confirm-upload { project_id, asset_type, original_url: url,
                              idempotency_key, duration_ms?, original_name? }
  → { asset_id, status }
```

- **With `duration_ms`:** the asset is `ready` straight away.
- **Without `duration_ms`:** the asset is `processing` until the worker reads the file's
  metadata with ffprobe.
- **`original_url`:** must point to this server's own storage. Any other URL is rejected.

### Exporting a video

```text
POST /projects/:id/exports { format: "mp4", resolution: "1080p", quality: "standard",
                             idempotency_key, timeline_clips: [...] }   → status "queued"
GET  /exports/:id   (poll)   → "processing", progress_percent 0…100
                             → "completed", output_url   (or "failed", error_message)
```

- **`timeline_clips`:** the clips as the editor currently shows them. Each one is
  `{ track_id, asset_id, track_position_ms, in_point_ms, out_point_ms, transform }`.
- **Retries:** sending the same `idempotency_key` again returns the same export, so the
  video isn't rendered twice.
- **Output size:** follows `EXPORT_HEIGHT`, which is 720p on Render.

### Real-time collaboration

- **Pusher:** each timeline change is broadcast on the channel `private-project-<projectId>`.
  The events are:
  - `clip-added`
  - `clip-updated`
  - `clip-deleted`
  - `track-updated`
  - `effect-updated`
  - `transition-updated`
  - `text-overlay-updated`
- **Operation log:** edits are also recorded in the operation log with an increasing
  `server_seq`. A client that comes back online calls
  `GET /projects/:id/operations?afterSeq=<last seen>` to fetch what it missed.
- **`client_seq`:** a client can send this on clip changes. It is stored with the operation
  so the client can recognise its own edits.
