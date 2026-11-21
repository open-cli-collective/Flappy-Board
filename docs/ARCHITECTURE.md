# Backend and display contracts

The application consists of a reusable Rust library, a small Tauri 2 host, and the existing browser renderer. The native host owns the process and windows; the Rust library owns content and playback decisions. Providers never run inside a render callback.

| Layer | Responsibility |
| --- | --- |
| `crates/almanac-core/src/registry.rs` | Shared channel definitions, adapters, feed dependencies, capabilities, and provider metadata. |
| `crates/almanac-core/src/providers.rs`, `alerts.rs`, `earthquakes.rs`, `aircraft.rs`, `route.rs` | Fetch and validate provider responses; normalize units, times, event identities, and optional listed routes. |
| `content.rs`, `pack.rs` | Compose bounded display copy from cached data, local calculations, or verified local records. |
| `scheduler.rs` | Ordered rotation, dwell, pause, interruption admission, snapshot restoration, deduplication, and transition acknowledgments. No I/O. |
| `polling.rs`, `store.rs`, `aircraft_history.rs` | Rolling request budgets, backoff, SQLite cache, daily selections, interrupt starts, and full daily aircraft history. |
| `runtime.rs` | Coordinate provider work, prepared cards, controls, and display revisions. |
| `src-tauri/src/main.rs` | Host the native windows, invoke commands, and emit snapshots. |
| `display.js`, `board.js`, `core.js`, `visuals.js` | Receive presentations, validate/layout graphemes, animate cells, and acknowledge completion. |

Provider calls run asynchronously outside the playback mutex. A 250 ms native tick drives the state machine; it does not redraw the board on every tick. Each provider has at most one owned request in flight. Requests have bounded timeouts and response sizes. SQLite lives in the native host; the system webview uses its own rendering processes.

## Channel registry and controls

`registry.rs` is a static Rust inventory. Each `ChannelDefinition` supplies a stable ID, display name, source, feed dependencies, adapter, and optional test action. Adapters distinguish generated composers, curated records, live aircraft, test-only space cards, and planned channels. Registration does not load plugins or discover files, and a planned entry does not implement its feed.

`Config::default` derives its ordinary channel list from the registry, enabling only implemented entries. Validation requires unique registered ordinary IDs; interrupt IDs belong to `interrupts`, not `channels`. An explicit `channels` list retains its subset and order. `Runtime::compose` invokes registered generated composers and `Pack` selections, then applies that configured order and dwell. `Pack` derives accepted kinds, daily selection iteration, and audit counts from curated registrations; date-specific eligibility rules remain in `pack.rs`.

`control_state.channels` contains the configured ordinary rows followed by registered interrupts, currently Aircraft and Space passes. Each row provides `id`, `name`, `kind`, `source`, `enabled`, `available`, `status`, `detail`, and `capabilities`. Availability describes current content or feed readiness separately from the session's enabled state. The frontend renders the supplied names, sources, statuses, and reasons without maintaining its own channel inventory.

| Capability | Controls behavior |
| --- | --- |
| `toggle` | Enable or disable implemented channels for the current session. Planned channels and Space passes have no live toggle. |
| `testAction` | Optional registered command for a labeled sample interrupt. The frontend creates test buttons and the runtime dispatches actions from this metadata. |
| `history` | Show saved aircraft history and export controls, even when Aircraft is off. |

Provider names, links, and attribution come from `registry::FEEDS`, filtered by the inventory's feed dependencies. The runtime adds each provider's configured interval, request cap, and rolling usage. Existing adapters and background refresh paths still perform the work; the registry introduces no new live feeds.

## Two backend content forms

Ordinary composers implement the existing interface:

```rust
pub trait Channel: Sync {
    fn id(&self) -> &'static str;
    fn compose(&self, context: &Context<'_>) -> Option<Card>;
    fn candidates(&self, context: &Context<'_>) -> Vec<Card>; // default: compose as zero/one item
    fn repeat_after_ms(&self) -> Option<i64>; // default: no per-item rotation history
}
```

`Context` supplies the current time and references to cached location, weather, NWS alerts, and earthquakes. Returning `None` means the channel is currently unavailable and should skip. Curated records use `Pack` to choose and persist one daily item, then produce the same `Card` form.

The serialized contracts use camelCase:

| Contract | Fields |
| --- | --- |
| `Message` | `id`, `lines: string[]`, and optional styled-cell overrides in `cells`; empty strings preserve deliberate blank rows. |
| `Card` | `channelId`, `itemId`, `parts: Message[]`, `dwellMs`, `validOn: string \| null`, and optional `validUntilMs` (Unix milliseconds). `validOn` is a home-local ISO date for date-specific cards. |
| `Interrupt` | `kind: "aircraft" \| "space"`, `eventId`, `validUntilMs`, `score`, `eventAtMs`, `card`, and optional typed `aircraft` observation metadata. Times are Unix milliseconds. |

