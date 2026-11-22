# Flappy Board

A local split-flap display for a large screen. The Rust backend selects content, schedules rotation and interruptions, caches data, and limits provider requests. A Tauri 2 app hosts the existing JavaScript renderer in a fullscreen native window.

This is the first runnable backend slice. It does **not** implement the complete Ambient Almanac handoff.

## Run the desktop app

Install a current stable Rust toolchain and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/). macOS is the initial development target. The native build copies its web assets automatically; it does not require npm or a frontend framework.

From the repository root:

```sh
mkdir -p .local
cp -n almanac.example.json .local/config.json
```

In the copied file, choose `display.rows` and `display.columns`, and set `location.postalCode` to your five-digit US ZIP **as a string**, keeping leading zeroes. The example chooses 6×22; the product has no implicit grid size. Leave `contentPack` as `null` to use the seven bundled records. `.local/` is ignored by Git.

```sh
FLAPPY_CONFIG="$PWD/.local/config.json" cargo run -p flappy-board
```

The app opens fullscreen without window decorations. With the board focused:

| Key | Action |
| --- | --- |
| `C` | Open the separate Channels window |
| `F` | Enter fullscreen |
| `Escape` | Leave fullscreen |
| `Q` | Quit the app |

Move the pointer over the board to reveal previous, pause/play, next, and **Channels** buttons near the bottom. They fade after inactivity away from the buttons; keyboard focus and touch also make them available. **Channels** and `C` open the same window, including while the board is starting, paused, or blank. The arrows move one message part at a time, wrapping through the available channels, and preserve pause. During an interrupt, either arrow restores the interrupted message.

The Channels window lists your configured ordinary channels in their configured order, followed by Aircraft and Space passes. Each row shows its backend-provided name, source, status, and reason. Only implemented channels can be toggled; Space passes offers a labeled test card and has no live feed. Aircraft supports session on/off, a test card, and saved history by date with JSON export. Turning Aircraft off stops collection and discards pending observations, including results arriving from a request already in flight; saved history remains available. Previous/next and pause/resume are also available here. Toggles affect the current session; edit the configuration and restart for lasting changes. Channel preview is not implemented.

Closing the board window or stopping the foreground process also stops playback and owned polling.

Without `FLAPPY_CONFIG`, the app reads an existing `config.json` in Tauri's application configuration directory. A missing configuration or missing dimensions produces a startup error; the app does not choose a grid automatically. Database and custom content-pack paths resolve relative to that configuration file. An unset ZIP produces a neutral slate until configured; setup details stay in controls. Appearance and transition preferences are loaded at startup.

For an offline playback demonstration:

```sh
FLAPPY_CONFIG="$PWD/almanac.demo.json" cargo run -p flappy-board
```

Demo cards carry an explicit label and use an in-memory database. They do not populate live caches or interrupt history.

## What works today

| Content | Current implementation |
| --- | --- |
| `nws_alerts` | Active National Weather Service messages for the home area, with the event name and local end time. Multiple messages rotate fairly as ordinary content; cancelled, replaced, expired, or stale messages disappear. An empty response skips this channel. |
| `home_weather` | Live Open-Meteo current conditions, feels-like temperature, wind, and up to three upcoming hourly forecasts, normally on one 6×22 page. An icon plus a short label for current conditions, icons for the forecast hours, and the reading's time instead of feels-like when the observation is over an hour old. Sun/Moon and precipitation detail remain unfinished. |
| `earthquakes` | USGS earthquakes from the past seven days: magnitude 2+ within 300 km, 4.5+ within 1,500 km, or 6+ worldwide. Shows magnitude, location, approximate distance/direction from home, optional depth, and broad age. Each stable event ID waits two hours before repeating. |
| `date_math` | Local, checked arithmetic tied to the home date. Skips dates without a qualifying result. |
| `word_of_day`, `met_object` | Local daily selections with persistent history. The word card uses a gold word and sparkles. Bundled corpus: **4 words and 3 Met objects**. `met_object` is **off by default**: museum objects are visual and read as catalog text on the board. Enable it in `channels` to try it. |
| `science_history`, `century_history` | Date-selection engine implemented, including leap dates and the rolling century target. **No history records are bundled**, so these channels skip. |
| Aircraft interrupts | Live ADSB.lol observations within 40 nautical miles, including general aviation and other airborne categories. Shows ✈️ with the available callsign and type, an optional locally cached VRS listed route, altitude, speed with a direction-of-travel arrow, registration, and the observation time. Every qualifying observation contributes to daily history, whether shown or not. |
| Space interrupts | FIFO scheduling and test-control behavior only. No orbital-data adapter or pass prediction yet. |
| Remaining seven ordinary channels | Planned registry entries without adapters or live toggles: `city_weather`, `daylight_ledger`, `daylight_twin_shadow`, `natural_events`, `planetary_vitals`, `solar_darkness`, `motion_celestial`. |

