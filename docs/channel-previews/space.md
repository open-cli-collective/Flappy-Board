# Space passes · 30-day formatting preview

[All channels](README.md) · [Design review](DESIGN-REVIEW.md) · [Raw fixture inputs](fixtures/space/cases.json)

October 13–November 11, 2026. Each interior is exactly **6 rows × 22 grapheme cells**. Borders are guides, not displayed content. Blank cells and page breaks are preserved. A Markdown font may give emoji a different width from one actual board cell. Working home-relative adapters use America/New_York and each case's explicit UTC clock. Planned fixtures identify any observer or time-zone overrides in their inputs.

**No live adapter exists.** Actual production output is **no live card** on every date below. Proposed pages are authored layout sketches passed only through the real generic paginator. Raw inputs are proposed contracts or synthetic provider-shaped fixtures; no implemented adapter converts them into these pages. These are neither predictions nor a completed integration.

## Existing test button output

This is the real generic sample card used by the Space passes test button; it makes no orbital prediction.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|DEMO/TEST CONTENT     |
|                      |
|TEST SPACE PASSES     |
|                      |
|PLAYBACK FIXTURE      |
|NO LIVE EVENT         |
+----------------------+
```
## Coverage

| Date | Scenario | Provenance | Result | Pages |
|---|---|---|---|---:|
| [2026-10-13](#day-1--2026-10-13) | ISS / high daylight pass | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-14](#day-2--2026-10-14) | ISS / threshold daylight pass | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-15](#day-3--2026-10-15) | ISS / eastward daylight transit | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-16](#day-4--2026-10-16) | ISS / near zenith | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-17](#day-5--2026-10-17) | ISS / evening visually promising | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-18](#day-6--2026-10-18) | ISS / visual elevation threshold | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-19](#day-7--2026-10-19) | ISS / observer darkness threshold | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-20](#day-8--2026-10-20) | ISS / cloudy but eligible | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-21](#day-9--2026-10-21) | ISS / two modes select one pass | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-22](#day-10--2026-10-22) | ISS / four-day elements | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-23](#day-11--2026-10-23) | ISS / nearly seven-day elements | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-24](#day-12--2026-10-24) | Tiangong / explicitly enabled daylight | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-25](#day-13--2026-10-25) | Tiangong / explicitly enabled night | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-26](#day-14--2026-10-26) | ISS / west-to-east direction | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-27](#day-15--2026-10-27) | ISS / southwest-to-northeast direction | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-28](#day-16--2026-10-28) | ISS / moving south-east | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-29](#day-17--2026-10-29) | ISS / approximate height only | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-30](#day-18--2026-10-30) | ISS / modest recomputation shift | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-31](#day-19--2026-10-31) | ISS / closest approach thirty seconds away | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-01](#day-20--2026-11-01) | ISS / local clock after fallback | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-02](#day-21--2026-11-02) | ISS / stable fact variant | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-03](#day-22--2026-11-03) | Tiangong / lower supplied orbital height | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-04](#day-23--2026-11-04) | ISS / late near-approach card | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-05](#day-24--2026-11-05) | ISS / weather missing does not disable | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-06](#day-25--2026-11-06) | ISS / observer too bright for visual mode | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-07](#day-26--2026-11-07) | ISS / satellite in shadow | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-08](#day-27--2026-11-08) | ISS / below geometric threshold | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-09](#day-28--2026-11-09) | ISS / elements older than seven days | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-10](#day-29--2026-11-10) | Tiangong / disabled by default | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-11](#day-30--2026-11-11) | ISS / next pass too far away to interrupt | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |

0 rendered candidates · 0 actual pages · maximum 0 pages per candidate · 0 empty dates · 0 rejected dates · 24 proposal pages.


## Day 1 · 2026-10-13

**ISS / high daylight pass** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 1 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS NEARLY OVERHEAD   |
|DAYLIGHT PASS         |
|~254 MI ABOVE EARTH   |
|W TO E                |
|                      |
|                      |
+----------------------+
```

