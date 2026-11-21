# Earthquakes · 30-day formatting preview

[All channels](README.md) · [Design review](DESIGN-REVIEW.md) · [Raw fixture inputs](fixtures/earthquakes/cases.json)

October 13–November 11, 2026. Each interior is exactly **6 rows × 22 grapheme cells**. Borders are guides, not displayed content. Blank cells and page breaks are preserved. A Markdown font may give emoji a different width from one actual board cell. Working home-relative adapters use America/New_York and each case's explicit UTC clock. Planned fixtures identify any observer or time-zone overrides in their inputs.

**Working content path.** Each case below is passed through the current parser/adapter and production pagination. These are independent content snapshots, not a simulation of the live schedule or real forecasts. Each candidate is shown; eligibility, budgets, dwell, and repeat policies still govern actual playback.

## Coverage

| Date | Scenario | Provenance | Result | Pages |
|---|---|---|---|---:|
| [2026-10-13](#day-1--2026-10-13) | Historical public M6.1 replay | historical-replay; timestamps shifted | card | 1 |
| [2026-10-14](#day-2--2026-10-14) | Historical public M6.2 replay | historical-replay; timestamps shifted | card | 1 |
| [2026-10-15](#day-3--2026-10-15) | Local minimum magnitude | synthetic | card | 1 |
| [2026-10-16](#day-4--2026-10-16) | Local offshore tremor | synthetic | card | 1 |
| [2026-10-17](#day-5--2026-10-17) | Nearby New Hampshire | synthetic | card | 1 |
| [2026-10-18](#day-6--2026-10-18) | Regional New York | synthetic | card | 1 |
| [2026-10-19](#day-7--2026-10-19) | Regional Quebec | synthetic | card | 1 |
| [2026-10-20](#day-8--2026-10-20) | Worldwide Pacific | synthetic | card | 1 |
| [2026-10-21](#day-9--2026-10-21) | Long offshore place | synthetic | card | 1 |
| [2026-10-22](#day-10--2026-10-22) | Missing depth | synthetic | card | 1 |
| [2026-10-23](#day-11--2026-10-23) | Negative reported depth | synthetic | card | 1 |
| [2026-10-24](#day-12--2026-10-24) | Deep global event | synthetic | card | 1 |
| [2026-10-25](#day-13--2026-10-25) | Small distance wording | synthetic | card | 1 |
| [2026-10-26](#day-14--2026-10-26) | South Sandwich long label | synthetic | card | 1 |
| [2026-10-27](#day-15--2026-10-27) | Regional Appalachian event | synthetic | card | 1 |
| [2026-10-28](#day-16--2026-10-28) | Previous local day | synthetic | card | 1 |
| [2026-10-29](#day-17--2026-10-29) | Near seven-day boundary | synthetic | card | 1 |
| [2026-10-30](#day-18--2026-10-30) | Very long but valid place | synthetic | card | 3 |
| [2026-10-31](#day-19--2026-10-31) | Magnitude upper boundary | synthetic | card | 1 |
| [2026-11-01](#day-20--2026-11-01) | Shallow local plus long precision | synthetic | card | 1 |
| [2026-11-02](#day-21--2026-11-02) | Unicode source place | synthetic | card | 1 |
| [2026-11-03](#day-22--2026-11-03) | Distant Alaska event | synthetic | card | 1 |
| [2026-11-04](#day-23--2026-11-04) | Non-event records mixed with real shape | synthetic | card | 1 |
| [2026-11-05](#day-24--2026-11-05) | Multiple eligible regions | synthetic | card | 3 |
| [2026-11-06](#day-25--2026-11-06) | Empty successful USGS collection | synthetic | empty | 0 |
| [2026-11-07](#day-26--2026-11-07) | Far-away event below global threshold | synthetic | empty | 0 |
| [2026-11-08](#day-27--2026-11-08) | Exactly seven days old | synthetic | empty | 0 |
| [2026-11-09](#day-28--2026-11-09) | Malformed individual geometry | synthetic | empty | 0 |
| [2026-11-10](#day-29--2026-11-10) | Feed generation exactly one hour old | synthetic | error | 0 |
| [2026-11-11](#day-30--2026-11-11) | Upstream service-error envelope | synthetic | error | 0 |

26 rendered candidates · 28 actual pages · maximum 3 pages per candidate · 4 empty dates · 2 rejected dates · 0 proposal pages.


## Day 1 · 2026-10-13

**Historical public M6.1 replay** · **historical-replay; timestamps shifted**

Actual USGS event us6000u1wn originally at 2026-10-12T23:20:36.003000Z. Magnitude, place and coordinates are unchanged; event/updated/feed timestamps are shifted together to preserve source age at the preview clock. Not a new earthquake prediction. Original subset and source evidence are adjacent.

Input: [case 1 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:us6000u1wn` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M6.1     |
|17 KM W OF RÍO GRANDE |
|PANAMA                |
|~2500 MI S OF HOME    |
|DEPTH 11 KM           |
|EARLIER TODAY         |
+----------------------+
```

## Day 2 · 2026-10-14

**Historical public M6.2 replay** · **historical-replay; timestamps shifted**

Actual USGS event us6000u1kv originally at 2026-10-11T14:07:23.188000Z. Magnitude, place and coordinates are unchanged; event/updated/feed timestamps are shifted together to preserve source age at the preview clock. Not a new earthquake prediction. Original subset and source evidence are adjacent.

Input: [case 2 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:us6000u1kv` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M6.2     |
|79 KM SSE OF PANGUNA  |
|PAPUA NEW GUINEA      |
|~8700 MI NW OF HOME   |
|DEPTH 53 KM           |
|THIS WEEK             |
+----------------------+
```

## Day 3 · 2026-10-15

**Local minimum magnitude** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 3 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-15-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M2.0     |
|3 KM NE OF BOSTON     |
|MASSACHUSETTS         |
|~1.7 MI NE OF HOME    |
|DEPTH 4 KM            |
|EARLIER TODAY         |
+----------------------+
```

## Day 4 · 2026-10-16

**Local offshore tremor** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 4 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-16-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M3.1     |
|24 KM E OF GLOUCESTER |
|MASSACHUSETTS         |
|~38 MI NE OF HOME     |
|DEPTH 13 KM           |
|EARLIER TODAY         |
+----------------------+
```

## Day 5 · 2026-10-17

**Nearby New Hampshire** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 5 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-17-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M2.8     |
|7 KM NNW OF CONCORD   |
|NEW HAMPSHIRE         |
|~68 MI N OF HOME      |
|DEPTH 7 KM            |
|YESTERDAY             |
+----------------------+
```

## Day 6 · 2026-10-18

**Regional New York** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 6 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-18-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M4.5     |
|12 KM WNW OF          |
|PLATTSBURGH NEW YORK  |
|~210 MI NW OF HOME    |
|DEPTH 15 KM           |
|EARLIER TODAY         |
+----------------------+
```

## Day 7 · 2026-10-19

**Regional Quebec** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 7 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-19-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M5.1     |
|18 KM ENE OF QUEBEC   |
|CITY CANADA           |
|~310 MI N OF HOME     |
|DEPTH 22 KM           |
|THIS WEEK             |
+----------------------+
```

## Day 8 · 2026-10-20

**Worldwide Pacific** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 8 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-20-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M6.0     |
|52 KM E OF KIMBE PAPUA|
|NEW GUINEA            |
|~8800 MI NW OF HOME   |
|DEPTH 73 KM           |
|EARLIER TODAY         |
+----------------------+
```

## Day 9 · 2026-10-21

**Long offshore place** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 9 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-21-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M6.4     |
|156 KM SSE OF NEIAFU  |
|TONGA                 |
|~7800 MI W OF HOME    |
|DEPTH 35 KM           |
|THIS WEEK             |
+----------------------+
```

## Day 10 · 2026-10-22

**Missing depth** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction. Null depth is deliberately omitted from the card, without dropping the earthquake.

Input: [case 10 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-22-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M4.7     |
|9 KM S OF OTTAWA      |
|CANADA                |
|~310 MI NW OF HOME    |
|EARLIER TODAY         |
|                      |
+----------------------+
```

## Day 11 · 2026-10-23

**Negative reported depth** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 11 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-23-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M2.4     |
|2 KM E OF PORTSMOUTH  |
|NEW HAMPSHIRE         |
|~52 MI N OF HOME      |
|DEPTH -2 KM           |
|EARLIER TODAY         |
+----------------------+
```

## Day 12 · 2026-10-24

**Deep global event** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 12 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-24-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M6.6     |
|FIJI REGION           |
|~8100 MI W OF HOME    |
|DEPTH 644 KM          |
|EARLIER TODAY         |
|                      |
+----------------------+
```

## Day 13 · 2026-10-25

**Small distance wording** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 13 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-25-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M2.1     |
|BOSTON MASSACHUSETTS  |
|LESS THAN 1 MILE AWAY |
|DEPTH 3 KM            |
|EARLIER TODAY         |
|                      |
+----------------------+
```

## Day 14 · 2026-10-26

**South Sandwich long label** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 14 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-26-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M7.2     |
|SOUTH SANDWICH ISLANDS|
|REGION                |
|~7400 MI SE OF HOME   |
|DEPTH 35 KM           |
|THIS WEEK             |
+----------------------+
```

## Day 15 · 2026-10-27

**Regional Appalachian event** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 15 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-27-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M4.8     |
|14 KM WSW OF ROANOKE  |
|VIRGINIA              |
|~600 MI SW OF HOME    |
|DEPTH 11 KM           |
|YESTERDAY             |
+----------------------+
```

## Day 16 · 2026-10-28

**Previous local day** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 16 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-28-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M2.6     |
|6 KM E OF WORCESTER   |
|MASSACHUSETTS         |
|~35 MI W OF HOME      |
|DEPTH 9 KM            |
|YESTERDAY             |
+----------------------+
```

## Day 17 · 2026-10-29

**Near seven-day boundary** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction. Event is one minute inside the seven-day limit and should receive the correspondingly short expiry.

Input: [case 17 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-29-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M6.1     |
|VANUATU REGION        |
|~8600 MI W OF HOME    |
|DEPTH 120 KM          |
|THIS WEEK             |
|                      |
+----------------------+
```

## Day 18 · 2026-10-30

**Very long but valid place** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction. Deliberately extreme magnitude/place/depth scenario stays within parser bounds and stresses multi-part wrapping.

Input: [case 18 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-30-primary` · 3 pages · 135 seconds total dwell

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M8.9     |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|188 KM EAST-SOUTHEAST |
|OF THE REMOTE NORTHERN|
|COAST OF THE SOUTH    |
|SANDWICH ISLANDS      |
|SOUTHERN ATLANTIC     |
|OCEAN                 |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|~7400 MI SE OF HOME   |
|DEPTH 16 KM           |
|YESTERDAY             |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 19 · 2026-10-31

**Magnitude upper boundary** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction. Deliberately extreme magnitude/place/depth scenario stays within parser bounds and stresses multi-part wrapping.

Input: [case 19 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-10-31-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M10.0    |
|SOUTH OF THE FIJI     |
|ISLANDS               |
|~8400 MI W OF HOME    |
|DEPTH 1000 KM         |
|EARLIER TODAY         |
+----------------------+
```

## Day 20 · 2026-11-01

**Shallow local plus long precision** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 20 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-11-01-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M3.3     |
|5 KM W OF HAVERHILL   |
|MASSACHUSETTS         |
|~29 MI N OF HOME      |
|DEPTH 0 KM            |
|EARLIER TODAY         |
+----------------------+
```

## Day 21 · 2026-11-02

**Unicode source place** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 21 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-11-02-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M6.2     |
|19 KM WSW OF SAN JOSÉ |
|COSTA RICA            |
|~2400 MI SW OF HOME   |
|DEPTH 20 KM           |
|YESTERDAY             |
+----------------------+
```

## Day 22 · 2026-11-03

**Distant Alaska event** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.

Input: [case 22 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-11-03-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M6.7     |
|112 KM SSE OF SAND    |
|POINT ALASKA          |
|~3900 MI NW OF HOME   |
|DEPTH 47 KM           |
|YESTERDAY             |
+----------------------+
```

## Day 23 · 2026-11-04

**Non-event records mixed with real shape** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction. Quarry blast and null-magnitude records must be ignored while the primary earthquake remains.

Input: [case 23 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-11-04-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M2.7     |
|4 KM N OF LOWELL      |
|MASSACHUSETTS         |
|~26 MI NW OF HOME     |
|DEPTH 5 KM            |
|EARLIER TODAY         |
+----------------------+
```

## Day 24 · 2026-11-05

**Multiple eligible regions** · **synthetic**

Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction. Three candidates should remain, sorted by recency rather than severity.

Input: [case 24 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **card**.


Candidate 1 · `earthquake:preview-2026-11-05-primary` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M4.6     |
|11 KM SE OF MONTREAL  |
|CANADA                |
|~240 MI NW OF HOME    |
|DEPTH 17 KM           |
|EARLIER TODAY         |
+----------------------+
```

Candidate 2 · `earthquake:preview-2026-11-05-local` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M2.2     |
|3 KM NE OF BOSTON     |
|MASSACHUSETTS         |
|~1.7 MI NE OF HOME    |
|DEPTH 4 KM            |
|EARLIER TODAY         |
+----------------------+
```

Candidate 3 · `earthquake:preview-2026-11-05-global` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|EARTH MOVED  M6.3     |
|KERMADEC ISLANDS      |
|REGION                |
|~8300 MI W OF HOME    |
|DEPTH 34 KM           |
|EARLIER TODAY         |
+----------------------+
```

## Day 25 · 2026-11-06

**Empty successful USGS collection** · **synthetic**

Fresh successful feed with no records skips the channel.

Input: [case 25 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 26 · 2026-11-07

**Far-away event below global threshold** · **synthetic**

The event parses but is over 1500 km from Boston and below worldwide M6.0 eligibility.

Input: [case 26 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 27 · 2026-11-08

**Exactly seven days old** · **synthetic**

The seven-day lower bound is exclusive; no stale event is carried forward.

Input: [case 27 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 28 · 2026-11-09

**Malformed individual geometry** · **synthetic**

A two-coordinate point lacks the required third depth slot; the record is ignored. Null in a three-coordinate point remains allowed.

Input: [case 28 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 29 · 2026-11-10

**Feed generation exactly one hour old** · **synthetic**

The provider envelope is stale at the one-hour boundary and must fail before content selection.

Input: [case 29 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **error**.

Rejected input: `USGS earthquake feed was stale or dated in the future.`. No fabricated fallback card is shown.


## Day 30 · 2026-11-11

**Upstream service-error envelope** · **synthetic**

A non-success metadata status is an error, not an empty earthquake day.

Input: [case 30 in the raw JSON](fixtures/earthquakes/cases.json) · Adapter result: **error**.

Rejected input: `USGS earthquake feed was not a successful FeatureCollection.`. No fabricated fallback card is shown.