See [example board outputs](examples/outputs.md) for before/after frames of the weather and aircraft cards across a range of inputs.

Ordinary cards follow the configured channel order and default to 45 seconds per part after the animation settles. Real and test interrupts share a bounded FIFO: an active interrupt finishes every part before the next event starts. Each part gets its own 45-second dwell, and each real event counts against the display limit once. When the chain ends, the exact interrupted ordinary part returns for a fresh dwell, with ten seconds protected from another interruption. Pausing freezes the remaining dwell and blocks real and test interrupts; pending events and arrivals while paused are discarded. Turning off every implemented ordinary channel produces a black board; enabled but unavailable implemented content produces a neutral slate. Planned entries cannot keep an otherwise disabled board awake, even if an older configuration marks them enabled. Local astronomy and its daylight fallback are still pending.

The registry has eight implemented ordinary channels and seven planned channels. NWS alerts and earthquakes take ordinary turns. Selection history is saved after the renderer acknowledges the first displayed part, so restarting preserves fair alert rotation and the earthquake repeat limit. Updated earthquake magnitude or depth keeps the same event identity. Empty or unavailable feeds skip their turn; they never produce an all-clear message. Alert snapshots expire after 15 minutes; earthquake snapshots expire after one hour, measured from both feed generation and download. These limits also expire displayed and interrupted cards.

Board dimensions are **required configuration**, and the board scales to fit the window. The almanac content supports 6–16 rows and 22–64 columns, up to 1,024 cells. The live local configuration and example stay at 6×22; wider 8×32 and 8×40 layouts are preview experiments only. Rust wraps ordinary and aircraft content at word boundaries and splits it into parts without clipping; each part gets its own dwell. Some starter editorial items therefore take three parts on 6×22 (135 seconds at the default dwell). Backend-prepared cell styling gives the word-of-the-day title gold glyphs and sparkles through the renderer's `textColor` support. Flap sequences use a configurable glyph cycle and `maxFlips` (1–10), with a maximum two-second animation. Audio is not implemented.

Display copy omits prose periods and commas, and uses `&`, `+`, or dashes when they make a phrase clearer or shorter. Slashes have no surrounding spaces; temperatures use compact units such as `64F/18C`. Meaningful punctuation in times, decimals, names, and identifiers stays intact; source metadata is unchanged.

## Request budgets

These defaults are application limits, independent of display dwell:

| Provider work | Normal interval | Maximum requests in a rolling 24 hours |
| --- | --- | --- |
| Resolve ZIP | Once successfully cached; retry no sooner than 30 minutes | 4 |
| NWS alerts | 10 minutes while enabled | 144 |
| Home weather | 30 minutes | 48 |
| USGS earthquakes | 15 minutes while enabled | 96 |
| Aircraft | 60 seconds while the display is ready, playback is unpaused, aircraft is enabled, and an implemented ordinary channel is enabled | 1,440 |
| Optional VRS route cache | 6 hours; latest release check and up to two bulk downloads | 12 reserved request slots; 3 reserved per refresh |

Override them with `providers.location`, `providers.alerts`, `providers.weather`, `providers.earthquakes`, `providers.aircraft`, and `providers.routes`, each containing `intervalSeconds` and `maxRequestsPerDay`. NWS intervals must be 300–86,400 seconds; location/weather/earthquake/route intervals must be 900–86,400 seconds; aircraft intervals must be 30–86,400 seconds. Each provider has its own saved budget, backoff, and cache. Claims are saved before network work, survive restart, and include failed attempts. `Retry-After` can lengthen the wait. Ordinary weather, alert, and earthquake feeds still refresh while playback is paused; disabling their channels or exiting stops further requests.

The default display quotas allow 20 aircraft starts and 24 combined interrupt starts per rolling hour, with no additional aircraft cooldown. Custom limits and cooldowns remain available. Polling and history collection continue during interrupts, cooldowns, and exhausted display quotas; the independent provider request budget still applies. Accepted positions must be no more than 180 seconds old; queued observations expire 15 minutes after their source observation time. These are regional sightings, and their displayed observation time remains unchanged while they wait.

