# REST API Specification

**Base URL**: `/api/v1`  
**Content-Type**: `application/json`  
**Authentication**: Session cookie (`HttpOnly`, `SameSite=Lax`) issued by `/api/v1/auth/login` or `/api/v1/auth/register`.  
**OpenAPI Spec**: Auto-generated via `utoipa` at `GET /api-docs/openapi.json` (Swagger UI available in dev at `GET /swagger-ui`).

---

## Conventions

### Unified Error Envelope
All `4xx` and `5xx` responses return a consistent JSON structure:

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "A person cannot be linked to themselves.",
    "details": {
      "field": "person_b_id"
    }
  }
}
```

Standard error codes: `UNAUTHORIZED`, `FORBIDDEN`, `NOT_FOUND`, `CONFLICT`, `VALIDATION_ERROR`, `INTERNAL_ERROR`.

### Pagination & Search
Collection endpoints support query parameters:
- `q` — case-insensitive search string
- `limit` — default `50`, max `200`
- `offset` — default `0`

Paginated list responses follow:
```json
{
  "items": [],
  "total": 42,
  "limit": 50,
  "offset": 0
}
```

---

## Endpoints

### System
| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/health` | No | Liveness & DB connectivity check (`{ "status": "ok" }`) |

---

### Auth (`/api/v1/auth`)
| Method | Path | Auth | Description |
|---|---|---|---|
| `POST` | `/api/v1/auth/register` | No | Create user account, auto-create a `is_self = true` person node, and start session |
| `POST` | `/api/v1/auth/login` | No | Verify email/password and set session cookie |
| `POST` | `/api/v1/auth/logout` | Yes | Destroy current session |
| `GET` | `/api/v1/auth/me` | Yes | Return authenticated user profile & `self_person_id` |

---

### People (`/api/v1/people`)
| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/api/v1/people` | Yes | List/search people (`?q=&circle_id=&is_living=&limit=&offset=`) |
| `POST` | `/api/v1/people` | Yes | Create a new person |
| `GET` | `/api/v1/people/{id}` | Yes | Get full person details including their unions, parents, children, social ties, and circles |
| `PATCH` | `/api/v1/people/{id}` | Yes | Partially update a person's fields |
| `DELETE` | `/api/v1/people/{id}` | Yes | Delete a person and cascade their links (`204 No Content`) |
| `POST` | `/api/v1/people/{id}/avatar` | Yes | Upload profile photo (`multipart/form-data` `file`; PNG/JPEG/WebP/GIF up to 5 MB) |
| `GET` | `/api/v1/people/{id}/avatar` | Yes | Stream tenant-isolated profile photo bytes |
| `DELETE` | `/api/v1/people/{id}/avatar` | Yes | Delete profile photo and clear `avatar_url` |

**Example `POST /api/v1/people` payload:**
```json
{
  "first_name": "Amina",
  "last_name": "Rahman",
  "nickname": "Mina",
  "birth_date": "1994-06-14",
  "birth_date_precision": "exact",
  "death_date": null,
  "death_date_precision": "unknown",
  "is_living": true,
  "location": "Kuala Lumpur",
  "occupation": "Architect",
  "bio": "Met during university studio week.",
  "contact_info": {
    "email": "amina@example.com"
  }
}
```

> **Date & living status rules**:
> - `death_date` and `death_date_precision` (`exact` | `month` | `year` | `approximate` | `unknown`) are optional/nullable.
> - If `death_date` is provided without explicitly setting `is_living: false`, the API automatically sets `is_living = false` (or returns `400 VALIDATION_ERROR` if `is_living: true` is explicitly sent alongside a non-null `death_date`).
> - If both `birth_date` and `death_date` are present, `death_date` must be on or after `birth_date`.

---

### Family Unions & Children (`/api/v1/unions`)
| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/api/v1/unions` | Yes | List all unions owned by the current user |
| `POST` | `/api/v1/unions` | Yes | Create a partnership or single-parent union (`partner_a_id`, optional `partner_b_id`, `union_type`, dates, notes) |
| `PATCH` | `/api/v1/unions/{id}` | Yes | Update union type, second partner, dates, or notes |
| `DELETE` | `/api/v1/unions/{id}` | Yes | Delete a union (does not delete the people) |
| `POST` | `/api/v1/unions/{id}/children` | Yes | Add a child to a union (`child_id`, `relationship_kind`, `birth_order`) |
| `PATCH` | `/api/v1/unions/{id}/children/{child_id}` | Yes | Update `relationship_kind` or `birth_order` |
| `DELETE` | `/api/v1/unions/{id}/children/{child_id}` | Yes | Remove a child from a union |

> **Convenience endpoint (MVP UX)**:
> `POST /api/v1/people/{id}/quick-family` — Atomically creates a new person and attaches them as a `parent`, `partner`, `child`, or `sibling` of `{id}` in a single transaction, creating or reusing the appropriate `union` automatically.

---