Static and dynamic ordinary channels share the prepared `Card` contract. Provider-specific parsing stays in its adapter. Interrupts add identity and expiry to the same card format. `score` is provider metadata; it does not reorder the FIFO. Only aircraft and space have an interrupt path.

Styled cells use `{ "at": { "x": 0, "y": 0 }, "value": { "text": "W", "textColor": "#ffcb69" } }`. The backend applies word-of-the-day styling after pagination: it centers the decorated word row, adds sparkle glyphs, and gives the word gold glyph overrides at the final cell coordinates. The renderer remains unaware of editorial channel types.

## Display schema 1

Tauri emits `board-snapshot` events and returns the same envelope from `display_ready`:

| Field | Meaning |
| --- | --- |
| `schemaVersion` | Currently `1`. |
| `revision` | Increasing runtime revision, including control changes. |
| `display` | Startup appearance and transition configuration. |
| `frame` | A `Presentation`, or `null` for a black board. |
| `paused`, `demo` | Playback state and explicit fixture-mode indicator. |
| `credit` | Short provider attribution for the current frame. |

A `Presentation` contains `sequence`, `channelId`, `itemId`, zero-based `part`, total `parts`, `dwellMs`, `message`, and `kind` (`ordinary`, `aircraft`, or `space`). Sequences start at 1. A new control revision can retain the same sequence, so pause/status changes do not replay the animation.

The display subscribes before calling `display_ready`, ignores older revisions, and invokes `transition_complete(sequence)` only when that presentation settles. A matching first acknowledgment starts that part's dwell. The first visible part of a real interrupt records one durable start; a real aircraft also saves its observation and displayed card as the first-shown history snapshot. Later parts never consume another quota slot or replace that snapshot. Stale acknowledgments do nothing. The default watchdog is three seconds: a two-second animation ceiling plus one second for delivery. Missing acknowledgments resend ordinary content or restore the saved ordinary card. An interrupt never acknowledged consumes no quota; a timeout on a later part retains its already-recorded start.

The board receives prepared text and appearance only. ZIP, coordinates, cache contents, provider URLs containing location, and diagnostic messages stay outside this envelope. Native command guards separate the board window from the administrative controls window. The board's `playback` command accepts only `previous`, `pause`, `resume`, and `next`, then returns and emits the authoritative snapshot. Provider-facing requests necessarily use the configured approximate location.

The board's hover bar includes a labeled Channels button, available through pointer, keyboard focus, and touch. It and the `C` shortcut share one guarded `open_controls` handler with plain-text error feedback. Opening controls does not wait for a first presentation or change playback, so it remains available while starting, paused, or all-off.

## Playback and durability

Each configured, eligible ordinary channel gets one visit per cycle. Parts have independent full dwells. Catalog refreshes affect future visits without rewriting a visible snapshot. Disabled or date-invalid content is replaced at a safe transition boundary.

Real events and test requests enter one FIFO, capped at 256 pending events. Provider polls append unseen identities and refresh an existing pending snapshot without moving its position. Missing entries in a later poll remain queued until they expire; disabled real-event kinds, expired cards, active duplicates, and already-shown identities are discarded. When full, the queue keeps its older arrivals while still accepting updates to existing entries.

An interrupt saves one ordinary snapshot, including its current part and cursor. No interrupt preempts another, including test requests and space events. Every part receives a full dwell before the FIFO advances to the next event. The saved ordinary snapshot survives the whole chain and returns for its full configured dwell when the queue drains; its first ten seconds are protected from new interruptions. If the queue head is blocked by a configured quota or cooldown, ordinary playback resumes while the queue retains that head's place.

Real starts default to at most 24 combined interrupts and 20 aircraft per rolling hour, with no additional aircraft cooldown. All limits remain configurable. Aircraft identities deduplicate for 24 hours; space pass identities remain in durable history. Test requests share the queue but neither spend real-event quota nor alter live history, and can exercise a kind whose real provider is disabled. Polling and history collection continue during an active interrupt, cooldown, or exhausted hourly display quota; independent provider request limits still apply.

Pausing preserves dwell and recovery time, discards pending events, and rejects new real or test interrupts. A transitioning interrupt is canceled on pause; a settled interrupt freezes in place. Previous and next navigate individual ordinary parts while preserving pause, wrapping between channels. Either action during an interrupt immediately restores the saved ordinary part.

