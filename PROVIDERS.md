# Providers and request policy

This file describes the implemented backend slice. NWS and USGS documentation was checked on 2026-10-13; earlier adapters were checked on 2026-10-12. The defaults target personal use without accounts, keys, or recurring charges; provider terms still apply.

## Implemented adapters

| Source | Implementation | Official documentation |
| --- | --- | --- |
| Open-Meteo geocoding / GeoNames | Exact US postal-code match; cache approximate coordinates, IANA time zone, and elevation. Missing elevation defaults to zero; unusable results report privately without inventing a location. | [Geocoding API and attribution](https://open-meteo.com/en/docs/geocoding-api) |
| Open-Meteo forecast | Current temperature, feels-like temperature, condition, day/night, wind; 24 hourly temperature/condition periods. Request UTC Unix times and convert with the home time zone. Validate units and array alignment. | [Forecast API](https://open-meteo.com/en/docs) |
| National Weather Service alerts | Query active alerts at the approximate home coordinates; retain actual public messages and apply update, cancellation, and expiry rules. | [NWS API documentation](https://www.weather.gov/documentation/services-web-api) |
| USGS earthquakes | Download the global seven-day GeoJSON summary and apply magnitude/distance filters locally. No home coordinates are sent to USGS. | [GeoJSON summary feeds](https://earthquake.usgs.gov/earthquakes/feed/v1.0/geojson.php), [seven-day feed](https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_week.geojson) |
| ADSB.lol aircraft | Query a 40-nautical-mile region; normalize observation time, callsign, registration, aircraft type, altitude, speed, and travel direction. | [API and ODbL license](https://www.adsb.lol/docs/open-data/api/), [endpoint reference](https://api.adsb.lol/) |
| VRS listed routes via ADSB.lol releases | Download release metadata and compressed routes/airports snapshots; query a local SQLite index by callsign and validate each pair against the observed position. | [Release assets](https://github.com/adsblol/vrs-standing-data/releases), [mirror workflow](https://github.com/adsblol/vrs-standing-data/blob/main/.github/workflows/autoupdate.yaml), [VRS standing data and CC0 license](https://github.com/vradarserver/standing-data/) |

Open-Meteo's public service is for noncommercial use and has usage limits. The board provides weather credit, while controls identify Open-Meteo and GeoNames. Commercial deployment needs an explicit provider/licensing decision; the application does not switch itself to a paid endpoint. See [Open-Meteo pricing and usage conditions](https://open-meteo.com/en/pricing).

The aircraft card credits ADSB.lol and ODbL for observations, and VRS / CC0 for listed routes. Aircraft data may omit callsign, registration, type, altitude, or motion; missing fields are omitted. `CALL` identifies a broadcast callsign, which may differ from a marketed flight number. The 40 NM search radius is a code constant. Nearby airborne tracks can qualify across aircraft categories; there is no overhead-elevation threshold or predicted-pass requirement.

## Cadence and caps

Configuration keys and defaults:

```json
{
  "providers": {
    "location": { "intervalSeconds": 1800, "maxRequestsPerDay": 4 },
    "alerts": { "intervalSeconds": 600, "maxRequestsPerDay": 144 },
    "weather": { "intervalSeconds": 1800, "maxRequestsPerDay": 48 },
    "earthquakes": { "intervalSeconds": 900, "maxRequestsPerDay": 96 },
    "aircraft": { "intervalSeconds": 60, "maxRequestsPerDay": 1440 },
    "routes": { "intervalSeconds": 21600, "maxRequestsPerDay": 12 }
  }
}
```

`maxRequestsPerDay` is a rolling 24-hour allowance, including failures and the possible route-download requests reserved before dispatch. Location lookup runs only when the configured ZIP lacks a matching cached location; it is not repeated with each weather refresh. Its interval controls retries. Weather, NWS alerts, and earthquakes refresh while their channels need data, including while playback is paused. Disabling a channel stops its further requests; exiting stops all owned polling. Aircraft polling requires a ready display, enabled aircraft interrupts, and at least one enabled ordinary channel. It continues during active interrupts, cooldowns, and exhausted hourly display quotas so qualifying observations still enter history. Pause suppresses aircraft collection and route refreshes.

NWS alert intervals accept 300–86,400 seconds; location/weather/earthquake/route intervals accept 900–86,400 seconds; aircraft accepts 30–86,400 seconds. Request caps accept 1–10,000. Shortening an interval never bypasses the configured daily cap. Display dwell and channel visits do not cause requests. `interrupts.aircraft` and `interrupts.space` are separate startup feature toggles; the latter currently enables only the scheduler/test behavior.

Display admission defaults to 24 combined real interrupts and 20 real aircraft starts per rolling hour, with zero additional aircraft cooldown. These limits are separate from provider request budgets and remain configurable. Each real event counts once when its first part is visibly acknowledged. Aircraft identities deduplicate for 24 hours. The 256-entry FIFO preserves arrivals across polls, refreshes pending details in place, and never lets another real or test interrupt preempt an active event. A multipart event finishes all parts before the next starts. Expired queued events are discarded; a quota- or cooldown-blocked queue head retains its place while ordinary playback resumes.

The runtime persists each budget claim to SQLite before dispatch. If persistence fails, it skips that request. Separate budget state retains attempts, the next permitted attempt, and failure count across restarts. Errors back off exponentially, up to six hours, while respecting the configured interval and longer `Retry-After` delays. Both delay-seconds and HTTP-date headers are supported. A backward wall-clock correction does not open a spent budget early.

Geocoding, weather, earthquake, and aircraft requests use a 15-second timeout; NWS requests allow 20 seconds. The shared client has a five-second connection timeout. Response limits are 512 KiB for geocoding/weather, 1 MiB for aircraft, 4 MiB and 512 records for NWS alerts, and 8 MiB for USGS. NWS pagination is not followed: an incomplete or oversized collection fails as a whole and cannot replace the previous snapshot. VRS requests allow 90 seconds each, with limits of 512 KiB for release metadata, 16 MiB for compressed routes, and 4 MiB for compressed airports; decompressed CSVs are bounded at 64 MiB and 16 MiB respectively. Raw provider errors and request URLs are kept off the board. The last successful weather snapshot remains usable; current observations older than six hours are omitted, while applicable future forecasts can remain. Local mathematics and loaded editorial content continue without a network connection once location is cached.

There is no paid adapter, paid fallback, or subscription management in this release. A future paid adapter requires an explicit operator choice, credentials held only by the backend, and a persisted request budget before any network call. Billing-aware limits would also need that provider's charging rules; today's limits count requests.

## Ordinary alert and earthquake channels

NWS requests `https://api.weather.gov/alerts/active?point=LAT,LON` with the configured home's cached approximate coordinates and an application User-Agent. Only actual public messages qualify. Active alerts must have been sent and become effective, and must remain before both their information expiry and any supplied event end. Updates and cancellations supersede referenced messages, including after the replacement itself expires. The cache must match the current home location and be less than 15 minutes old. Invalid or incomplete responses fail the refresh; they do not become an empty alert list.

The `nws_alerts` card uses `WEATHER DEPARTMENT`, the provider's event name, and its local end time/time zone. Multiple active messages share this channel's ordinary turn fairly, without severity-based interruption. An empty, cancelled, expired, or stale selection skips the channel. This display does not infer that an area is safe or issue an all-clear.

USGS requests the global `all_week.geojson` summary. The adapter validates its generation time and GeoJSON envelope, then excludes non-earthquake events, invalid records, future events, and events at least seven days old. Qualifying events are magnitude 2+ within 300 km, magnitude 4.5+ within 1,500 km, or magnitude 6+ worldwide. Sorting prefers recency, then closeness, then magnitude. Distances and bearings are computed locally. Both feed generation and download must be less than one hour old; redownloading old data cannot extend its lifetime.

The `earthquakes` card uses `EARTH MOVED`, magnitude, the full event location, distance in miles rounded to about two significant figures, compass direction from home, optional reported depth, and `EARLIER TODAY`, `YESTERDAY`, or `THIS WEEK` in the home time zone. Commas and terminal prose periods are removed only from display copy. Negative reported depths are retained; missing depth is omitted. These editorial filters do not estimate felt intensity or damage. Each event keeps its USGS ID across magnitude/depth revisions and cannot repeat within two hours.

Both channels have separate persisted request budgets, backoff, normalized caches, and display-selection history. Selection is recorded only when the renderer acknowledges an event's first part; multipart continuation and an interrupted card's restoration do not count again. A failed refresh leaves the previous snapshot usable only until its freshness limit. Card deadlines also prevent stale events from remaining active or returning after an interrupt. The CLI `refresh` command processes up to four due ordinary-provider requests, respecting the same persisted limits.

## Aircraft observations and listed routes

Tracks need a usable transponder identity and position within 40 NM of the approximate home location. Ground objects, non-aircraft records, and stale tracks are rejected. Position age includes both the provider timestamp and `seen_pos`; an accepted observation is no more than 180 seconds old. A queued event expires 15 minutes after that source observation, and its `OBSERVED` time stays in the home time zone rather than changing when displayed. These are regional observations; no overhead encounter or future trajectory is asserted.

Cards include available callsign, registration, type code, rounded altitude, speed in mph, and compass travel direction. Barometric altitude is preferred and labeled `BARO`; GNSS altitude is the fallback and labeled `GNSS`. Both are approximate reported altitudes, not height above the observer. Missing identifying or motion information produces a reduced card. Backend pagination preserves the observation stamp on every aircraft part.

Optional route metadata uses the [latest GitHub release](https://api.github.com/repos/adsblol/vrs-standing-data/releases/latest) from `adsblol/vrs-standing-data`. Each refresh checks that release, then downloads its exact `routes.csv.gz` and `airports.csv.gz` assets if the release changed. Callsigns and aircraft positions are matched locally and are not sent for route lookups. The default interval is six hours, with 12 reserved request slots per rolling day. One immediate SQLite transaction reserves all three possible requests, or none if the allowance is insufficient. An unchanged release makes one metadata request and retains all three reserved slots. A failed refresh follows backoff and retains the previous usable cache.

The route index uses a separate database beside the main database, replacing its extension with `.routes.sqlite3` (for example, `almanac.sqlite3` → `almanac.routes.sqlite3`). Imports run outside the playback mutex and replace airport rows, route rows, and release metadata in one transaction. Lookups use a consistent database snapshot. Release metadata records publication, download, and last-check times plus indexed row counts. Data published more than seven days ago is omitted even when a check or download happened recently. Refreshes never replace a newer snapshot with an older release.

The release source matters: verification on 2026-10-12 found the Pages mirror last deployed on September 20, while current CSV assets were still being published to GitHub releases before a later workflow step failed. The application reads release assets directly. [October 12 release](https://github.com/adsblol/vrs-standing-data/releases/tag/1791827246), [failed Pages workflow](https://github.com/adsblol/vrs-standing-data/actions/runs/38286472121).

Routes come from [VRS standing data](https://github.com/vradarserver/standing-data/) and are not verified live flight plans. The adapter requires a matching callsign, exactly two distinct airports, unambiguous route and airport records, valid endpoint coordinates, and a local geographic plausibility check for each aircraft observation. Accepted copy is labeled `LISTED`, using IATA codes when available and ICAO codes otherwise. Missing, ambiguous, multi-leg, stale, or implausible routes omit the route line entirely; no origin or destination is guessed. An unavailable listing does not prevent the base aircraft observation from being displayed or archived.

## Daily aircraft history

Every qualifying observation from an accepted aircraft poll is archived before display pagination or queue admission. History is keyed by the observer's local date, IANA time zone, aircraft identity, and callsign; each key retains its first sighting and latest observation/card. Equal-time route enrichment can update that latest snapshot. The first display acknowledgment stores a separate immutable observation, displayed card, and shown time. Further polls and acknowledgments leave that first-shown snapshot intact.

The archive retains explicit provider fields and validated unrounded numbers, including coordinates, distance in nautical miles, altitude in feet with its datum, ground speed in knots, and track in degrees. It does not parse those facts back out of display labels. It includes qualifying aircraft that were not shown because of quotas, identity deduplication, or queue capacity. Pause, disabled collection, and a closed app create gaps; this is the history of received polling data. Existing start-only scheduler history is not expanded into invented observations. Test cards and demo playback are excluded.

History survives restart independently of the scheduler's deduplication records and has no automatic deletion. Controls can browse any `YYYY-MM-DD` date and export its complete JSON to `history/YYYY-MM-DD.json` beside the main database. `almanac aircraft-history CONFIG YYYY-MM-DD` prints the same data without provider requests. Database write failures stop aircraft display and polling for that session and appear in controls diagnostics.

Deterministic fixtures cover timestamp/unit handling, aircraft categories, altitude semantics, malformed records, stale data, pagination, route validation, history transactions, local-date boundaries, and first-shown snapshots. The public-coordinate smoke test checks live API access and may legitimately return zero nearby aircraft. It does not establish coverage at the installation.

Native verification on 2026-10-13 loaded a daily history with 20 entries, one shown entry, and 12 accepted listed routes. The separate shown snapshot expanded correctly, and JSON export produced the same counts in `.local/history/2026-10-13.json`. The route cache contained 585,795 indexed routes and 34,128 airports from release `1791877148`. These are observed verification results, not guaranteed daily coverage.

## Tests and source-backed local content

Normal `cargo test --workspace --locked` runs fixtures and skips live network tests. These explicit commands make provider requests outside the application's persisted polling budgets:

```sh
cargo test -p almanac-core live_zip_and_weather -- --ignored --nocapture
cargo test -p almanac-core live_regional_aircraft -- --ignored --nocapture
cargo test -p almanac-core live_nws_public_point_and_real_alert_cards -- --ignored --nocapture
cargo test -p almanac-core live_usgs_earthquake_feed -- --ignored --nocapture
```

The aircraft smoke test defaults to a fixed public ocean coordinate and does not read the operator's configuration. Set `FLAPPY_SMOKE_ZIP` explicitly to test a chosen region; doing so resolves that ZIP and sends its approximate coordinates to ADSB.lol. The ZIP/weather smoke checks location resolution and forecast response shape. Earlier checks on 2026-10-12 established access to the weather and aircraft endpoints; the local aircraft query used the previous overhead filter and returned zero qualifying candidates. That result does not measure the regional observation adapter's coverage. Successful HTTP access does not validate a TV installation or a real overhead encounter.

On 2026-10-13 at 10:50 UTC, the USGS live check fetched a 1,438,058-byte seven-day response generated less than a minute earlier. It normalized 621 valid magnitude-2+ earthquakes and selected seven qualifying cards for fixed public Boston coordinates, all fitting a single 6×22 part. Raw response and report files are in `.local/empirical-feeds/usgs-earthquakes.geojson` and `usgs-earthquakes-report.json`. The first saved report predates the distance-rounding/display-punctuation adjustment; those changes have a separate precision fixture.

The NWS checks at 10:53 UTC verified both empty and positive responses. The authorized configured home point and NWS's public documentation point each returned no active records. A separate public point inside an official Flood Warning polygon returned one actual message and a fitting card. The national feed supplied 202 records and 160 eligible cards for a rendering check only; that national data is never used as the home's alert feed. Evidence is recorded in `.local/empirical-feeds/nws-empirical-report.json`, with raw responses and normalized card files beside it. The positive-point test `live_nws_positive_point_snapshot` requires `NWS_EMPIRICAL_LOCATION_FILE` to name an explicitly selected public test-location JSON file; it does not read the operator's configuration.

Native 6×22 verification then displayed the public-point Flood Warning using an isolated database and the home's live M6.7 Central Mid-Atlantic Ridge earthquake with the rounded `~4300 MI` distance. Both display acknowledgments persisted. The empty home NWS response correctly showed **No active alerts** in Channels; home NWS and USGS each had one budgeted request at the first check. See [native feed verification](.local/empirical-feeds/native-feed-verification.json).

The bundled editorial pack contains four words and three Met objects, each with source URLs, verification notes, and reuse information. No dictionary or museum API is called during daily playback. See [the Met collection API](https://metmuseum.github.io/) and the source records in `content/seed.json`. There are zero science-history or century-history records; incomplete dates skip.

## Unimplemented sources

These handoff sources are research references, not active integrations: [NASA EONET](https://eonet.gsfc.nasa.gov/docs/v3), [NOAA CO₂](https://gml.noaa.gov/ccgg/trends/data.html), [NOAA Kp](https://www.spaceweather.gov/products/planetary-k-index), [CelesTrak orbital data](https://celestrak.org/NORAD/documentation/gp-data-formats.php), and the optional [OpenSky API](https://openskynetwork.github.io/opensky-api/rest.html). No requests are sent to them by this release.

Space remains a testable scheduler event type. ISS/Tiangong orbit updates, propagation, visual-pass eligibility, and replenishing a prediction window still need implementation and validation. No live space announcement should be inferred from a successful test card.