## Day 2 · 2026-10-14

**ISS / threshold daylight pass** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 2 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|DAYLIGHT PASS         |
|~256 MI ABOVE EARTH   |
|SW TO NE              |
|                      |
|                      |
+----------------------+
```

## Day 3 · 2026-10-15

**ISS / eastward daylight transit** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 3 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|DAYLIGHT PASS         |
|~258 MI ABOVE EARTH   |
|NW TO SE              |
|                      |
|                      |
+----------------------+
```

## Day 4 · 2026-10-16

**ISS / near zenith** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 4 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS NEARLY OVERHEAD   |
|DAYLIGHT PASS         |
|~254 MI ABOVE EARTH   |
|MOVING EAST           |
|                      |
|                      |
+----------------------+
```

## Day 5 · 2026-10-17

**ISS / evening visually promising** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 5 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|POTENTIALLY VISIBLE   |
|~260 MI ABOVE EARTH   |
|MOVING SOUTH          |
|                      |
|                      |
+----------------------+
```

## Day 6 · 2026-10-18

**ISS / visual elevation threshold** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 6 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|POTENTIALLY VISIBLE   |
|~255 MI ABOVE EARTH   |
|W TO E                |
|                      |
|                      |
+----------------------+
```

## Day 7 · 2026-10-19

**ISS / observer darkness threshold** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 7 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|POTENTIALLY VISIBLE   |
|~258 MI ABOVE EARTH   |
|SW TO NE              |
|                      |
|                      |
+----------------------+
```

## Day 8 · 2026-10-20

**ISS / cloudy but eligible** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 8 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|POTENTIALLY VISIBLE   |
|~255 MI ABOVE EARTH   |
|NW TO SE              |
|CLOUDY HERE           |
|                      |
+----------------------+
```

## Day 9 · 2026-10-21

**ISS / two modes select one pass** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility. Both modes refer to one pass ID and should yield one interrupt.

Input: [case 9 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|POTENTIALLY VISIBLE   |
|~253 MI ABOVE EARTH   |
|MOVING EAST           |
|                      |
|                      |
+----------------------+
```

## Day 10 · 2026-10-22

**ISS / four-day elements** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 10 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|DAYLIGHT PASS         |
|~259 MI ABOVE EARTH   |
|MOVING SOUTH          |
|                      |
|                      |
+----------------------+
```

## Day 11 · 2026-10-23

**ISS / nearly seven-day elements** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 11 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|DAYLIGHT PASS         |
|~260 MI ABOVE EARTH   |
|W TO E                |
|                      |
|                      |
+----------------------+
```

## Day 12 · 2026-10-24

**Tiangong / explicitly enabled daylight** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 12 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|TIANGONG PASSING      |
|NEARBY                |
|DAYLIGHT PASS         |
|~242 MI ABOVE EARTH   |
|SW TO NE              |
|                      |
+----------------------+
```

## Day 13 · 2026-10-25

**Tiangong / explicitly enabled night** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 13 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|TIANGONG PASSING      |
|NEARBY                |
|POTENTIALLY VISIBLE   |
|~243 MI ABOVE EARTH   |
|NW TO SE              |
|                      |
+----------------------+
```

## Day 14 · 2026-10-26

**ISS / west-to-east direction** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 14 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS NEARLY OVERHEAD   |
|DAYLIGHT PASS         |
|~252 MI ABOVE EARTH   |
|MOVING EAST           |
|                      |
|                      |
+----------------------+
```

## Day 15 · 2026-10-27

**ISS / southwest-to-northeast direction** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 15 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS NEARLY OVERHEAD   |
|DAYLIGHT PASS         |
|~257 MI ABOVE EARTH   |
|MOVING SOUTH          |
|                      |
|                      |
+----------------------+
```

## Day 16 · 2026-10-28