An empty ordinary catalog means all-off in the runtime: it clears saved content and candidates, then blanks after any current transition settles. The runtime supplies a neutral fallback card when implemented ordinary channels are enabled but unavailable. Planned entries are excluded from this enabled check, even when an older configuration marks them enabled; they cannot keep the board or polling active by themselves. Display reconnect and detected sleep restart ordinary playback with a fresh dwell, retaining pause, durable quotas, and daily choices.

SQLite stores normalized cache snapshots, daily selections, interrupt starts, daily aircraft observations, and provider budget state. Request claims use an immediate SQLite transaction **before** dispatch, so concurrent application/CLI processes sharing the database, failed requests, and restarts cannot reset the request allowance. Late responses preserve newer claims and longer backoff. Polling stops if a claim cannot be saved. A failure to save interrupt starts disables real interrupts for the session; an aircraft archive failure stops aircraft display and collection. Both are reported in controls. Demo mode uses separate in-memory state.

Every in-flight aircraft refresh has an acceptance flag. Pause, all-off, disabling Aircraft, reconnect, and sleep recovery revoke it while retaining the request's budget charge, so a later response cannot restore discarded observations or add them to the archive. Aircraft's session toggle updates its interrupt policy and clears pending live observations when switched off. Switching it back on cannot accept the old request's result; future polls still respect their request budget. Accepted batches receive local route enrichment, are archived in one transaction, and then are paginated and offered to the display queue. Display quotas, identity deduplication, and queue capacity do not exclude observations from history.

## Ordinary event feeds

NWS uses point-filtered `api.weather.gov/alerts/active` with an identifying User-Agent. Its normalized snapshot is tied to the exact cached location. Only Actual/Public Alert and Update messages are eligible; reference chains suppress superseded or canceled messages. Tests/exercises, expired records, and incomplete or paginated responses do not become board content. A fresh empty result clears the channel. Cards show the official event and validity time, preserving WATCH/WARNING/ADVISORY and omitting home-area lists, headlines, and boilerplate. The default cadence is ten minutes, capped at 144 requests per rolling day; cached responses expire after 15 minutes.

USGS uses the global `all_week.geojson` summary without transmitting home coordinates. Local selection requires magnitude 2+ within 300 km, magnitude 4.5+ within 1,500 km, or magnitude 6+ worldwide, within seven days. It rejects other event types and invalid identity, magnitude, time, or coordinates. Candidates begin in recency, proximity, and magnitude order. Cards retain the event ID across revisions and display magnitude, event place, roughly two-significant-figure distance and direction from home, optional depth, and local-calendar age. The default cadence is 15 minutes with 96 requests per rolling day; both source generation and fetch times must be less than one hour old.

These feeds use independent `budget:alerts` and `budget:earthquakes` records and cached snapshots. Refresh selection skips a provider in cooldown or backoff and proceeds to the next due provider. A missing location can delay local composition without blocking the global USGS download. The CLI `refresh` can process all four ordinary request types: location, alerts, weather, and earthquakes. Failed refreshes preserve still-usable snapshots; disabled channels make no new requests. Ordinary provider work continues while playback is paused.

Generated event channels supply `candidates` and `repeat_after_ms` through their registered adapter. The runtime fits their cards to the configured grid and gives the scheduler one ordered channel slot plus an `OrdinaryPool`. At a new visit the scheduler selects the least recently shown eligible item, with stable source order as the tie-break. NWS cycles one message per visit; earthquakes cannot repeat within two hours. If every eligible event is resting, another ordinary channel plays, or the neutral fallback appears when it is the only enabled channel.

The first accepted acknowledgment of a visit records `(channel_id, item_id, shown_at_ms)`. Subsequent parts and restoration after an interrupt retain the visit marker and do not record again. The runtime persists this history under `history:ordinary_events`; entries older than seven days are pruned. Preview/test interrupts do not affect it. Active and saved cards must still exist in their source pool and remain before `validUntilMs`, but repeat cooldown never invalidates the visit already in progress. Cancellations and expiry take effect at the next safe rendering boundary, including while paused. Neither NWS nor earthquakes enters the interrupt queue.

## Listed-route cache

`RouteCache` uses a separate WAL database at `config.database.with_extension("routes.sqlite3")`. The default refresh interval is six hours with 12 reserved request slots per rolling day, stored under `budget:vrs_routes`. `Store::claim_budget_requests` atomically reserves all three possible requests before dispatch: one GitHub latest-release check and the exact compressed routes and airports assets. Insufficient allowance skips the whole refresh. An unchanged release uses only its metadata request but retains all three reserved slots.

