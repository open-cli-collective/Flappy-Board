# Aircraft · 30-day formatting preview

[All channels](README.md) · [Design review](DESIGN-REVIEW.md) · [Raw fixture inputs](fixtures/aircraft/cases.json)

October 13–November 11, 2026. Each interior is exactly **6 rows × 22 grapheme cells**. Borders are guides, not displayed content. Blank cells and page breaks are preserved. A Markdown font may give emoji a different width from one actual board cell. Working home-relative adapters use America/New_York and each case's explicit UTC clock. Planned fixtures identify any observer or time-zone overrides in their inputs.

**Working content path.** Each case below is passed through the current parser/adapter and production pagination. These are independent content snapshots, not a simulation of the live schedule or real forecasts. Each candidate is shown; eligibility, budgets, dwell, and repeat policies still govern actual playback.

**Route coverage:** four cases add explicitly synthetic, normalized VRS lookup results outside the raw ADSB.lol payload. They exercise the real `enrich_aircraft` plausibility check and continuation-page fitter. This preview does not replay VRS release downloads, CSV imports, or cache refreshes; a LISTED route is not a confirmed live flight plan.

## Coverage

| Date | Scenario | Provenance | Result | Pages |
|---|---|---|---|---:|
| [2026-10-13](#day-1--2026-10-13) | Commercial jet / complete identity | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight; includes a synthetic normalized VRS cache result, not a live flight plan | card | 2 |
| [2026-10-14](#day-2--2026-10-14) | Private piston / low and slow | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-15](#day-3--2026-10-15) | Helicopter / neighborhood height | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-16](#day-4--2026-10-16) | First-responder profile / supplied identity | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-17](#day-5--2026-10-17) | Business jet / fast regional transit | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight; includes a synthetic normalized VRS cache result, not a live flight plan | card | 2 |
| [2026-10-18](#day-6--2026-10-18) | Military transport profile | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight; includes a synthetic normalized VRS cache result, not a live flight plan | card | 2 |
| [2026-10-19](#day-7--2026-10-19) | Glider / no speed field | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-20](#day-8--2026-10-20) | Ultralight / compact identity | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-21](#day-9--2026-10-21) | Balloon / zero ground speed | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-22](#day-10--2026-10-22) | Anonymous non-ICAO track | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-23](#day-11--2026-10-23) | Registration only | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-24](#day-12--2026-10-24) | Callsign only / sparse but valid | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-25](#day-13--2026-10-25) | Type only / no flight identity | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-26](#day-14--2026-10-26) | Position and observation only | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-27](#day-15--2026-10-27) | GNSS fallback after invalid barometric altitude | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-28](#day-16--2026-10-28) | Altitude absent / motion preserved | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-29](#day-17--2026-10-29) | Invalid speed / compass survives | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-30](#day-18--2026-10-30) | Invalid track / speed survives | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-10-31](#day-19--2026-10-31) | Upper accepted speed boundary | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight; includes a synthetic normalized VRS cache result, not a live flight plan | card | 1 |
| [2026-11-01](#day-20--2026-11-01) | Upper accepted altitude boundary | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-11-02](#day-21--2026-11-02) | Negative reported altitude | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-11-03](#day-22--2026-11-03) | Last-position fallback | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-11-04](#day-23--2026-11-04) | Position at the freshness boundary | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-11-05](#day-24--2026-11-05) | Maximum identity lengths / continuation anchors | Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight | card | 1 |
| [2026-11-06](#day-25--2026-11-06) | Too old / position age 181 seconds | Synthetic ADSB.lol v2 boundary fixture for the existing production parser | empty | 0 |
| [2026-11-07](#day-26--2026-11-07) | Outside the search region | Synthetic ADSB.lol v2 boundary fixture for the existing production parser | empty | 0 |
| [2026-11-08](#day-27--2026-11-08) | Ground vehicle is excluded | Synthetic ADSB.lol v2 boundary fixture for the existing production parser | empty | 0 |
| [2026-11-09](#day-28--2026-11-09) | Invalid transponder identity | Synthetic ADSB.lol v2 boundary fixture for the existing production parser | empty | 0 |
| [2026-11-10](#day-29--2026-11-10) | Provider clock too far in the future | Synthetic ADSB.lol v2 boundary fixture for the existing production parser | error | 0 |
| [2026-11-11](#day-30--2026-11-11) | Provider reports an error | Synthetic ADSB.lol v2 boundary fixture for the existing production parser | error | 0 |

24 rendered candidates · 27 actual pages · maximum 2 pages per candidate · 4 empty dates · 2 rejected dates · 0 proposal pages.


## Day 1 · 2026-10-13

**Commercial jet / complete identity** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight; includes a synthetic normalized VRS cache result, not a live flight plan**

All available identity fields exercise the normal multipart layout; Top-level listedRoutes is a normalized cache fixture, outside the ADSB.lol raw payload; the actual enrichment code should append a LISTED route

Input: [case 1 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

Source: <https://github.com/adsblol/vrs-standing-data>


Candidate 1 · `aircraft:ab0000` · 2 pages · 90 seconds total dwell

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO101          |
|REG N101DM            |
|TYPE A320             |
|ALT ~32000 FT BARO    |
|~510 MPH TO E         |
|OBSERVED 11:59        |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO101          |
|LISTED BOS > LAX      |
|OBSERVED 11:59        |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 2 · 2026-10-14

**Private piston / low and slow** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

General aviation is eligible without an overhead projection; route enrichment deliberately omitted

Input: [case 2 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0001` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL N202DM           |
|REG N202DM            |
|TYPE C172             |
|ALT ~1600 FT BARO     |
|~100 MPH TO NE        |
|OBSERVED 11:59        |
+----------------------+
```

## Day 3 · 2026-10-15

**Helicopter / neighborhood height** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Rotorcraft category A7 is retained; route enrichment deliberately omitted

Input: [case 3 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0002` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO303          |
|REG N303DM            |
|TYPE R44              |
|ALT ~700 FT BARO      |
|~80 MPH TO S          |
|OBSERVED 11:59        |
+----------------------+
```

## Day 4 · 2026-10-16

**First-responder profile / supplied identity** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Fictional medical-style callsign is source data; no mission inference is added to the card; route enrichment deliberately omitted

Input: [case 4 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0003` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL MEDDEMO4         |
|REG N404DM            |
|TYPE H135             |
|ALT ~1800 FT BARO     |
|~140 MPH TO NW        |
|OBSERVED 11:59        |
+----------------------+
```

## Day 5 · 2026-10-17

**Business jet / fast regional transit** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight; includes a synthetic normalized VRS cache result, not a live flight plan**

Private fixed-wing identity with a longer type code; Top-level listedRoutes is a normalized cache fixture, outside the ADSB.lol raw payload; the actual enrichment code should append a LISTED route

Input: [case 5 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

Source: <https://github.com/adsblol/vrs-standing-data>


Candidate 1 · `aircraft:ab0004` · 2 pages · 90 seconds total dwell

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO505          |
|REG N505DM            |
|TYPE C56X             |
|ALT ~24000 FT BARO    |
|~450 MPH TO W         |
|OBSERVED 11:59        |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO505          |
|LISTED BOS > JFK      |
|OBSERVED 11:59        |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 6 · 2026-10-18

**Military transport profile** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight; includes a synthetic normalized VRS cache result, not a live flight plan**

Military flag is fixture metadata; the current card displays only supported fields; Top-level listedRoutes is a normalized cache fixture, outside the ADSB.lol raw payload; the actual enrichment code should append a LISTED route

Input: [case 6 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

Source: <https://github.com/adsblol/vrs-standing-data>


Candidate 1 · `aircraft:ab0005` · 2 pages · 90 seconds total dwell

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMORCH6         |
|REG DEMO06            |
|TYPE C130             |
|ALT ~13500 FT BARO    |
|~310 MPH TO SE        |
|OBSERVED 11:59        |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMORCH6         |
|LISTED BOS > LHR      |
|OBSERVED 11:59        |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 7 · 2026-10-19

**Glider / no speed field** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Direction alone remains useful when speed is missing; route enrichment deliberately omitted

Input: [case 7 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0006` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|REG N707DM            |
|TYPE GLID             |
|ALT ~5100 FT BARO     |
|TRAVELING SW          |
|OBSERVED 11:59        |
|                      |
+----------------------+
```

## Day 8 · 2026-10-20

**Ultralight / compact identity** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Low reported altitude is valid airborne data; route enrichment deliberately omitted

Input: [case 8 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0007` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|REG N808DM            |
|TYPE ULAC             |
|ALT ~900 FT BARO      |
|~50 MPH TO N          |
|OBSERVED 11:59        |
|                      |
+----------------------+
```

## Day 9 · 2026-10-21

**Balloon / zero ground speed** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Zero is a valid speed, not a missing value; route enrichment deliberately omitted

Input: [case 9 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0008` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO809          |
|TYPE BALL             |
|ALT ~2200 FT BARO     |
|~0 MPH                |
|OBSERVED 11:59        |
|                      |
+----------------------+
```

## Day 10 · 2026-10-22

**Anonymous non-ICAO track** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

The ~ address prefix stays internal; the heading is NEARBY AIRCRAFT; route enrichment deliberately omitted

Input: [case 10 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:~abc109` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|NEARBY AIRCRAFT       |
|ALT ~7600 FT BARO     |
|~180 MPH TO N         |
|OBSERVED 11:59        |
|                      |
|                      |
+----------------------+
```

## Day 11 · 2026-10-23

**Registration only** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

A registration can carry the identity without a callsign; route enrichment deliberately omitted

Input: [case 11 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab000a` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|REG G-DEMO            |
|ALT ~4100 FT BARO     |
|~160 MPH TO E         |
|OBSERVED 11:59        |
|                      |
|                      |
+----------------------+
```

## Day 12 · 2026-10-24

**Callsign only / sparse but valid** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

No fabricated altitude, route, or flight number is added; route enrichment deliberately omitted

Input: [case 12 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab000b` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO1112         |
|OBSERVED 11:59        |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 13 · 2026-10-25

**Type only / no flight identity** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

TYPE becomes the source-backed identity anchor; route enrichment deliberately omitted

Input: [case 13 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab000c` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|TYPE B738             |
|ALT ~28000 FT BARO    |
|~480 MPH TO NW        |
|OBSERVED 11:59        |
|                      |
|                      |
+----------------------+
```

## Day 14 · 2026-10-26

**Position and observation only** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

The existing adapter allows this reduced nearby-aircraft card; review whether it has enough interest; route enrichment deliberately omitted

Input: [case 14 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab000d` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|NEARBY AIRCRAFT       |
|OBSERVED 11:59        |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 15 · 2026-10-27

**GNSS fallback after invalid barometric altitude** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Out-of-range BARO is omitted and a valid GNSS altitude is labeled correctly; route enrichment deliberately omitted

Input: [case 15 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab000e` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO1515         |
|REG N014DM            |
|TYPE C172             |
|ALT ~9300 FT GNSS     |
|~190 MPH TO S         |
|OBSERVED 11:59        |
+----------------------+
```

## Day 16 · 2026-10-28

**Altitude absent / motion preserved** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Optional altitude does not remove a fresh airborne track; route enrichment deliberately omitted

Input: [case 16 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab000f` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO1616         |
|REG N015DM            |
|TYPE C172             |
|~240 MPH TO N         |
|OBSERVED 11:59        |
|                      |
+----------------------+
```

## Day 17 · 2026-10-29

**Invalid speed / compass survives** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Negative speed is omitted; TRAVELING E remains; route enrichment deliberately omitted

Input: [case 17 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0010` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO1717         |
|REG N016DM            |
|TYPE C172             |
|ALT ~7000 FT BARO     |
|TRAVELING E           |
|OBSERVED 11:59        |
+----------------------+
```

## Day 18 · 2026-10-30

**Invalid track / speed survives** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Invalid heading is omitted without inventing a direction; route enrichment deliberately omitted

Input: [case 18 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0011` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO1818         |
|REG N017DM            |
|TYPE C172             |
|ALT ~10000 FT BARO    |
|~230 MPH              |
|OBSERVED 11:59        |
+----------------------+
```

## Day 19 · 2026-10-31

**Upper accepted speed boundary** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight; includes a synthetic normalized VRS cache result, not a live flight plan**

Intentional adapter-limit fixture, not an ordinary aircraft performance claim; Top-level listedRoutes is a normalized cache fixture, outside the ADSB.lol raw payload; the SFO-HNL pair should fail the actual local plausibility check

Input: [case 19 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

Source: <https://github.com/adsblol/vrs-standing-data>


Candidate 1 · `aircraft:ab0012` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO1919         |
|REG N018DM            |
|TYPE C172             |
|ALT ~60000 FT BARO    |
|~1730 MPH TO W        |
|OBSERVED 11:59        |
+----------------------+
```

## Day 20 · 2026-11-01

**Upper accepted altitude boundary** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Intentional 100000 ft boundary makes altitude wrapping visible; route enrichment deliberately omitted

Input: [case 20 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0013` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO2020         |
|REG N019DM            |
|TYPE BALL             |
|ALT ~100000 FT BARO   |
|~10 MPH TO NE         |
|OBSERVED 10:59        |
+----------------------+
```

## Day 21 · 2026-11-02

**Negative reported altitude** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Retains an accepted reported altitude; never calls it height above home; route enrichment deliberately omitted

Input: [case 21 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0014` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO2121         |
|REG N020DM            |
|TYPE C172             |
|ALT ~-1000 FT BARO    |
|~100 MPH TO S         |
|OBSERVED 10:59        |
+----------------------+
```

## Day 22 · 2026-11-03

**Last-position fallback** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Fresh lastPosition is a legitimate source position; route enrichment deliberately omitted

Input: [case 22 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0015` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO2222         |
|REG N021DM            |
|TYPE C172             |
|ALT ~2300 FT BARO     |
|~120 MPH TO SW        |
|OBSERVED 10:58        |
+----------------------+
```

## Day 23 · 2026-11-04

**Position at the freshness boundary** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Exactly 180 seconds old is still accepted; OBSERVED remains three minutes earlier; route enrichment deliberately omitted

Input: [case 23 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0016` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL DEMO2323         |
|REG N022DM            |
|TYPE C172             |
|ALT ~36000 FT BARO    |
|~550 MPH TO SE        |
|OBSERVED 10:57        |
+----------------------+
```

## Day 24 · 2026-11-05

**Maximum identity lengths / continuation anchors** · **Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight**

Adapter-limit strings exercise identity and OBSERVED on every page; not real registration conventions; route enrichment deliberately omitted

Input: [case 24 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **card**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>


Candidate 1 · `aircraft:ab0017` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|CALL SYNTHETICFLT0123 |
|REG N123456789012345  |
|TYPE TESTTYPE         |
|ALT ~100000 FT BARO   |
|~1730 MPH TO NW       |
|OBSERVED 10:59        |
+----------------------+
```

## Day 25 · 2026-11-06

**Too old / position age 181 seconds** · **Synthetic ADSB.lol v2 boundary fixture for the existing production parser**

Position exceeds the freshness gate

Input: [case 25 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **empty**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 26 · 2026-11-07

**Outside the search region** · **Synthetic ADSB.lol v2 boundary fixture for the existing production parser**

Fifty nautical miles is beyond the forty-nautical-mile region

Input: [case 26 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **empty**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 27 · 2026-11-08

**Ground vehicle is excluded** · **Synthetic ADSB.lol v2 boundary fixture for the existing production parser**

Ground emitter cannot become an aircraft card

Input: [case 27 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **empty**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 28 · 2026-11-09

**Invalid transponder identity** · **Synthetic ADSB.lol v2 boundary fixture for the existing production parser**

Malformed identity is excluded rather than displayed as a flight number

Input: [case 28 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **empty**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 29 · 2026-11-10

**Provider clock too far in the future** · **Synthetic ADSB.lol v2 boundary fixture for the existing production parser**

Provider time is sixteen seconds ahead, beyond the accepted fifteen-second tolerance

Input: [case 29 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **error**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

Rejected input: `Aircraft provider returned unusable data.`. No fabricated fallback card is shown.


## Day 30 · 2026-11-11

**Provider reports an error** · **Synthetic ADSB.lol v2 boundary fixture for the existing production parser**

A provider error envelope is an error, not an empty sky

Input: [case 30 in the raw JSON](fixtures/aircraft/cases.json) · Adapter result: **error**.

Source: <https://www.adsb.lol/docs/open-data/api/>

Source: <https://github.com/wiedehopf/readsb/blob/dev/README-json.md>

Rejected input: `Aircraft provider returned unusable data.`. No fabricated fallback card is shown.

