# Capability doc — boudoir

- **Server:** boudoir 0.19.0 (`io.github.NTRanch/boudoir`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/boudoir/bin/boudoir` (agent-card invocation: command `/opt/boudoir/bin/boudoir`, args `[]`)
  - This repo's source (main lineage) plus the apps / catalogue-index branches named where the installed surface diverges from main (§6)
- **Evidence rule:** every claim below traces to a live probe of the installed server (2026-12-11) or to source in this tree — file named where it matters.
  - Live probe basis: `server/discover`, `tools/list`, `prompts/list`, `resources/list`, `resources/templates/list`, plus read-only `tools/call` checks on `catalogue_list`, `cookbook_list`, and `skill_list`. No write tool was called.
  - **BLOCH LAW note:** boudoir is an NTRanch-tree server; this doc describes its surface only and renders no catalogue content beyond the field shapes §3/§5 need as evidence.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.
- **Update (2026-12-11, feature lane `pax/boudoir-mcp-features-20261211`,
  off origin/main 5b8ef64):** gaps 1–4 below are LANDED on that branch —
  annotations on 10/10 tools, the §1 redraft wired into `get_info`
  (verified live: 1,454 chars, first line 202, 7 lines), `structuredContent`
  mirrored at the `call_tool` wrapper with `outputSchema` declared on
  10/10 tools, and `prompts/list` + `resources/templates/list` answering
  empty lists (the era guard now forwards both methods to the handler).
  Two §5 sketches were corrected against actual handler returns at
  implementation time: `template_enrol` reports `freeze_sha256` (not
  `sha256`) plus `fulfilled_pending`, and `link_catalog` returns
  `{count, links}` (not `{count, entries}`). Gap 5 is carried, not cured
  (see its updated entry).

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — boudoir

    - **Server:** boudoir 0.19.0 (`io.github.NTRanch/boudoir`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/boudoir/bin/boudoir` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "List before you fetch in boudoir, the NTRanch NSFW template catalogue: catalogue_list first (index mode), then catalogue_get, cookbook_get, or skill_get by the exact id it returned — never invent an id.\n…\nNSFW-pure content lives here and never crosses to the SFW side."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as boudoir enters it):
    ```json
    "resources": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** `resources/list` returns exactly one resource and it renders from live catalogue state; no `subscribe` (no update notifications exist) and no `listChanged` (the list is static per build).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it comes from):
    ```markdown
    | catalogue_list | unset → F | unset → T | unset → F | unset → T | Pure read over the catalogue index. |
    ```
    ```json
    "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "find-template" },
          "argument": { "name": "family", "value": "clo" } } }

    ← { "result": { "completion": {
          "values": ["clothing"],
          "total": 1, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as boudoir's doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `-32601` for `prompts/list` and for `resources/templates/list`, and the single resource is a fixed URI with no template variables — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration):
    ```json
    "outputSchema": { "type": "object", "properties": { "count": { "type": "integer" }, "entries": { "type": "array" } }, "required": ["count", "entries"] }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. No annotations on any tool.**
      - The highest-leverage gap: spec defaults present nine pure reads as destructive open-world writes.
      - Fix: set the §3 profiles in `tool_definitions`. No behaviour change.
    ```

---

## 1. Instructions

- **Current state (pre-landing; the §1 redraft is now wired on
  `pax/boudoir-mcp-features-20261211`): present, but shaped wrong.**
  - A live `server/discover` against the installed server returns an `instructions` string of **977 chars on a single line** — so its first line is also 977 chars, over the 250-char first-line ceiling: a client showing only the first 250 chars of a deferred server's first line cuts the string mid-sentence, inside the freeze/provenance rule.
  - In source, `get_info` (`src/server.rs`, `impl ServerHandler for BoudoirServer`) sets `info.instructions = Some(INSTRUCTIONS.to_string())`; the `INSTRUCTIONS` const is the same single-paragraph text.
  - The content itself is good — governance, pending, cookbook, and lane rules are all present. The defect is shape (one line), not substance, plus two missing operational rules the redraft adds: list-before-fetch with exact ids, and validate/resolve call rules.
- **Counts (redraft):** 1,454 chars total; first line 202 chars.
- **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter (DRAFT ONLY — not landed):**

```json
"instructions": "List before you fetch in boudoir, the NTRanch NSFW template catalogue: catalogue_list first (index mode), then catalogue_get, cookbook_get, or skill_get by the exact id it returned — never invent an id.\nBoudoir is the catalogue of record for NTRanch workflow and content templates: field-strict canonical-JSON templates with freeze hashes, manifest-grade provenance, and Bloch content labels. Cookbooks (cookbook_list / cookbook_get) and estate skill records (skill_list / skill_get) are catalogue citizens on the same law, and link_catalog is the cross-server link map.\nValidate with template_validate; resolve only clothing-family templates with template_resolve (id plus a body-parameters/1 document) — other families refuse by name (BDR-RESOLVE-UNSUPPORTED).\nEnrol only through template_enrol, with manifest-grade provenance (source_workflow, record, date) and a Bloch content label (nsfw | nsfw-pure | sfw): no provenance, no enrolment. Enrolment is the only write; every other tool is a read.\nIf the material is not NTRanch catalogue material, do not call boudoir at all. Cookbooks are served as data and never executed here, and a link grants no authority.\nRead every refusal by name — BDR-PENDING, BDR-FREEZE, BDR-PROVENANCE, BDR-FORMAT — and stop: a pending entry is an honestly listed slot whose source workflow has not landed, and a tampered freeze is a refusal, never a warning.\nNSFW-pure content lives here and never crosses to the SFW side."
```

- **Drafting notes:**
  - Every rule in the redraft traces to the live tool descriptions or the current string: freeze-verified fetch (`catalogue_get`), pending refused by name (`BDR-PENDING`), provenance-gated enrolment (`BDR-PROVENANCE`), clothing-only resolve (`BDR-RESOLVE-UNSUPPORTED`), cookbooks never executed (`cookbook_get`), links grant no authority (`link_catalog`).
  - No new behaviour is promised: the redraft only re-lines the current string and adds the list-before-fetch and validate/resolve call/skip pairs the tool descriptions already state.

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11).
- **Current declarations, as returned:**

```json
"capabilities": {
  "extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } },
  "resources": {},
  "tools": {}
}
```

- **Net:**
  - The declared set is honest for the installed build — each declaration is backed below.
  - The capability-class defects are elsewhere: the single-line `instructions` (§1), the missing annotations (§3), and two list methods that answer `-32601` instead of empty lists (§4).
  - **Divergence warning:** on main, `get_info` (`src/server.rs`) enables tools only — no resources, no extensions. The resources + extensions declarations come from the apps lineage (`pax/boudoir-apps-20261209`: `enable_resources()` plus the UI extension in `get_info`, and `src/app.rs`). A rebuild from main silently drops both declarations and the board resource (§6, gap 5).

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: live `prompts/list` and `resources/templates/list` both answer `-32601` (method not found), and the single resource is a fixed URI with no template variables (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — boudoir enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Everything it does is in the era's core surface or the one declared extension.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (boudoir enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** `io.modelcontextprotocol/ui` with `mimeTypes: ["text/html;profile=mcp-app"]`
- **Recommended:** keep, unchanged
- **Why:**
  - Backed live: `resources/list` returns the `ui://boudoir/catalogue-browser` resource with `mimeType: text/html;profile=mcp-app`, and `catalogue_list`'s tool definition carries the `_meta.ui.resourceUri` link to it.
  - Backed in the apps lineage source: `src/app.rs` serves the catalogue browser and `get_info` inserts the UI extension settings.
  - Not backed on main — see the divergence warning above and §6 gap 5.
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter:**

```json
"extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } }
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message` on the probed surface; nothing in `src/server.rs` declares or sends logging.
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (boudoir enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts, and its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
  - Behavioural wart, recorded not hidden: live `prompts/list` answers `-32601` (method not found) instead of an empty list. That is the rmcp default for an unimplemented optional method, but a client probing politely gets an error where an empty list is the honest answer (§6, gap 4).
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (boudoir enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed live: `resources/list` returns exactly one resource (`ui://boudoir/catalogue-browser`, the MCP App catalogue browser, rendered from live catalogue state per its description).
  - No `subscribe` — no resource-update notifications exist.
  - No `listChanged` — the list is one static entry per build; both flags correctly absent.
  - Behavioural wart: live `resources/templates/list` answers `-32601` instead of an empty list (§6, gap 4). The single resource is a fixed URI, so an empty template list is the truthful answer.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter:**

```json
"resources": {}
```

### tools

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: 10 tools served from compiled-in definitions (`tool_definitions()` in `src/server.rs`).
  - No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": {}
```

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server — **10 tools**, and **none carries an `annotations` object at all**. (On the feature branch all 10 now carry the profiles below; verified by live probe of the branch build.)
  - In source, `tool_definitions()` (`src/server.rs`) builds each `Tool::default()` and sets only name, description, and input schema (plus, on the apps lineage, the `_meta.ui` link on `catalogue_list`). No annotation is set anywhere.
  - Every current value below is therefore **unset → spec default**, and the defaults invert reality for nine of the ten tools (see the verdict).
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile** (recommended for the nine reads / pure computations):

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What you enter — the write profile** (recommended for `template_enrol`, the sole write):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

### Reads and pure computations

- **Verdict:** with no annotations set, the spec defaults (readOnly F / destructive T / idempotent F / openWorld T) describe all nine as destructive open-world writes. Every one is in fact a pure read or a pure deterministic computation over server-held catalogue state — the recommended profile (T / F / T / F) is exact for all nine.
- **Why the defaults are dangerous here:** a client that auto-approves read-only tools and gates destructive ones cannot tell `catalogue_list` from `template_enrol`; conversely a client that blocks open-world tools blocks the whole catalogue.

| Tool | readOnly | destructive | idempotent | openWorld | Justification (from the tool definitions and handlers) |
|---|---|---|---|---|---|
| catalogue_list | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Lists catalogue entries (index mode by default; `full` returns summaries); optional `family` filter. Pure read (`src/tools.rs`: `catalogue_list` over `store.entries()`). |
| catalogue_get | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Fetches one enrolled document by id, freeze-verified; pending refused `BDR-PENDING`, tampered refused `BDR-FREEZE`. Verification changes nothing. |
| template_validate | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Validates a supplied document, or an enrolled entry by id, under its family's law and reports its freeze hash. No enrolment, no write (`src/tools.rs`: `template_validate`). |
| template_resolve | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Binds a clothing-family template to a body document; its own description states "Pure and deterministic." Other families refuse `BDR-RESOLVE-UNSUPPORTED`. |
| cookbook_list | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Lists enrolled cookbooks with freeze hash, provenance, label, status. Pure read. |
| cookbook_get | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Fetches one cookbook, freeze-verified, served as data and never executed here; non-cookbook id refused `BDR-FORMAT`. |
| skill_list | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Lists enrolled skill records. Pure read. |
| skill_get | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Fetches one skill record, freeze-verified, served as data; non-skill id refused `BDR-FORMAT`. |
| link_catalog | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | The cross-server link map, freeze-verified, optional `kind` filter. Its description states it plainly: "Descriptive only — a link grants no authority and performs no call." Closed domain despite naming other servers: it reads link records, it does not reach them, so openWorld F is correct. |

### Writes

- **Verdict:** one write on the whole surface. Its recommended profile is the ordinary additive-write profile; the spec defaults get its destructiveness and openness wrong in the other direction from the reads.

| Tool | readOnly | destructive | idempotent | openWorld | Justification |
|---|---|---|---|---|---|
| template_enrol | unset → F (keep **F**) | unset → T → **F** | unset → F (keep **F**) | unset → T → **F** | Governed enrolment: validates the document, computes its freeze hash, and enters it in the catalogue (`src/catalogue.rs`: `Store::enrol`, the surface's only `&mut Store` path, with snapshot/rollback on failure). Additive only — an already-enrolled id is refused as a duplicate, never overwritten; a pending slot of the same id and family is fulfilled, which is completion, not destruction. Not idempotent: a blind retry hits the duplicate refusal, and that refusal is information the caller must see. Requires provenance (`BDR-PROVENANCE`) and a Bloch content label. |

- **openWorld F is correct for all 10:** boudoir interacts only with its own catalogue store. Even `link_catalog`, which *names* other servers, performs no call to them.

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server return `-32601` (method not found) for both `prompts/list` and `resources/templates/list`.
  - The single resource is a fixed URI (`ui://boudoir/catalogue-browser`) with no template variables.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-miss worth recording:**
  - `catalogue_get`'s `id` argument (and the `cookbook_get` / `skill_get` ids, and `catalogue_list`'s `family` filter) are chosen from server-held sets — the catalogue's own ids and the seven families — which *look* like completions candidates.
  - But completions do not apply to tool arguments — only to prompt arguments and resource-template variables.
  - If boudoir ever grows prompts (e.g. a "find-template" prompt taking a family argument), that argument becomes the first real candidate, completing from the family list in `catalogue_list`'s description.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — boudoir serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "find-template" },
      "argument": { "name": "family", "value": "clo" } } }

← { "result": { "completion": {
      "values": ["clothing"],
      "total": 1, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding (pre-landing; cured on the feature branch — `outputSchema`
  10/10 and `structuredContent` on every success result, live-probed):**
  - No tool declares an `outputSchema` (live `tools/list`: 0 of 10).
  - No tested call returns `structuredContent`: live `catalogue_list`, `cookbook_list`, and `skill_list` calls return a single text block only (result keys: `resultType`, `content`, `isError`).
  - In source, `call_tool` (`src/server.rs`) serialises every success payload as pretty-printed JSON **text** (`ContentBlock::text(serde_json::to_string_pretty(&payload))`). The payloads are already structured values in `src/tools.rs` — they are flattened to text at the envelope, exactly where a `structuredContent` copy would cost nothing.
- **Recommendation:** return `structuredContent` alongside the text and declare `outputSchema` for the candidates below — the shapes are stable, self-describing, and already pinned by the handlers' return values.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — catalogue_list** (the routing surface every caller uses first)
  - Envelope and index-mode entry fields observed live (279 entries at probe time; the count is data, not shape).
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "count": { "type": "integer" }, "entries": { "type": "array", "items": { "type": "object", "properties": { "id": { "type": "string" }, "family": { "type": "string" }, "format": { "type": "string" }, "content_label": { "enum": ["nsfw", "nsfw-pure", "sfw"] }, "status": { "type": "string" } } } } }, "required": ["count", "entries"] }
```

  - The `full` mode and the sibling list tools (`cookbook_list`, `skill_list`, `link_catalog`) share the `{count, entries}` envelope; their entry summaries add `sha256`, `provenance`, and `pending_source` (the `entry_summary` shape in `src/tools.rs`).

- **Candidate 2 — catalogue_get / cookbook_get / skill_get** (the freeze-verified fetch)
  - Shape per `catalogue_get`'s handler return in `src/tools.rs`; the document body itself stays an open object — it is the template, governed by its family's own format law, not by this schema.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "family": { "type": "string" }, "format": { "type": "string" }, "sha256": { "type": "string" }, "content_label": { "enum": ["nsfw", "nsfw-pure", "sfw"] }, "provenance": { "type": "object" }, "document": { "type": "object" } }, "required": ["id", "sha256", "document"] }
```

- **Candidate 3 — template_validate** (the verdict is the product)
  - Shape per the handler's two return forms in `src/tools.rs`.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "format": { "type": "string" }, "family": { "type": "string" }, "freeze_sha256": { "type": "string" }, "valid": { "const": true } }, "required": ["id", "freeze_sha256", "valid"] }
```

- **Candidate 4 — template_enrol** (the receipt callers file against)
  - Shape per `template_enrol`'s handler return (`status: "enrolled"` plus the enrolment outcome in `src/tools.rs`); field set to be pinned from that return at implementation time.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "id": { "type": "string" }, "family": { "type": "string" }, "format": { "type": "string" }, "sha256": { "type": "string" }, "status": { "const": "enrolled" } }, "required": ["id", "status"] }
```

- **Candidate 5 — template_resolve** (the resolved document)
  - The return is the resolved document itself (`resolved-garment/1` | `resolved-hair/1`, per `garment::resolve` in `src/tools.rs`).
  - Declare a loose envelope schema (an object whose `format` names the resolved format) rather than pinning garment fields here — the garment formats have their own law in `FORMATS.md`, and duplicating it in an `outputSchema` invites drift.
- **What stays text: error results, deliberately.**
  - A refusal is a sentence with a name (`BDR-PENDING`, `BDR-FREEZE`, `BDR-PROVENANCE`, `BDR-FORMAT`, `BDR-RESOLVE-UNSUPPORTED`), returned as `isError` content carrying the stable code as compact JSON (`src/server.rs` failure taxonomy).
  - Forcing it into a schema would spend the schema budget where no client needs machine shape.
  - The `isError` flag already carries the machine-readable part.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. No annotations on any of the 10 tools. — LANDED on
  `pax/boudoir-mcp-features-20261211` (annotations 10/10, live-probed).**
  - The highest-leverage gap: spec defaults (readOnly F / destructive T / openWorld T) present nine pure reads and computations as destructive open-world writes, indistinguishable from `template_enrol`, the surface's only write.
  - A client applying the spec's defaults-plus-hints logic will gate the catalogue browser's reads as if they enrolled templates — or, worse, learn to ignore the hints on this server entirely.
  - Fix: set the two §3 profiles in `tool_definitions()` (`src/server.rs`). Declaration only, no behaviour change.
- **2. `instructions` is a single 977-char line. — LANDED on the feature
  branch (§1 redraft wired; live: 1,454 chars, first line 202).**
  - The string exists and its content is sound, but its first line is 977 chars — over the 250-char first-line ceiling, so a deferred-client truncation cuts it mid-rule.
  - Fix: replace the `INSTRUCTIONS` const with the §1 redraft (1,454 chars total, first line 202). Draft only in this doc; landing it is a code act on its own commission.
- **3. `outputSchema` declared on 0 of 10 tools, and no `structuredContent` on any result. — LANDED on the feature branch (10/10 declared; `structuredContent` mirrored at the wrapper and byte-equal to the text payload on every probed call).**
  - Every success payload is already a structured value in `src/tools.rs`, flattened to pretty JSON text in `call_tool`.
  - Fix: attach the payload as `structuredContent` in the `call_tool` wrapper and declare the §5 schemas, `catalogue_list` and the fetch trio first. Pure envelope work against existing behaviour.
- **4. `prompts/list` and `resources/templates/list` answer `-32601` instead of empty lists. — LANDED on the feature branch: the era guard forwards both methods and the handler returns empty lists; the root cause was the guard's forward list, not only the handler.**
  - The server has no prompts and no resource templates; an empty list is the truthful answer, and an error reads as a broken server to a probing client.
  - Fix: implement both list methods returning empty lists in the handler. No capability declaration changes — `prompts` stays undeclared; this is about the methods' manners, not a new surface.
- **5. DIVERGENCE — the installed 0.19.0 surface is not reproducible from main. — CARRIED, not cured by the feature lane (per its work order). Updated state, verified firsthand 2026-12-11: the lineage half is cured on main — origin/main (5b8ef64) now contains the Apps merge (0.19.0, `src/app.rs`, resources + UI extension) and the catalogue-index mode via the 2026-12-10 fleet main sweep, so current main reproduces the installed surface's declarations. What remains carried: the installed `/opt/boudoir` binary predates the feature branch, and `server.json` still carries the 0.18.0 version note — an /opt refresh and identity restamp are a landing act, not this lane's.**
  - The installed build carries the catalogue-browser App (resources + UI extension declarations, `src/app.rs`, the `_meta.ui` link on `catalogue_list`) and `catalogue_list`'s `mode` argument (index/full). On main (0.17.1), `get_info` enables tools only, there is no `src/app.rs`, and `catalogue_list` has no `mode`.
  - The Apps parts exist on `pax/boudoir-apps-20261209` and the index mode on `pax/catalogue-index-mode-20261208` (0.18.0); neither lineage is main.
  - A rebuild from main silently drops the extensions declaration, the board resource, the `_meta.ui` link, and the index mode while the card and specs keep advertising 0.19.0.
  - Fix (outside this doc's scope): land or explicitly supersede those lineages on main, so the tree of record can reproduce the surface of record.
- **Everything else probed needs no work:**
  - The capability declarations (extensions, resources, tools) as the installed build returns them
  - The absence of completions, experimental, logging, and prompts declarations
  - The refusal taxonomy (`-32602` for params failures, named `BDR-*` `isError` content for domain refusals)