**ISS / moving south-east** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 16 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|DAYLIGHT PASS         |
|~262 MI ABOVE EARTH   |
|W TO E                |
|                      |
|                      |
+----------------------+
```

## Day 17 · 2026-10-29

**ISS / approximate height only** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 17 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS NEARLY OVERHEAD   |
|DAYLIGHT PASS         |
|~262 MI ABOVE EARTH   |
|SW TO NE              |
|                      |
|                      |
+----------------------+
```

## Day 18 · 2026-10-30

**ISS / modest recomputation shift** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility. A twelve-second recomputation shift should remain the same pass for deduplication; this dossier does not execute that policy.

Input: [case 18 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|DAYLIGHT PASS         |
|~257 MI ABOVE EARTH   |
|NW TO SE              |
|                      |
|                      |
+----------------------+
```

## Day 19 · 2026-10-31

**ISS / closest approach thirty seconds away** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 19 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS NEARLY OVERHEAD   |
|DAYLIGHT PASS         |
|~254 MI ABOVE EARTH   |
|MOVING EAST           |
|                      |
|                      |
+----------------------+
```

## Day 20 · 2026-11-01

**ISS / local clock after fallback** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 20 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|DAYLIGHT PASS         |
|~256 MI ABOVE EARTH   |
|MOVING SOUTH          |
|                      |
|                      |
+----------------------+
```

## Day 21 · 2026-11-02

**ISS / stable fact variant** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 21 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>

Source: <https://www.nasa.gov/international-space-station/space-station-facts-and-figures/>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS NEARLY OVERHEAD   |
|DAYLIGHT PASS         |
|~258 MI ABOVE EARTH   |
|W TO E                |
|A LAP OF EARTH        |
|IN ABOUT 90 MINUTES   |
+----------------------+
```

## Day 22 · 2026-11-03

**Tiangong / lower supplied orbital height** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 22 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|TIANGONG PASSING      |
|NEARBY                |
|DAYLIGHT PASS         |
|~233 MI ABOVE EARTH   |
|SW TO NE              |
|                      |
+----------------------+
```

## Day 23 · 2026-11-04

**ISS / late near-approach card** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 23 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS JUST PASSED       |
|CLOSEST               |
|DAYLIGHT PASS         |
|~259 MI ABOVE EARTH   |
|NW TO SE              |
|                      |
+----------------------+
```

## Day 24 · 2026-11-05

**ISS / weather missing does not disable** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility.

Input: [case 24 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|ISS PASSING NEARBY    |
|POTENTIALLY VISIBLE   |
|~254 MI ABOVE EARTH   |
|MOVING EAST           |
|                      |
|                      |
+----------------------+
```

## Day 25 · 2026-11-06

**ISS / observer too bright for visual mode** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility. Proposed behavior: no interrupt because the applicable eligibility, freshness, enablement, or trigger-time condition fails.

Input: [case 25 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


## Day 26 · 2026-11-07

**ISS / satellite in shadow** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility. Proposed behavior: no interrupt because the applicable eligibility, freshness, enablement, or trigger-time condition fails.

Input: [case 26 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


## Day 27 · 2026-11-08

**ISS / below geometric threshold** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility. Proposed behavior: no interrupt because the applicable eligibility, freshness, enablement, or trigger-time condition fails.

Input: [case 27 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


## Day 28 · 2026-11-09

**ISS / elements older than seven days** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility. Proposed behavior: no interrupt because the applicable eligibility, freshness, enablement, or trigger-time condition fails.

Input: [case 28 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


## Day 29 · 2026-11-10

**Tiangong / disabled by default** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility. Proposed behavior: no interrupt because the applicable eligibility, freshness, enablement, or trigger-time condition fails.

Input: [case 29 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>


## Day 30 · 2026-11-11

**ISS / next pass too far away to interrupt** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility. Proposed behavior: no interrupt because the applicable eligibility, freshness, enablement, or trigger-time condition fails.

Input: [case 30 in the raw JSON](fixtures/space/cases.json) · Adapter result: **unimplemented**.

Source: <https://celestrak.org/NORAD/documentation/gp-data-formats.php>

Source: <https://rhodesmill.org/skyfield/earth-satellites.html>

