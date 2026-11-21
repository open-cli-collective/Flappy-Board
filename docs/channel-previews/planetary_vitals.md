# Planetary vitals · 30-day formatting preview

[All channels](README.md) · [Design review](DESIGN-REVIEW.md) · [Raw fixture inputs](fixtures/planetary_vitals/cases.json)

October 13–November 11, 2026. Each interior is exactly **6 rows × 22 grapheme cells**. Borders are guides, not displayed content. Blank cells and page breaks are preserved. A Markdown font may give emoji a different width from one actual board cell. Working home-relative adapters use America/New_York and each case's explicit UTC clock. Planned fixtures identify any observer or time-zone overrides in their inputs.

**No live adapter exists.** Actual production output is **no live card** on every date below. Proposed pages are authored layout sketches passed only through the real generic paginator. Raw inputs are proposed contracts or synthetic provider-shaped fixtures; no implemented adapter converts them into these pages. These are neither predictions nor a completed integration.

## Coverage

| Date | Scenario | Provenance | Result | Pages |
|---|---|---|---|---:|
| [2026-10-13](#day-1--2026-10-13) | Quiet magnetic field | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-14](#day-2--2026-10-14) | Slightly unsettled field | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-15](#day-3--2026-10-15) | Active field | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-16](#day-4--2026-10-16) | Kp five / G1 context | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-17](#day-5--2026-10-17) | Kp six / G2 context | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-18](#day-6--2026-10-18) | Kp seven / G3 context | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-19](#day-7--2026-10-19) | Kp eight / G4 context | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-20](#day-8--2026-10-20) | Kp nine / G5 context | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-21](#day-9--2026-10-21) | Missing CO2 / other lines survive | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-22](#day-10--2026-10-22) | Missing Kp / other lines survive | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-23](#day-11--2026-10-23) | Only local orbit remains | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-24](#day-12--2026-10-24) | CO2 missing-value sentinel | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-25](#day-13--2026-10-25) | Older weekly CO2 is still labeled | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-26](#day-14--2026-10-26) | Kp just inside one-day window | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-27](#day-15--2026-10-27) | Kp older than one day omitted | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-28](#day-16--2026-10-28) | Fractional Kp stays fractional | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-29](#day-17--2026-10-29) | CO2 nearest whole ppm | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-30](#day-18--2026-10-30) | Small weekly CO2 change | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-31](#day-19--2026-10-31) | Sun distance to a tenth million miles | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-01](#day-20--2026-11-01) | Earth orbital-speed variant | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-02](#day-21--2026-11-02) | Five valid CO2 days | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-03](#day-22--2026-11-03) | Single valid CO2 day | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-04](#day-23--2026-11-04) | Zero valid CO2 days | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-05](#day-24--2026-11-05) | Kp malformed numeric field | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-06](#day-25--2026-11-06) | Kp future timestamp | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-07](#day-26--2026-11-07) | Unsorted Kp rows | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-08](#day-27--2026-11-08) | Two weekly readings / select latest valid | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-09](#day-28--2026-11-09) | Newest weekly reading missing | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-10](#day-29--2026-11-10) | Sparse card with CO2 and distance | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-11](#day-30--2026-11-11) | All three compact lines | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |

0 rendered candidates · 0 actual pages · maximum 0 pages per candidate · 0 empty dates · 0 rejected dates · 30 proposal pages.


## Day 1 · 2026-10-13

**Quiet magnetic field** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 1 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~423 PPM|
|WEEK OF OCT 05        |
|SUN ~92.6M MI AWAY    |
|KP 1 / QUIET          |
|                      |
+----------------------+
```

## Day 2 · 2026-10-14

**Slightly unsettled field** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 2 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~423 PPM|
|WEEK OF OCT 05        |
|SUN ~92.6M MI AWAY    |
|KP 3 / UNSETTLED      |
|                      |
+----------------------+
```

## Day 3 · 2026-10-15

**Active field** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 3 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~423 PPM|
|WEEK OF OCT 05        |
|SUN ~92.6M MI AWAY    |
|KP 4 / ACTIVE         |
|                      |
+----------------------+
```

## Day 4 · 2026-10-16

**Kp five / G1 context** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 4 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~423 PPM|
|WEEK OF OCT 05        |
|SUN ~92.5M MI AWAY    |
|KP 5 / GEOMAGNETIC    |
|STORM                 |
+----------------------+
```

## Day 5 · 2026-10-17

**Kp six / G2 context** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 5 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~423 PPM|
|WEEK OF OCT 05        |
|SUN ~92.5M MI AWAY    |
|KP 6 / GEOMAGNETIC    |
|STORM                 |
+----------------------+
```

## Day 6 · 2026-10-18

**Kp seven / G3 context** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 6 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~423 PPM|
|WEEK OF OCT 05        |
|SUN ~92.5M MI AWAY    |
|KP 7 / GEOMAGNETIC    |
|STORM                 |
+----------------------+
```

## Day 7 · 2026-10-19

**Kp eight / G4 context** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 7 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 05        |
|SUN ~92.5M MI AWAY    |
|KP 8 / GEOMAGNETIC    |
|STORM                 |
+----------------------+
```

## Day 8 · 2026-10-20

**Kp nine / G5 context** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 8 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 12        |
|SUN ~92.4M MI AWAY    |
|KP 9 / GEOMAGNETIC    |
|STORM                 |
+----------------------+
```

## Day 9 · 2026-10-21

**Missing CO2 / other lines survive** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 9 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|SUN ~92.4M MI AWAY    |
|KP 2 / QUIET          |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 10 · 2026-10-22

**Missing Kp / other lines survive** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 10 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 12        |
|SUN ~92.4M MI AWAY    |
|                      |
|                      |
+----------------------+
```

## Day 11 · 2026-10-23

**Only local orbit remains** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 11 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|SUN ~92.4M MI AWAY    |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 12 · 2026-10-24

**CO2 missing-value sentinel** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 12 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|SUN ~92.3M MI AWAY    |
|KP 1 / QUIET          |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 13 · 2026-10-25

**Older weekly CO2 is still labeled** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 13 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF SEP 07        |
|SUN ~92.3M MI AWAY    |
|KP 2 / QUIET          |
|                      |
+----------------------+
```

## Day 14 · 2026-10-26

**Kp just inside one-day window** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 14 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 12        |
|SUN ~92.3M MI AWAY    |
|KP 3 / UNSETTLED      |
|                      |
+----------------------+
```

## Day 15 · 2026-10-27

**Kp older than one day omitted** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 15 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 19        |
|SUN ~92.3M MI AWAY    |
|                      |
|                      |
+----------------------+
```

## Day 16 · 2026-10-28

**Fractional Kp stays fractional** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 16 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 19        |
|SUN ~92.3M MI AWAY    |
|KP 2.67 / QUIET       |
|                      |
+----------------------+
```

## Day 17 · 2026-10-29

**CO2 nearest whole ppm** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 17 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 19        |
|SUN ~92.2M MI AWAY    |
|KP 0.33 / QUIET       |
|                      |
+----------------------+
```

## Day 18 · 2026-10-30

**Small weekly CO2 change** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 18 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 19        |
|SUN ~92.2M MI AWAY    |
|KP 1.67 / QUIET       |
|                      |
+----------------------+
```

## Day 19 · 2026-10-31

**Sun distance to a tenth million miles** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 19 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 19        |
|SUN ~92.2M MI AWAY    |
|KP 2 / QUIET          |
|                      |
+----------------------+
```

## Day 20 · 2026-11-01

**Earth orbital-speed variant** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 20 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 19        |
|SUN ~92.2M MI AWAY    |
|KP 3.33 / UNSETTLED   |
|ORBIT ~67,086 MPH     |
+----------------------+
```

## Day 21 · 2026-11-02

**Five valid CO2 days** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 21 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~424 PPM|
|WEEK OF OCT 19        |
|SUN ~92.1M MI AWAY    |
|KP 2 / QUIET          |
|                      |
+----------------------+
```

## Day 22 · 2026-11-03

**Single valid CO2 day** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 22 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~425 PPM|
|WEEK OF OCT 26        |
|SUN ~92.1M MI AWAY    |
|KP 1 / QUIET          |
|                      |
+----------------------+
```

## Day 23 · 2026-11-04

**Zero valid CO2 days** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 23 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|SUN ~92.1M MI AWAY    |
|KP 1 / QUIET          |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 24 · 2026-11-05

**Kp malformed numeric field** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 24 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~425 PPM|
|WEEK OF OCT 26        |
|SUN ~92.1M MI AWAY    |
|                      |
|                      |
+----------------------+
```

## Day 25 · 2026-11-06

**Kp future timestamp** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 25 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~425 PPM|
|WEEK OF OCT 26        |
|SUN ~92.0M MI AWAY    |
|                      |
|                      |
+----------------------+
```

## Day 26 · 2026-11-07

**Unsorted Kp rows** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 26 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~425 PPM|
|WEEK OF OCT 26        |
|SUN ~92.0M MI AWAY    |
|KP 4 / ACTIVE         |
|                      |
+----------------------+
```

## Day 27 · 2026-11-08

**Two weekly readings / select latest valid** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 27 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~426 PPM|
|WEEK OF NOV 02        |
|SUN ~92.0M MI AWAY    |
|KP 1 / QUIET          |
|                      |
+----------------------+
```

## Day 28 · 2026-11-09

**Newest weekly reading missing** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 28 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~425 PPM|
|WEEK OF OCT 26        |
|SUN ~92.0M MI AWAY    |
|KP 2 / QUIET          |
|                      |
+----------------------+
```

## Day 29 · 2026-11-10

**Sparse card with CO2 and distance** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 29 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~425 PPM|
|WEEK OF NOV 02        |
|SUN ~92.0M MI AWAY    |
|                      |
|                      |
+----------------------+
```

## Day 30 · 2026-11-11

**All three compact lines** · **Synthetic design proposal; no production adapter or verified prediction**

Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.

Input: [case 30 in the raw JSON](fixtures/planetary_vitals/cases.json) · Adapter result: **unimplemented**.

Source: <https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt>

Source: <https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json>

Source: <https://www.swpc.noaa.gov/products/planetary-k-index>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|PLANETARY VITALS      |
|MAUNA LOA CO₂ ~425 PPM|
|WEEK OF NOV 02        |
|SUN ~91.9M MI AWAY    |
|KP 0 / QUIET          |
|                      |
+----------------------+
```
