# Daylight ledger · 30-day formatting preview

[All channels](README.md) · [Design review](DESIGN-REVIEW.md) · [Raw fixture inputs](fixtures/daylight_ledger/cases.json)

October 13–November 11, 2026. Each interior is exactly **6 rows × 22 grapheme cells**. Borders are guides, not displayed content. Blank cells and page breaks are preserved. A Markdown font may give emoji a different width from one actual board cell. Working home-relative adapters use America/New_York and each case's explicit UTC clock. Planned fixtures identify any observer or time-zone overrides in their inputs.

**No live adapter exists.** Actual production output is **no live card** on every date below. Proposed pages are authored layout sketches passed only through the real generic paginator. Raw inputs are proposed contracts or synthetic provider-shaped fixtures; no implemented adapter converts them into these pages. These are neither predictions nor a completed integration.

## Coverage

| Date | Scenario | Provenance | Result | Pages |
|---|---|---|---|---:|
| [2026-10-13](#day-1--2026-10-13) | Early autumn ledger | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-14](#day-2--2026-10-14) | Civil dawn variant | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-15](#day-3--2026-10-15) | Sunset countdown | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-16](#day-4--2026-10-16) | Longer yesterday | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-17](#day-5--2026-10-17) | A week of shortening | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-18](#day-6--2026-10-18) | Solar noon off the clock hour | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-19](#day-7--2026-10-19) | Minute rounding | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-20](#day-8--2026-10-20) | Seconds retained in change | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-21](#day-9--2026-10-21) | Wide weekly difference | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-22](#day-10--2026-10-22) | Dawn and dusk comparison | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-23](#day-11--2026-10-23) | Late October ledger | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-24](#day-12--2026-10-24) | European DST has no effect here | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-25](#day-13--2026-10-25) | US zone remains daylight time | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-26](#day-14--2026-10-26) | Compact total daylight | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-27](#day-15--2026-10-27) | Theoretical sunrise label | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-28](#day-16--2026-10-28) | Ten-hour threshold approaching | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-29](#day-17--2026-10-29) | Week comparison survives month end | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-30](#day-18--2026-10-30) | One date / one deterministic ledger | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-31](#day-19--2026-10-31) | Last day before US fallback | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-01](#day-20--2026-11-01) | Fallback does not create daylight | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-02](#day-21--2026-11-02) | Solar noon now reads before twelve | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-03](#day-22--2026-11-03) | Early sunset clock | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-04](#day-23--2026-11-04) | Civil twilight adds usable light | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-05](#day-24--2026-11-05) | Steady shrinking day | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-06](#day-25--2026-11-06) | Long nights approaching | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-07](#day-26--2026-11-07) | Rounded sunset countdown | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-08](#day-27--2026-11-08) | Near-equatorial short change | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-09](#day-28--2026-11-09) | Southern growing daylight | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-10](#day-29--2026-11-10) | Polar night / no sunrise | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-11](#day-30--2026-11-11) | Polar day / no sunset | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |

0 rendered candidates · 0 actual pages · maximum 0 pages per candidate · 0 empty dates · 0 rejected dates · 58 proposal pages.


## Day 1 · 2026-10-13

**Early autumn ledger** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 1 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:55         |
|SUNSET 18:07          |
|SOLAR NOON 12:31      |
|DAYLIGHT 11H 12M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 2 · 2026-10-14

**Civil dawn variant** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 2 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:56         |
|SUNSET 18:05          |
|SOLAR NOON 12:30      |
|DAYLIGHT 11H 09M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|CIVIL DAWN 06:27      |
|CIVIL DUSK 18:34      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 3 · 2026-10-15

**Sunset countdown** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 3 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:57         |
|SUNSET 18:04          |
|SOLAR NOON 12:30      |
|DAYLIGHT 11H 07M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|SUNSET IN ~6H 04M     |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 4 · 2026-10-16

**Longer yesterday** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 4 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:58         |
|SUNSET 18:02          |
|SOLAR NOON 12:30      |
|DAYLIGHT 11H 04M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 5 · 2026-10-17

**A week of shortening** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 5 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:59         |
|SUNSET 18:01          |
|SOLAR NOON 12:30      |
|DAYLIGHT 11H 01M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 6 · 2026-10-18

**Solar noon off the clock hour** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 6 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:01         |
|SUNSET 17:59          |
|SOLAR NOON 12:30      |
|DAYLIGHT 10H 58M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 7 · 2026-10-19

**Minute rounding** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 7 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:02         |
|SUNSET 17:58          |
|SOLAR NOON 12:30      |
|DAYLIGHT 10H 56M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 8 · 2026-10-20

**Seconds retained in change** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 8 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:03         |
|SUNSET 17:56          |
|SOLAR NOON 12:29      |
|DAYLIGHT 10H 53M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 9 · 2026-10-21

**Wide weekly difference** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 9 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:04         |
|SUNSET 17:55          |
|SOLAR NOON 12:29      |
|DAYLIGHT 10H 50M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 10 · 2026-10-22

**Dawn and dusk comparison** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 10 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:05         |
|SUNSET 17:53          |
|SOLAR NOON 12:29      |
|DAYLIGHT 10H 48M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|CIVIL DAWN 06:36      |
|CIVIL DUSK 18:22      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 11 · 2026-10-23

**Late October ledger** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 11 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:07         |
|SUNSET 17:52          |
|SOLAR NOON 12:29      |
|DAYLIGHT 10H 45M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 12 · 2026-10-24

**European DST has no effect here** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 12 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:08         |
|SUNSET 17:50          |
|SOLAR NOON 12:29      |
|DAYLIGHT 10H 42M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 13 · 2026-10-25

**US zone remains daylight time** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 13 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:09         |
|SUNSET 17:49          |
|SOLAR NOON 12:29      |
|DAYLIGHT 10H 40M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 14 · 2026-10-26

**Compact total daylight** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 14 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:10         |
|SUNSET 17:47          |
|SOLAR NOON 12:29      |
|DAYLIGHT 10H 37M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 15 · 2026-10-27

**Theoretical sunrise label** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 15 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:11         |
|SUNSET 17:46          |
|SOLAR NOON 12:28      |
|DAYLIGHT 10H 34M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 16 · 2026-10-28

**Ten-hour threshold approaching** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 16 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:13         |
|SUNSET 17:44          |
|SOLAR NOON 12:28      |
|DAYLIGHT 10H 32M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 17 · 2026-10-29

**Week comparison survives month end** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 17 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:14         |
|SUNSET 17:43          |
|SOLAR NOON 12:28      |
|DAYLIGHT 10H 29M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 18 · 2026-10-30

**One date / one deterministic ledger** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 18 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:15         |
|SUNSET 17:41          |
|SOLAR NOON 12:28      |
|DAYLIGHT 10H 26M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 19 · 2026-10-31

**Last day before US fallback** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 19 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 07:16         |
|SUNSET 17:40          |
|SOLAR NOON 12:28      |
|DAYLIGHT 10H 23M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 20 · 2026-11-01

**Fallback does not create daylight** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 20 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:17         |
|SUNSET 16:38          |
|SOLAR NOON 11:28      |
|DAYLIGHT 10H 21M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 21 · 2026-11-02

**Solar noon now reads before twelve** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 21 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:19         |
|SUNSET 16:37          |
|SOLAR NOON 11:28      |
|DAYLIGHT 10H 18M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 22 · 2026-11-03

**Early sunset clock** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 22 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:20         |
|SUNSET 16:35          |
|SOLAR NOON 11:27      |
|DAYLIGHT 10H 15M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 23 · 2026-11-04

**Civil twilight adds usable light** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 23 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:21         |
|SUNSET 16:34          |
|SOLAR NOON 11:27      |
|DAYLIGHT 10H 13M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|CIVIL DAWN 05:52      |
|CIVIL DUSK 17:03      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 24 · 2026-11-05

**Steady shrinking day** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 24 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:22         |
|SUNSET 16:32          |
|SOLAR NOON 11:27      |
|DAYLIGHT 10H 10M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 25 · 2026-11-06

**Long nights approaching** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 25 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:23         |
|SUNSET 16:31          |
|SOLAR NOON 11:27      |
|DAYLIGHT 10H 07M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 26 · 2026-11-07

**Rounded sunset countdown** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 26 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:25         |
|SUNSET 16:29          |
|SOLAR NOON 11:27      |
|DAYLIGHT 10H 04M      |
|-2M 42S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|-18M 54S THIS WEEK    |
|SUNSET IN ~5H 30M     |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 27 · 2026-11-08

**Near-equatorial short change** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 27 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 06:58         |
|SUNSET 19:07          |
|SOLAR NOON 13:02      |
|DAYLIGHT 12H 09M      |
|+0M 01S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|+0M 08S THIS WEEK     |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 28 · 2026-11-09

**Southern growing daylight** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 28 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|SUNRISE 05:48         |
|SUNSET 19:33          |
|SOLAR NOON 12:40      |
|DAYLIGHT 13H 45M      |
|+1M 52S TODAY         |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|+13M 40S THIS WEEK    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 29 · 2026-11-10

**Polar night / no sunrise** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 29 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|THE SUN STAYS BELOW   |
|THE HORIZON TODAY     |
|DAYLIGHT 0H 00M       |
|                      |
|                      |
+----------------------+
```

## Day 30 · 2026-11-11

**Polar day / no sunset** · **Synthetic design proposal; no production adapter or verified prediction**

Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.

Input: [case 30 in the raw JSON](fixtures/daylight_ledger/cases.json) · Adapter result: **unimplemented**.

Source: <https://rhodesmill.org/skyfield/almanac.html>

Source: <https://gml.noaa.gov/grad/solcalc/calcdetails.html>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|THE DAYLIGHT LEDGER   |
|THE SUN STAYS ABOVE   |
|THE HORIZON TODAY     |
|DAYLIGHT 24H 00M      |
|                      |
|                      |
+----------------------+
```
