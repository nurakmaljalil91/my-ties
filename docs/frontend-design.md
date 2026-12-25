# Frontend Design & UX Specification

**Stack**: React 19 + TypeScript + Vite + Tailwind CSS v4 + shadcn/ui + TanStack Router + TanStack Query.

---

## Core UX Philosophy: Canvas-First Workspace

Users should immediately see and interact with their personal map rather than navigating through nested CRUD forms. Every add/edit action should be reachable right from the canvas or a quick command palette (`Cmd/Ctrl + K`).

```text
┌─────────────────────────────────────────────────────────────────────────┐
│ [My Ties]   ( Family Tree | Social Web | Directory )   [Search ⌘K]  [+] │
├───────────────────────────────────────────────┬─────────────────────────┤
│  Filter Bar: [All Circles ▾] [Show Family ✓]  │                         │
│                                               │   Person Inspector      │
│                                               │   (Slide-over Drawer)   │
│            Interactive Graph Canvas           │                         │
│     (React Flow + ELKjs  OR  Force Graph)     │  - Avatar, Name, Dates  │
│                                               │  - Quick Add:           │
│                                               │    + Parent  + Partner  │
│                                               │    + Child   + Friend   │
│                                               │  - Family & Social Ties │
│  [Fit View] [Zoom] [Center on Me] [Path Tool] │  - Circles & Notes      │
└───────────────────────────────────────────────┴─────────────────────────┘
```

---

## Primary Views

### 1. Family Tree View (`/tree`)
- **Engine**: `@xyflow/react` with **`elkjs`** (`layered` algorithm, top-to-bottom direction).
- **Visual Grammar**:
  - **Person Node**: Compact card showing avatar/initials, full name, lifespan (`birth–death` years respecting date precision, e.g., `1938 – 2015`, `b. 1994`, or `c. 1940 – ?`), subtle visual distinction for deceased relatives (`is_living = false`), accent ring for `is_self`, and small colored dots for circles.
  - **Union Node**: Small junction pill/heart/ring node between two partners (`partner_a` — `●` — `partner_b`), with clean orthogonal edges descending from the union node to each child.
  - **Edge Styles**: Solid lines for biological children, dashed for adopted/step/foster, muted/split line for divorced/separated unions.
- **Interactions**:
  - Click a person to open the **Person Inspector** drawer.
  - Hovering a person reveals `+` quick-action handles (add parent, partner, or child directly from the node).
  - "Focus Tree Here" button re-roots the generational view on any selected ancestor/relative.

### 2. Social Web View (`/web`)
- **Engine**: **`react-force-graph-2d`** (HTML5 canvas for smooth 60fps pan/zoom/drag even with 500+ nodes).
- **Visual Grammar**:
  - Nodes sized gently by connection degree and colored by their primary **Circle** (with a multi-color ring if in multiple circles).
  - Edges styled by relationship category: solid warm lines for family (when toggled on), rose/pink accented lines for romantic (`dating`) ties, and colored/weighted lines for friends/colleagues (thicker = higher `closeness` 1–5).
  - Romantic ties (`dating` / `ex_partner`) display contextually as **Boyfriend**, **Girlfriend**, or **Partner** (and **Ex-Boyfriend / Ex-Girlfriend / Ex-Partner**) based on the target person's `gender`, while quick-add forms let users choose "Boyfriend / Girlfriend" directly.
  - **Filter Controls**: Toggle circles on/off, toggle "Include Family Links", filter by minimum closeness, or highlight 1-hop / 2-hop ego network around a selected person.

### 3. Directory View (`/people`)
- Fast searchable, sortable table/grid of every person in the graph.
- Bulk actions: assign selected people to a circle, filter missing birth dates or unconnected ("orphan") nodes, and quick inline creation.

### 4. Connection Path Finder (Modal / Canvas Overlay)
- Pick any two people (`From` — defaults to "Me" — and `To`) and choose scope (`All`, `Family Only`, `Social Only`).
- Displays a readable step-by-step chain (`You → cousin → Farah → colleague → Ken`) and highlights the exact path directly on the active canvas while dimming unrelated nodes.

---

## State Management Strategy

Keep state cleanly separated by ownership:

| State Type | Tool | Examples |
|---|---|---|
| **Server / Graph Data** | `@tanstack/react-query` | People, unions, relationships, circles, graph subgraphs, path results |
| **Navigation & Shareable View State** | `@tanstack/react-router` (search params) | Active view, `selectedPersonId`, `rootPersonId`, active `circleIds`, `includeFamily` |
| **Transient UI State** | Local React state / lightweight store | Dragging state, open modal, hover highlight, command palette visibility |

Avoid mirroring server records into a global Redux/Zustand store; rely on TanStack Query invalidation (`queryClient.invalidateQueries({ queryKey: ['graph'] })`) after mutations.

---

## Key Components & Flows

1. **Command Palette (`Cmd/Ctrl + K`)**:
   - Instant fuzzy jump to any person (centers canvas & opens inspector).
   - Quick commands: "Add Person", "Find Connection Path", "Switch to Social Web", "Create Circle".
2. **Person Inspector Drawer**:
   - Opens on the right without unmounting or losing canvas pan/zoom.
   - Tabs: **Overview** (profile, birth & death dates with partial-date precision and living/deceased toggle, contact info, circles, notes), **Connections** (grouped into Family, Romantic, and Social ties with one-click navigation and quick-add buttons), and **Timeline** *(Phase 3)*.
3. **Quick-Add Family & Social Forms**:
   - Inline autocomplete to either link an **existing** person or create a **new** person in one step so users never have to break flow to build their map.

---

## Frontend Type Generation Workflow

```bash
# 1. Backend exports or serves OpenAPI spec
# 2. Frontend generates typed definitions
npx openapi-typescript http://localhost:8080/api-docs/openapi.json -o src/api/schema.d.ts
```

`src/api/schema.d.ts` is generated and should never be hand-edited. All API hooks in `src/api/` import request/response types from this generated file.
