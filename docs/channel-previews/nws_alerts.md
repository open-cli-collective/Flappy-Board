# Weather alerts · 30-day formatting preview

[All channels](README.md) · [Design review](DESIGN-REVIEW.md) · [Raw fixture inputs](fixtures/nws_alerts/cases.json)

October 13–November 11, 2026. Each interior is exactly **6 rows × 22 grapheme cells**. Borders are guides, not displayed content. Blank cells and page breaks are preserved. A Markdown font may give emoji a different width from one actual board cell. Working home-relative adapters use America/New_York and each case's explicit UTC clock. Planned fixtures identify any observer or time-zone overrides in their inputs.

**Working content path.** Each case below is passed through the current parser/adapter and production pagination. These are independent content snapshots, not a simulation of the live schedule or real forecasts. Each candidate is shown; eligibility, budgets, dwell, and repeat policies still govern actual playback.

## Coverage

| Date | Scenario | Provenance | Result | Pages |
|---|---|---|---|---:|
| [2026-10-13](#day-1--2026-10-13) | Real public Flood Warning replay | real public alert replay | card | 1 |
| [2026-10-14](#day-2--2026-10-14) | Wind Advisory | synthetic | card | 1 |
| [2026-10-15](#day-3--2026-10-15) | Flood Watch | synthetic | card | 1 |
| [2026-10-16](#day-4--2026-10-16) | Severe Thunderstorm Warning | synthetic | card | 1 |
| [2026-10-17](#day-5--2026-10-17) | Tornado Watch | synthetic | card | 1 |
| [2026-10-18](#day-6--2026-10-18) | Tornado Warning | synthetic | card | 1 |
| [2026-10-19](#day-7--2026-10-19) | Flash Flood Watch | synthetic | card | 1 |
| [2026-10-20](#day-8--2026-10-20) | Flash Flood Warning | synthetic | card | 1 |
| [2026-10-21](#day-9--2026-10-21) | Winter Storm Watch | synthetic | card | 1 |
| [2026-10-22](#day-10--2026-10-22) | Winter Storm Warning | synthetic | card | 1 |
| [2026-10-23](#day-11--2026-10-23) | Winter Weather Advisory | synthetic | card | 1 |
| [2026-10-24](#day-12--2026-10-24) | Freezing Fog Advisory | synthetic | card | 1 |
| [2026-10-25](#day-13--2026-10-25) | Heavy Freezing Spray Warning | synthetic | card | 1 |
| [2026-10-26](#day-14--2026-10-26) | Hurricane Force Wind Watch | synthetic | card | 1 |
| [2026-10-27](#day-15--2026-10-27) | Extreme Wind Warning | synthetic | card | 1 |
| [2026-10-28](#day-16--2026-10-28) | Dense Smoke Advisory | synthetic | card | 1 |
| [2026-10-29](#day-17--2026-10-29) | Lake Effect Snow Warning | synthetic | card | 1 |
| [2026-10-30](#day-18--2026-10-30) | Blizzard Warning | synthetic | card | 1 |
| [2026-10-31](#day-19--2026-10-31) | Air Quality Alert | synthetic | card | 1 |
| [2026-11-01](#day-20--2026-11-01) | Update replaces the earlier watch | synthetic | card | 1 |
| [2026-11-02](#day-21--2026-11-02) | Cancel one message, preserve another | synthetic | card | 1 |
| [2026-11-03](#day-22--2026-11-03) | Watch, warning and advisory coexist | synthetic | card | 3 |
| [2026-11-04](#day-23--2026-11-04) | Warning begins later than information expiry | synthetic | card | 1 |
| [2026-11-05](#day-24--2026-11-05) | Long event name and midnight validity | synthetic | card | 1 |
| [2026-11-06](#day-25--2026-11-06) | No active NWS messages | synthetic | empty | 0 |
| [2026-11-07](#day-26--2026-11-07) | Test and exercise suppression | synthetic | empty | 0 |
| [2026-11-08](#day-27--2026-11-08) | Expiry exactly at now | synthetic | empty | 0 |
| [2026-11-09](#day-28--2026-11-09) | All messages canceled | synthetic | empty | 0 |
| [2026-11-10](#day-29--2026-11-10) | Malformed expiry timestamp | synthetic | error | 0 |
| [2026-11-11](#day-30--2026-11-11) | Incomplete paginated response | synthetic | error | 0 |

26 rendered candidates · 26 actual pages · maximum 1 pages per candidate · 4 empty dates · 2 rejected dates · 0 proposal pages.


## Day 1 · 2026-10-13

**Real public Flood Warning replay** · **real public alert replay**

Unmodified official NWS point response captured 2026-10-13 for public polygon-derived point 33.88495,-80.98656 in South Carolina. Rendered in the fixed Boston display timezone solely to inspect typography. This was NOT a Boston alert. Original timestamps retained; source evidence is adjacent.

Input: [case 1 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:oid:2.49.0.1.840.0.e911d7d8f4e808cb649a251567412476cb9a1b85.002.1:1791884160` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|FLOOD WARNING         |
|UNTIL OCT 13 19:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 2 · 2026-10-14

**Wind Advisory** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 2 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-14:primary:1791986400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|WIND ADVISORY         |
|UNTIL OCT 14 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 3 · 2026-10-15

**Flood Watch** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 3 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-15:primary:1792072800` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|FLOOD WATCH           |
|UNTIL OCT 15 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 4 · 2026-10-16

**Severe Thunderstorm Warning** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 4 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-16:primary:1792159200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|SEVERE THUNDERSTORM   |
|WARNING               |
|UNTIL OCT 16 12:20    |
|EDT/NWS               |
|                      |
+----------------------+
```

## Day 5 · 2026-10-17

**Tornado Watch** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 5 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-17:primary:1792245600` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|TORNADO WATCH         |
|UNTIL OCT 17 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 6 · 2026-10-18

**Tornado Warning** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 6 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-18:primary:1792332000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|TORNADO WARNING       |
|UNTIL OCT 18 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 7 · 2026-10-19

**Flash Flood Watch** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 7 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-19:primary:1792418400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|FLASH FLOOD WATCH     |
|UNTIL OCT 19 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 8 · 2026-10-20

**Flash Flood Warning** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 8 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-20:primary:1792504800` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|FLASH FLOOD WARNING   |
|UNTIL OCT 20 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 9 · 2026-10-21

**Winter Storm Watch** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 9 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-21:primary:1792591200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|WINTER STORM WATCH    |
|UNTIL OCT 21 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 10 · 2026-10-22

**Winter Storm Warning** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 10 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-22:primary:1792677600` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|WINTER STORM WARNING  |
|UNTIL OCT 22 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 11 · 2026-10-23

**Winter Weather Advisory** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 11 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-23:primary:1792764000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|WINTER WEATHER        |
|ADVISORY              |
|UNTIL OCT 23 20:00    |
|EDT/NWS               |
|                      |
+----------------------+
```

## Day 12 · 2026-10-24

**Freezing Fog Advisory** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 12 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-24:primary:1792850400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|FREEZING FOG ADVISORY |
|UNTIL OCT 24 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 13 · 2026-10-25

**Heavy Freezing Spray Warning** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 13 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-25:primary:1792936800` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|HEAVY FREEZING SPRAY  |
|WARNING               |
|UNTIL OCT 25 20:00    |
|EDT/NWS               |
|                      |
+----------------------+
```

## Day 14 · 2026-10-26

**Hurricane Force Wind Watch** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 14 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-26:primary:1793023200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|HURRICANE FORCE WIND  |
|WATCH                 |
|UNTIL OCT 26 20:00    |
|EDT/NWS               |
|                      |
+----------------------+
```

## Day 15 · 2026-10-27

**Extreme Wind Warning** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 15 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-27:primary:1793109600` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|EXTREME WIND WARNING  |
|UNTIL OCT 27 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 16 · 2026-10-28

**Dense Smoke Advisory** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 16 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-28:primary:1793196000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|DENSE SMOKE ADVISORY  |
|UNTIL OCT 28 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 17 · 2026-10-29

**Lake Effect Snow Warning** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 17 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-29:primary:1793282400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|LAKE EFFECT SNOW      |
|WARNING               |
|UNTIL OCT 29 20:00    |
|EDT/NWS               |
|                      |
+----------------------+
```

## Day 18 · 2026-10-30

**Blizzard Warning** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 18 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-30:primary:1793368800` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|BLIZZARD WARNING      |
|UNTIL OCT 30 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 19 · 2026-10-31

**Air Quality Alert** · **synthetic**

Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.

Input: [case 19 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-10-31:primary:1793455200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|AIR QUALITY ALERT     |
|UNTIL OCT 31 20:00    |
|EDT/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 20 · 2026-11-01

**Update replaces the earlier watch** · **synthetic**

Synthetic CAP reference chain: show only the update. The November 1 validity uses EST after the clock change.

Input: [case 20 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-11-01:update:1793545200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|FLOOD WATCH           |
|UNTIL NOV 01 15:00    |
|EST/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 21 · 2026-11-02

**Cancel one message, preserve another** · **synthetic**

Synthetic out-of-season heat advisory remains while the referenced flood warning is canceled. Only the heat advisory should render.

Input: [case 21 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-11-02:survivor:1793628000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|HEAT ADVISORY         |
|UNTIL NOV 02 19:00    |
|EST/NWS               |
|                      |
|                      |
+----------------------+
```

## Day 22 · 2026-11-03

**Watch, warning and advisory coexist** · **synthetic**

Deliberately wild, synthetic three-message combination. Preserve WATCH/WARNING/ADVISORY and produce three ordinary rotation candidates without urgency priority.

Input: [case 22 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-11-03:watch:1793710800` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|HURRICANE FORCE WIND  |
|WATCH                 |
|UNTIL NOV 03 19:00    |
|EST/NWS               |
|                      |
+----------------------+
```

Candidate 2 · `nws:urn:preview:nws:2026-11-03:warning:1793714400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|HEAVY FREEZING SPRAY  |
|WARNING               |
|UNTIL NOV 03 19:00    |
|EST/NWS               |
|                      |
+----------------------+
```

Candidate 3 · `nws:urn:preview:nws:2026-11-03:advisory:1793718000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|WINTER WEATHER        |
|ADVISORY              |
|UNTIL NOV 03 19:00    |
|EST/NWS               |
|                      |
+----------------------+
```

## Day 23 · 2026-11-04

**Warning begins later than information expiry** · **synthetic**

Synthetic future-onset event. Active CAP information still renders; UNTIL uses the information expiry, not the event end two days later.

Input: [case 23 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-11-04:primary:1793800800` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|HURRICANE FORCE WIND  |
|WARNING               |
|UNTIL NOV 04 15:00    |
|EST/NWS               |
|                      |
+----------------------+
```

## Day 24 · 2026-11-05

**Long event name and midnight validity** · **synthetic**

Synthetic official long event name. Expiry crosses midnight in Boston and should retain its new calendar date.

Input: [case 24 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **card**.


Candidate 1 · `nws:urn:preview:nws:2026-11-05:primary:1793887200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|WEATHER DEPARTMENT    |
|HEAVY FREEZING SPRAY  |
|WARNING               |
|UNTIL NOV 06 00:00    |
|EST/NWS               |
|                      |
+----------------------+
```

## Day 25 · 2026-11-06

**No active NWS messages** · **synthetic**

A successful empty response means the channel is skipped.

Input: [case 25 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 26 · 2026-11-07

**Test and exercise suppression** · **synthetic**

Official-style test/exercise envelopes must never become board warnings.

Input: [case 26 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 27 · 2026-11-08

**Expiry exactly at now** · **synthetic**

Expiry is exclusive: an alert expiring exactly now is already ineligible.

Input: [case 27 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 28 · 2026-11-09

**All messages canceled** · **synthetic**

The cancellation removes its predecessor; cancellation text itself is not a card.

Input: [case 28 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 29 · 2026-11-10

**Malformed expiry timestamp** · **synthetic**

Malformed required validity field causes parser failure rather than claiming there are no alerts.

Input: [case 29 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **error**.

Rejected input: `NWS alerts returned an invalid or incomplete response.`. No fabricated fallback card is shown.


## Day 30 · 2026-11-11

**Incomplete paginated response** · **synthetic**

A response with a next page is incomplete; it must not silently replace the full local snapshot.

Input: [case 30 in the raw JSON](fixtures/nws_alerts/cases.json) · Adapter result: **error**.

Rejected input: `NWS alerts returned an invalid or incomplete response.`. No fabricated fallback card is shown.