### Social & Romantic Relationships (`/api/v1/relationships`)
| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/api/v1/relationships` | Yes | List relationships (`?person_id=&relation_type=&min_closeness=`) |
| `POST` | `/api/v1/relationships` | Yes | Create a social or romantic (`dating`, `ex_partner`) relationship between two people (server automatically canonicalizes `person_a_id < person_b_id` when `is_directed = false`) |
| `PATCH` | `/api/v1/relationships/{id}` | Yes | Update type, closeness, `how_we_met`, `since_date`, `end_date`, or notes |
| `DELETE` | `/api/v1/relationships/{id}` | Yes | Delete a relationship |

**Example `POST /api/v1/relationships` payload (boyfriend/girlfriend):**
```json
{
  "person_a_id": "0195a000-0000-7000-8000-000000000001",
  "person_b_id": "0195a000-0000-7000-8000-000000000002",
  "relation_type": "dating",
  "is_directed": false,
  "closeness": 5,
  "how_we_met": "Met at a coffee shop in Penang",
  "since_date": "2024-03-10",
  "end_date": null
}
```

> **Boyfriend / Girlfriend modeling**: Romantic dating ties use undirected `relation_type: "dating"` (and `"ex_partner"` for past relationships, optionally with `end_date`). The frontend renders labels contextually as **Boyfriend**, **Girlfriend**, or **Partner** (or **Ex-Boyfriend / Ex-Girlfriend / Ex-Partner**) based on the person's `gender` field.

---

### Circles / Groups (`/api/v1/circles`)
| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/api/v1/circles` | Yes | List all circles with member counts |
| `POST` | `/api/v1/circles` | Yes | Create a circle (`name`, `description`, `color`, `icon`) |
| `PATCH` | `/api/v1/circles/{id}` | Yes | Update a circle |
| `DELETE` | `/api/v1/circles/{id}` | Yes | Delete a circle (does not delete members) |
| `POST` | `/api/v1/circles/{id}/members` | Yes | Add one or more people (`{ "person_ids": [...], "role": "..." }`) |
| `DELETE` | `/api/v1/circles/{id}/members/{person_id}` | Yes | Remove a person from a circle |

---

### Graph & Analytics (`/api/v1/graph`)
Optimized endpoints tailored for rendering canvases and pathfinding in a single round trip.

| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/api/v1/graph/family` | Yes | Return family subgraph (`?root_person_id=&up_depth=4&down_depth=4`). Defaults to user's `is_self` person. Returns `{ people, unions, union_children }`. |
| `GET` | `/api/v1/graph/network` | Yes | Return full or filtered network (`?circle_ids=&include_family=true&min_closeness=`). Returns `{ nodes, edges, circles }`. |
| `GET` | `/api/v1/graph/path` | Yes | Shortest connection path between two people (`?from=<uuid>&to=<uuid>&scope=all\|family\|social&max_depth=8`). Returns ordered list of people & connecting edge labels. |
| `GET` | `/api/v1/graph/stats` | Yes | Summary counts (total people, family members, friends, circles, generations spanned). |

**Example `GET /api/v1/graph/path` response:**
```json
{
  "found": true,
  "degrees": 2,
  "steps": [
    { "person": { "id": "...", "first_name": "You" } },
    { "edge": { "category": "family", "label": "cousin" }, "person": { "id": "...", "first_name": "Farah" } },
    { "edge": { "category": "social", "label": "colleague", "how_we_met": "Design studio" }, "person": { "id": "...", "first_name": "Ken" } }
  ]
}
```

---

### Life Events (`/api/v1/events`)
| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/api/v1/events` | Yes | List chronological life events with participants (`?person_id=`) |
| `POST` | `/api/v1/events` | Yes | Create a life event and attach owned participants in a transaction |
| `PATCH` | `/api/v1/events/{id}` | Yes | Update event metadata and/or participants |
| `DELETE` | `/api/v1/events/{id}` | Yes | Delete a life event (`204 No Content`) |

---

### Import & Export (`/api/v1/data`)
| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/api/v1/data/export/json` | Yes | Full lossless backup of people, unions, relationships, circles, and events |
| `POST` | `/api/v1/data/import/json` | Yes | Restore/merge from a My Ties JSON export |
| `GET` | `/api/v1/data/export/gedcom` | Yes | Export family tree portion in standard GEDCOM 5.5.1 / 7.0 format |
| `POST` | `/api/v1/data/import/gedcom` | Yes | Import family tree from a `.ged` file |

---

### Sharing & Collaboration (`/api/v1/shares` & `/api/v1/public/shares`)
| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/api/v1/shares` | Yes | List active share links with pending contribution counts |
| `POST` | `/api/v1/shares` | Yes | Create a scoped share link (`family_branch` or `circle`) with optional date hiding, expiry, and family suggestions |
| `DELETE` | `/api/v1/shares/{id}` | Yes | Revoke a share link immediately (`204 No Content`) |
| `GET` | `/api/v1/shares/{id}/contributions` | Yes | List family suggestions submitted through this link |
| `POST` | `/api/v1/shares/{id}/contributions/{contrib_id}/approve` | Yes | Approve a suggestion (automatically creates & links proposed relative) |
| `POST` | `/api/v1/shares/{id}/contributions/{contrib_id}/dismiss` | Yes | Dismiss a suggestion |
| `GET` | `/api/v1/public/shares/{token}` | No | Privacy-stripped read-only graph view (omits private bios, contact info, notes) |
| `POST` | `/api/v1/public/shares/{token}/contributions` | No | Submit a relative addition or note correction when `allow_contributions` is enabled |