The release downloader validates asset identity, size, and publication time. Bounded decompression and SQLite import run outside the runtime mutex. An atomic transaction replaces airports, routes, and metadata together; malformed imports roll back to the previous cache. Metadata records release identity, publication time, download time, last check, and indexed row counts. A lookup uses one read transaction and suppresses data more than seven days past publication. It accepts only an unambiguous two-airport listing with valid endpoints and a plausible geographic match for the observation. No callsign or aircraft position leaves the app for route lookup.

Route lookup applies to all qualifying candidates, including aircraft blocked from display. A completed cache refresh can enrich an existing observation at the same timestamp; normal history writes update its latest metadata/card while preserving its first sighting and any shown snapshot. Aircraft cards use `LISTED` for accepted routes. Missing, stale, ambiguous, multi-leg, and implausible listings have no route line.

## Daily aircraft archive

`AircraftObservation` carries explicit `eventId`, `observedAtMs`, `timezone`, optional `callsign`, `registration`, `aircraftType`, `source`, and `category`; validated `latitude`, `longitude`, and `distanceNm`; optional `altitudeFt`, `altitudeDatum`, `groundspeedKnots`, `trackDegrees`, and `listedRoute`. Numeric fields retain provider precision before display rounding. The existing `ListedRoute` nested fields retain their snake_case serialization. Observation data stays out of the board presentation.

The `aircraft_history` table has one row per `(local_date, timezone, event_id, callsign)`, using the observation time converted to its IANA time zone. A batch updates the latest observation and source card without changing `firstSeenAtMs`; older observations cannot replace newer ones. Equal-time enrichment is allowed for normal archive writes. The first matching real-aircraft acknowledgment uses metadata held by the active scheduler event to save `shownAtMs`, `shownObservation`, and `shownCard`. It cannot replace an existing first-shown snapshot or overwrite an equal-time source card with the paginated display card. Shown status therefore refers to a real settled presentation, including when it occurs after local midnight.

`Store::aircraft_history(date)` requires a valid `YYYY-MM-DD` date and returns every matching row ordered by first sighting. The camelCase response contains `formatVersion: 1`, `date`, `entries`, `totalCount`, `shownCount`, and `notShownCount`. Entries contain `firstSeenAtMs`, `lastSeenAtMs`, `observation`, `card`, and the three nullable shown fields. The archive has no automatic retention cleanup and remains independent of the scheduler's 24-hour identity history. Old start-only records are not backfilled, and test/demo events have no live observation metadata.

Controls-only Tauri commands `aircraft_history` and `export_aircraft_history` expose browsing and export without changing playback. Export writes the whole date to a temporary file, syncs it, and replaces `history/YYYY-MM-DD.json` beside the main database. The `almanac aircraft-history CONFIG YYYY-MM-DD` CLI prints the same JSON without provider polling. The backend supplies the observer's current local date once the configured location is valid. Controls waits for that date before its one automatic load, keeps manual date selection available, and preserves a date chosen before location resolution completes.

## Add a channel

1. For local/cached content, implement `Channel` and add its generated adapter to `registry::CHANNELS` with its stable ID, name, source, and dependencies. For a new curated kind, register `Adapter::Curated` and add verified records; add a selection rule only if its eligibility differs from the existing policies. Another record of an existing kind only needs a content-pack update. Explicit configuration lists must include a new ordinary channel to use it.
2. If it needs a feed, add its metadata to `registry::FEEDS`, a validated adapter, and a cached normalized model. Give that provider an independent request budget and background refresh path. `compose` must remain independent of network I/O.
3. Return bounded, edited `Card` parts with stable item/message IDs. Set `validOn` when yesterday's copy becomes invalid at the home date change. Ordinary and aircraft cards pass through backend word wrapping and pagination for the explicitly configured grid; existing part boundaries are retained. Every interrupt part receives its own dwell, while the event spends only one real-start quota slot.
4. Add fixture tests for missing fields, time/units, privacy, and card bounds. Registry checks cover unique IDs, dependencies, adapter identity, and test actions; controls tests exercise backend-supplied inventories and capabilities. Run the renderer checks for any new glyphs. Ordinary providers must not manufacture `Interrupt` values.

The existing contract supports more composers without teaching the frontend each provider's schema. Channel discovery remains explicit Rust registration; there is no dynamic plugin or filesystem discovery.

Appearance remains startup configuration. Live configuration-file reload, preview, orbital propagation, a complete editorial corpus, and the remaining ordinary composers are future work. The optional Node HTTP/SSE adapter stays independent of these Rust contracts.