Route metadata comes from the latest [ADSB.lol VRS release](https://github.com/adsblol/vrs-standing-data/releases), downloaded into a separate local SQLite cache. All callsign and position matching happens locally. A refresh reserves all three possible request slots before network work; an unchanged release needs only its metadata request but keeps that reservation. Routes published more than seven days ago, ambiguous or multi-leg listings, and geographically implausible pairs produce no route line. Displayed pairs are labeled `LISTED` and do not establish a live flight plan. The default configuration uses public providers without account credentials. Paid providers and billing integration are not implemented. See [provider behavior and terms](PROVIDERS.md).

## Aircraft history

Controls includes a date picker, shown/not-shown status, full observation details, and JSON export. History keeps one entry per local date, time zone, aircraft identity, and callsign. Later polls update the latest observation and source card while preserving the first sighting. The first acknowledged display saves its own immutable observation, card, and shown time, even when a newer poll is already on file.

History records every qualifying aircraft returned by successful polls, including entries omitted from the display by quotas, deduplication, or queue capacity. It preserves validated coordinates, distance, unrounded reported altitude, speed in knots, track in degrees, optional identity fields, and the accepted listed route. Collection stops while paused, with aircraft or all implemented ordinary channels disabled, or when the app is closed; it is a record of the app's polling coverage. Earlier display-start records do not contain enough information to reconstruct this archive and are not backfilled. Test cards and demo playback create no live history.

The archive persists independently of the scheduler's 24-hour identity history and has no automatic deletion. Controls exports the selected date to `history/YYYY-MM-DD.json` beside the configured database, replacing that date's previous export. The CLI command below prints the same complete daily JSON to standard output without polling providers.

## CLI and checks

```sh
cargo run -p almanac-core --bin almanac -- check .local/config.json
cargo run -p almanac-core --bin almanac -- refresh .local/config.json
cargo run -p almanac-core --bin almanac -- content-audit content/seed.json 2026
cargo run -p almanac-core --bin almanac -- aircraft-history .local/config.json 2026-10-12
cargo test --workspace --locked
node --test core.test.cjs display.test.cjs index.test.cjs controls.test.cjs server.test.cjs
```

`check` inspects cached/local state. `refresh` processes up to four due ordinary-provider requests: location, NWS alerts, home weather, and USGS earthquakes, within the same request budgets. It does not force a request through a cooldown. Their JSON includes administrative controls data, including the configured ZIP. The board payload is separate. `content-audit` reports ready counts, date coverage, century-target coverage, and validation status.

Open `browser-tests.html` in a current browser for renderer and lifecycle checks. Normal Rust tests use fixtures; live-provider tests are ignored unless explicitly requested. See [PROVIDERS.md](PROVIDERS.md) for those commands.

Native 6×22 checks on October 13, 2026 displayed a real public-point NWS Flood Warning in an isolated database and the home's live M6.7 Central Mid-Atlantic Ridge earthquake; both display acknowledgments persisted. The empty home NWS response correctly showed **No active alerts** in Channels. Home NWS and USGS budget counts were one request each at the first check. Evidence: [native feed verification](.local/empirical-feeds/native-feed-verification.json).

For a custom editorial pack, set `contentPack` to a JSON file, such as `../content/seed.json` from `.local/config.json`. Records need stable IDs, ready status, sources, verification notes, reuse information, and designed display copy. The seven bundled records are a starter set, well below the handoff's production corpus targets.

The [30-day channel previews](docs/channel-previews/README.md) show exact 6×22 text and pagination for every channel, using isolated historical, synthetic, and editorial fixtures. Planned channels are explicitly marked as layout proposals. The accompanying design review considers storytelling and model-assisted editing; it does not enable either in playback.

## Existing renderer tools

The standalone renderer remains usable: open `index.html` for the JSON playground, `catalog-study.html` for the visual study, and [API.html](API.html) for the JavaScript API. The original Node 20+ adapter is still available through `node server.cjs config.example.json`; it serves an independent in-memory HTTP/SSE display on loopback port 8787 by default. It also requires explicit dimensions. Its state and API do not control the Rust almanac. See [README.txt](README.txt) for that adapter's commands and authentication options.

The native app uses a local Tauri host and system webview processes with no listening port. It installs no service, autostart entry, restart policy, or build-runner integration. Short macOS CPU samples are recorded in [PERFORMANCE.md](docs/PERFORMANCE.md). Windows/Linux packaging, signing, CI/CD, sustained resource measurements, and TV validation at 1080p/4K remain unfinished.

See [ARCHITECTURE.md](docs/ARCHITECTURE.md) for the contracts and how to add a channel.
