# Board outputs: home weather and aircraft

These are still frames of real backend cards on the production split-flap renderer, at the default 6×22 grid. Each row is one test input. **Before** is the text-only layout from commit `2bc3979`. **After** is the current emoji layout. Each frame is one page, and every page stays up for 45 seconds.

Most inputs are synthetic test fixtures, labeled under each name, from the [30-day channel previews](../docs/channel-previews/README.md). The Boston weather row is a real Open-Meteo capture replayed five hours after it was taken.

| | Before | After |
|---|---:|---:|
| Weather pages, 30-day sample | 53 | 26 |
| Aircraft pages, 30-day sample | 27 | 24 |
| Most pages for one weather card | 3 | 2 |

## What changed

**Weather**
- The current conditions row leads with an icon: `☁️ OVERCAST`. Long labels are shortened to fit in one row, for example `T-STORM + HEAVY HAIL` and `LIGHT FRZ DRIZZLE`.
- Temperature and feels-like share one row. Wind gets 💨.
- The three hourly forecast rows show only an icon and a temperature, so the condition name isn't repeated on every row.
- A reading more than an hour old shows the time it was taken (`53F/12C AT 07:00`) instead of feels-like, so stale data doesn't pass for current.
- When there is no usable current reading, the card is titled `HOME FORECAST`.

**Aircraft**
- `✈️ CALLSIGN  TYPE` on the first row. The icon comes from the ADS-B category: 🚁 for a rotorcraft, 🎈 for a balloon, 🪂 for a parachutist. A listed route goes right under it: `LISTED BOS → LAX`.
- Altitude, speed and an arrow for the direction of travel share one row: `~32000 FT ~510 MPH ➡️`. GNSS altitude keeps its `GNSS` label. Barometric altitude, the usual case, no longer shows `BARO`.
- `SEEN hh:mm` is still the last row. It still repeats on continuation pages when a card needs more than one page.

## Regenerate

```sh
rtk cargo test -p almanac-core preview_tests::generate_channel_previews --locked -- --ignored
node examples/capture.cjs docs/channel-previews/outputs.json after
git show 2bc3979:docs/channel-previews/outputs.json > /tmp/before.json
node examples/capture.cjs /tmp/before.json before
```

[`capture.cjs`](capture.cjs) opens [`render.html`](render.html) in headless Chrome. That page renders each card with `board.js`, with animation off, and the script saves a compressed JPEG of each page.

## Home weather

| Input | Before | After |
|---|---|---|
| **Public Boston model capture**<br><sub>real capture replay</sub> | <img src="img/before-weather-boston-replay-1.jpg" width="360"><br><img src="img/before-weather-boston-replay-2.jpg" width="360"> | <img src="img/after-weather-boston-replay-1.jpg" width="360"> |
| **Clear and calm**<br><sub>synthetic</sub> | <img src="img/before-weather-clear-1.jpg" width="360"><br><img src="img/before-weather-clear-2.jpg" width="360"> | <img src="img/after-weather-clear-1.jpg" width="360"> |
| **Mostly clear after dark**<br><sub>synthetic</sub> | <img src="img/before-weather-clear-night-1.jpg" width="360"><br><img src="img/before-weather-clear-night-2.jpg" width="360"> | <img src="img/after-weather-clear-night-1.jpg" width="360"> |
| **Low autumn fog**<br><sub>synthetic</sub> | <img src="img/before-weather-fog-1.jpg" width="360"><br><img src="img/before-weather-fog-2.jpg" width="360"> | <img src="img/after-weather-fog-1.jpg" width="360"> |
| **Light drizzle to steady rain**<br><sub>synthetic</sub> | <img src="img/before-weather-drizzle-to-rain-1.jpg" width="360"><br><img src="img/before-weather-drizzle-to-rain-2.jpg" width="360"> | <img src="img/after-weather-drizzle-to-rain-1.jpg" width="360"> |
| **Freezing rain labels**<br><sub>synthetic</sub> | <img src="img/before-weather-freezing-rain-1.jpg" width="360"><br><img src="img/before-weather-freezing-rain-2.jpg" width="360"> | <img src="img/after-weather-freezing-rain-1.jpg" width="360"> |
| **First snow and snow grains**<br><sub>synthetic</sub> | <img src="img/before-weather-first-snow-1.jpg" width="360"><br><img src="img/before-weather-first-snow-2.jpg" width="360"> | <img src="img/after-weather-first-snow-1.jpg" width="360"> |
| **Thunderstorm and hail labels**<br><sub>synthetic</sub> | <img src="img/before-weather-thunderstorm-hail-1.jpg" width="360"><br><img src="img/before-weather-thunderstorm-hail-2.jpg" width="360"><br><img src="img/before-weather-thunderstorm-hail-3.jpg" width="360"> | <img src="img/after-weather-thunderstorm-hail-1.jpg" width="360"> |
| **Very windy cold front**<br><sub>synthetic</sub> | <img src="img/before-weather-windy-front-1.jpg" width="360"><br><img src="img/before-weather-windy-front-2.jpg" width="360"> | <img src="img/after-weather-windy-front-1.jpg" width="360"> |
| **Stale current but usable future forecast**<br><sub>synthetic</sub> | <img src="img/before-weather-forecast-only-1.jpg" width="360"><br><img src="img/before-weather-forecast-only-2.jpg" width="360"> | <img src="img/after-weather-forecast-only-1.jpg" width="360"> |

## Aircraft

| Input | Before | After |
|---|---|---|
| **Commercial jet / complete identity**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-airliner-1.jpg" width="360"><br><img src="img/before-aircraft-airliner-2.jpg" width="360"> | <img src="img/after-aircraft-airliner-1.jpg" width="360"> |
| **Private piston / low and slow**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-piston-1.jpg" width="360"> | <img src="img/after-aircraft-piston-1.jpg" width="360"> |
| **Helicopter / neighborhood height**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-helicopter-1.jpg" width="360"> | <img src="img/after-aircraft-helicopter-1.jpg" width="360"> |
| **Business jet / fast regional transit**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-business-jet-1.jpg" width="360"><br><img src="img/before-aircraft-business-jet-2.jpg" width="360"> | <img src="img/after-aircraft-business-jet-1.jpg" width="360"> |
| **Glider / no speed field**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-glider-1.jpg" width="360"> | <img src="img/after-aircraft-glider-1.jpg" width="360"> |
| **Balloon / zero ground speed**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-balloon-1.jpg" width="360"> | <img src="img/after-aircraft-balloon-1.jpg" width="360"> |
| **Registration only**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-registration-only-1.jpg" width="360"> | <img src="img/after-aircraft-registration-only-1.jpg" width="360"> |
| **Position and observation only**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-position-only-1.jpg" width="360"> | <img src="img/after-aircraft-position-only-1.jpg" width="360"> |
| **GNSS fallback after invalid barometric altitude**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-gnss-altitude-1.jpg" width="360"> | <img src="img/after-aircraft-gnss-altitude-1.jpg" width="360"> |
| **Maximum identity lengths / continuation anchors**<br><sub>Synthetic ADSB.lol v2 fixture for the existing production parser</sub> | <img src="img/before-aircraft-maximum-lengths-1.jpg" width="360"> | <img src="img/after-aircraft-maximum-lengths-1.jpg" width="360"> |
