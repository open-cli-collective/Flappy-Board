# Home weather · 30-day formatting preview

[All channels](README.md) · [Design review](DESIGN-REVIEW.md) · [Raw fixture inputs](fixtures/home_weather/cases.json)

October 13–November 11, 2026. Each interior is exactly **6 rows × 22 grapheme cells**. Borders are guides, not displayed content. Blank cells and page breaks are preserved. A Markdown font may give emoji a different width from one actual board cell. Working home-relative adapters use America/New_York and each case's explicit UTC clock. Planned fixtures identify any observer or time-zone overrides in their inputs.

**Working content path.** Each case below is passed through the current parser/adapter and production pagination. These are independent content snapshots, not a simulation of the live schedule or real forecasts. Each candidate is shown; eligibility, budgets, dwell, and repeat policies still govern actual playback.

## Coverage

| Date | Scenario | Provenance | Result | Pages |
|---|---|---|---|---:|
| [2026-10-13](#day-1--2026-10-13) | Public Boston model capture | real capture replay | card | 1 |
| [2026-10-14](#day-2--2026-10-14) | Clear and calm | synthetic | card | 1 |
| [2026-10-15](#day-3--2026-10-15) | Mostly clear after dark | synthetic | card | 1 |
| [2026-10-16](#day-4--2026-10-16) | Cloud cover changes | synthetic | card | 1 |
| [2026-10-17](#day-5--2026-10-17) | Low autumn fog | synthetic | card | 1 |
| [2026-10-18](#day-6--2026-10-18) | Rime fog and icy drizzle | synthetic | card | 1 |
| [2026-10-19](#day-7--2026-10-19) | Light drizzle to steady rain | synthetic | card | 1 |
| [2026-10-20](#day-8--2026-10-20) | Freezing drizzle labels | synthetic | card | 1 |
| [2026-10-21](#day-9--2026-10-21) | Dense freezing drizzle | synthetic | card | 1 |
| [2026-10-22](#day-10--2026-10-22) | Heavy rain shower wrapping | synthetic | card | 1 |
| [2026-10-23](#day-11--2026-10-23) | Freezing rain labels | synthetic | card | 1 |
| [2026-10-24](#day-12--2026-10-24) | First snow and snow grains | synthetic | card | 1 |
| [2026-10-25](#day-13--2026-10-25) | Snow showers at dusk | synthetic | card | 1 |
| [2026-10-26](#day-14--2026-10-26) | Thunderstorm and hail labels | synthetic | card | 1 |
| [2026-10-27](#day-15--2026-10-27) | Retrospective Boston heavy rain | historical-replay; retrospective model values with shifted timestamps | card | 1 |
| [2026-10-28](#day-16--2026-10-28) | Retrospective Boston clearing sky | historical-replay; retrospective model values with shifted timestamps | card | 1 |
| [2026-10-29](#day-17--2026-10-29) | Crossing freezing | synthetic | card | 1 |
| [2026-10-30](#day-18--2026-10-30) | Very windy cold front | synthetic | card | 1 |
| [2026-10-31](#day-19--2026-10-31) | Missing feels-like and wind direction | synthetic | card | 1 |
| [2026-11-01](#day-20--2026-11-01) | Wild cold and storm text stress | synthetic | card | 2 |
| [2026-11-02](#day-21--2026-11-02) | Parser-limit numerical stress | synthetic | card | 2 |
| [2026-11-03](#day-22--2026-11-03) | Forecast only with partial measurements | synthetic | card | 1 |
| [2026-11-04](#day-23--2026-11-04) | Stale current but usable future forecast | synthetic | card | 1 |
| [2026-11-05](#day-24--2026-11-05) | Unknown code and compatibility fallback | synthetic | card | 1 |
| [2026-11-06](#day-25--2026-11-06) | Everything is stale or already past | synthetic | empty | 0 |
| [2026-11-07](#day-26--2026-11-07) | Observation has no time | synthetic | error | 0 |
| [2026-11-08](#day-27--2026-11-08) | Unexpected Fahrenheit source units | synthetic | error | 0 |
| [2026-11-09](#day-28--2026-11-09) | Misaligned hourly arrays | synthetic | error | 0 |
| [2026-11-10](#day-29--2026-11-10) | Past-only forecast | synthetic | empty | 0 |
| [2026-11-11](#day-30--2026-11-11) | Timed observation with all measurements null | synthetic | empty | 0 |

24 rendered candidates · 26 actual pages · maximum 2 pages per candidate · 3 empty dates · 3 rejected dates · 0 proposal pages.


## Day 1 · 2026-10-13

**Public Boston model capture** · **real capture replay**

Unmodified public Boston Open-Meteo response captured 2026-10-13 at 11:04 UTC; replayed at 16:00 UTC the same day. Regional model data, not a home sensor. Source URL and original response are adjacent. This is not a 30-day forecast.

Input: [case 1 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1791907200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|☁️ OVERCAST            |
|53F/12C AT 07:00      |
|💨 10 MPH FROM E       |
|13:00 ☁️ 56F/13C       |
|14:00 ☁️ 57F/14C       |
|15:00 ☁️ 58F/14C       |
+----------------------+
```

## Day 2 · 2026-10-14

**Clear and calm** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 2 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1791993600` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|☀️ CLEAR               |
|65F/19C FEELS 61F/16C |
|💨 5 MPH FROM NE       |
|13:00 ☀️ 67F/19C       |
|14:00 🌤️ 64F/18C       |
|15:00 ⛅ 63F/17C       |
+----------------------+
```

## Day 3 · 2026-10-15

**Mostly clear after dark** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast. Night flags deliberately exercise all three night labels despite the fixed midday preview clock.

Input: [case 3 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792080000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🌙 MOSTLY CLEAR NIGHT  |
|64F/18C FEELS 60F/15C |
|💨 9 MPH FROM E        |
|13:00 🌙 65F/19C       |
|14:00 🌙 63F/17C       |
|15:00 ☁️ 62F/17C       |
+----------------------+
```

## Day 4 · 2026-10-16

**Cloud cover changes** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 4 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792166400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|☁️ OVERCAST            |
|62F/17C FEELS 58F/14C |
|💨 14 MPH FROM SE      |
|13:00 ⛅ 64F/18C       |
|14:00 ☁️ 61F/16C       |
|15:00 🌤️ 60F/16C       |
+----------------------+
```

## Day 5 · 2026-10-17

**Low autumn fog** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 5 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792252800` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🌫️ FOG                 |
|61F/16C FEELS 56F/14C |
|💨 18 MPH FROM S       |
|13:00 🌫️ 62F/17C       |
|14:00 ☁️ 60F/16C       |
|15:00 ⛅ 59F/15C       |
+----------------------+
```

## Day 6 · 2026-10-18

**Rime fog and icy drizzle** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 6 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792339200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🌫️ RIME FOG            |
|26F/-3C FEELS 22F/-6C |
|💨 23 MPH FROM SW      |
|13:00 🧊 28F/-2C       |
|14:00 🧊 25F/-4C       |
|15:00 🧊 24F/-4C       |
+----------------------+
```

## Day 7 · 2026-10-19

**Light drizzle to steady rain** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 7 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792425600` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🌦️ LIGHT DRIZZLE       |
|58F/14C FEELS 53F/12C |
|💨 28 MPH FROM W       |
|13:00 🌦️ 59F/15C       |
|14:00 🌦️ 57F/14C       |
|15:00 🌧️ 56F/13C       |
+----------------------+
```

## Day 8 · 2026-10-20

**Freezing drizzle labels** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 8 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792512000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🧊 LIGHT FRZ DRIZZLE   |
|29F/-2C FEELS 25F/-4C |
|💨 32 MPH FROM NW      |
|13:00 🧊 31F/-1C       |
|14:00 🧊 28F/-2C       |
|15:00 🧊 27F/-3C       |
+----------------------+
```

## Day 9 · 2026-10-21

**Dense freezing drizzle** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 9 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792598400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🧊 DENSE FRZ DRIZZLE   |
|31F/-1C FEELS 26F/-3C |
|💨 37 MPH FROM N       |
|13:00 🧊 32F/0C        |
|14:00 🧊 30F/-1C       |
|15:00 ⛈️ 28F/-2C       |
+----------------------+
```

## Day 10 · 2026-10-22

**Heavy rain shower wrapping** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 10 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792684800` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🌦️ HEAVY RAIN SHOWERS  |
|53F/12C FEELS 49F/9C  |
|💨 3 MPH FROM NE       |
|13:00 🌦️ 55F/13C       |
|14:00 🌦️ 52F/11C       |
|15:00 🌦️ 51F/11C       |
+----------------------+
```

## Day 11 · 2026-10-23

**Freezing rain labels** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 11 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792771200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🧊 HEAVY FREEZING RAIN |
|30F/-1C FEELS 26F/-4C |
|💨 8 MPH FROM E        |
|13:00 🧊 31F/0C        |
|14:00 🧊 29F/-2C       |
|15:00 🧊 28F/-2C       |
+----------------------+
```

## Day 12 · 2026-10-24

**First snow and snow grains** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 12 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792857600` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🌨️ LIGHT SNOW          |
|28F/-2C FEELS 24F/-4C |
|💨 13 MPH FROM SE      |
|13:00 🌨️ 30F/-1C       |
|14:00 🌨️ 28F/-3C       |
|15:00 🌨️ 26F/-3C       |
+----------------------+
```

## Day 13 · 2026-10-25

**Snow showers at dusk** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 13 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1792944000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🌨️ LIGHT SNOW SHOWERS  |
|26F/-4C FEELS 21F/-6C |
|💨 17 MPH FROM S       |
|13:00 🌨️ 27F/-3C       |
|14:00 🌨️ 25F/-4C       |
|15:00 🌨️ 24F/-5C       |
+----------------------+
```

## Day 14 · 2026-10-26

**Thunderstorm and hail labels** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 14 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793030400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|⛈️ T-STORM + HEAVY HAIL|
|47F/8C FEELS 43F/6C   |
|💨 22 MPH FROM SW      |
|13:00 ⛈️ 48F/9C        |
|14:00 ⛈️ 46F/8C        |
|15:00 ⛈️ 45F/7C        |
+----------------------+
```

## Day 15 · 2026-10-27

**Retrospective Boston heavy rain** · **historical-replay; retrospective model values with shifted timestamps**

Actual public Boston Open-Meteo archive values beginning 2026-09-13T17:00:00Z. That hour and its next three recorded model hours are adapted into the existing current/hourly input shape with timestamps shifted to this preview date. The displayed future-looking rows are retrospective values, NOT a historical forecast or a prediction for this date. Wind, feels-like and day/night were not requested and remain null. Full 720-hour archive and retrieval evidence are adjacent.

Input: [case 15 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793116800` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🌧️ HEAVY RAIN          |
|68F/20C               |
|13:00 🌧️ 67F/20C       |
|14:00 🌧️ 67F/19C       |
|15:00 🌧️ 67F/19C       |
|                      |
+----------------------+
```

## Day 16 · 2026-10-28

**Retrospective Boston clearing sky** · **historical-replay; retrospective model values with shifted timestamps**

Actual public Boston Open-Meteo archive values beginning 2026-09-14T00:00:00Z. That hour and its next three recorded model hours are adapted into the existing current/hourly input shape with timestamps shifted to this preview date. The displayed future-looking rows are retrospective values, NOT a historical forecast or a prediction for this date. Wind, feels-like and day/night were not requested and remain null. Full 720-hour archive and retrieval evidence are adjacent.

Input: [case 16 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793203200` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|☀️ CLEAR               |
|66F/19C               |
|13:00 ☁️ 66F/19C       |
|14:00 🌤️ 66F/19C       |
|15:00 ☁️ 65F/18C       |
|                      |
+----------------------+
```

## Day 17 · 2026-10-29

**Crossing freezing** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 17 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793289600` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🧊 LIGHT FREEZING RAIN |
|32F/0C FEELS 25F/-4C  |
|💨 36 MPH FROM N       |
|13:00 🧊 32F/0C        |
|14:00 🌨️ 32F/0C        |
|15:00 🌨️ 30F/-1C       |
+----------------------+
```

## Day 18 · 2026-10-30

**Very windy cold front** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.

Input: [case 18 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793376000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|☁️ OVERCAST            |
|41F/5C FEELS 37F/3C   |
|💨 68 MPH FROM N       |
|13:00 ⛅ 42F/6C        |
|14:00 🌧️ 40F/4C        |
|15:00 🌧️ 39F/4C        |
+----------------------+
```

## Day 19 · 2026-10-31

**Missing feels-like and wind direction** · **synthetic**

Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast. Missing optional measurements stay absent, never zero-filled.

Input: [case 19 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793462400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|⛅ PARTLY CLOUDY       |
|39F/4C                |
|💨 7 MPH               |
|13:00 ⛅ 41F/5C        |
|14:00 ☁️ 38F/4C        |
|15:00 ☁️ 37F/3C        |
+----------------------+
```

## Day 20 · 2026-11-01

**Wild cold and storm text stress** · **synthetic**

Deliberately unrealistic Boston scenario: schema-valid -80 C, -110 C feels-like and 320 mph wind. Exercises long signed temperatures and longest condition labels; not meteorological advice or a forecast. November 1 uses EST after the daylight-saving transition.

Input: [case 20 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793548800` · 2 pages · 90 seconds total dwell

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|⛈️ T-STORM + HEAVY HAIL|
|-112F/-80C FEELS      |
|-166F/-110C           |
|💨 320 MPH FROM NW     |
|12:00 🧊 -111F/-79C    |
|13:00 🧊 -113F/-81C    |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|14:00 ⛈️ -114F/-81C    |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 21 · 2026-11-02

**Parser-limit numerical stress** · **synthetic**

Deliberately impossible combination at accepted numeric boundaries: -150 C to +100 C and 400 mph. Tests readable wrapping, units and finite values only.

Input: [case 21 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793635200` · 2 pages · 90 seconds total dwell

**Page 1/2 · 45 seconds after settling**

```text
+----------------------+
|🧊 HEAVY FREEZING RAIN |
|-238F/-150C FEELS     |
|212F/100C             |
|💨 400 MPH FROM N      |
|12:00 🧊 -238F/-150C   |
|13:00 ⛈️ 212F/100C     |
+----------------------+
```

**Page 2/2 · 45 seconds after settling**

```text
+----------------------+
|14:00 ⛈️ 32F/0C        |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 22 · 2026-11-03

**Forecast only with partial measurements** · **synthetic**

Current observation absent; three future periods retain whichever temperature or condition exists. Null values are not fabricated as zero.

Input: [case 22 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793721600` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|HOME FORECAST         |
|12:00 🧊 DENSE FRZ     |
|DRIZZLE               |
|13:00 🌡️ 42F/6C        |
|14:00 ⛈️ T-STORM +     |
|HEAVY HAIL            |
+----------------------+
```

## Day 23 · 2026-11-04

**Stale current but usable future forecast** · **synthetic**

Current observation is seven hours old and must disappear. Genuine future fixture intervals remain eligible.

Input: [case 23 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793808000` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|HOME FORECAST         |
|12:00 🧊 30F/-1C       |
|13:00 🧊 29F/-2C       |
|14:00 ⛈️ 36F/2C        |
|                      |
|                      |
+----------------------+
```

## Day 24 · 2026-11-05

**Unknown code and compatibility fallback** · **synthetic**

Synthetic schema-valid compatibility probe. 65535 is not an official WMO weather code and must use CONDITIONS VARY; 97 exercises the existing HEAVY THUNDERSTORM compatibility label outside Open-Meteo’s documented code list.

Input: [case 24 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **card**.


Candidate 1 · `weather:1793894400` · 1 pages · 45 seconds total dwell

**Page 1/1 · 45 seconds after settling**

```text
+----------------------+
|🌡️ CONDITIONS VARY     |
|45F/7C FEELS 40F/5C   |
|💨 12 MPH FROM W       |
|12:00 🌡️ 46F/8C        |
|13:00 ⛈️ 44F/7C        |
|14:00 ⛈️ 42F/6C        |
+----------------------+
```

## Day 25 · 2026-11-06

**Everything is stale or already past** · **synthetic**

Parsing succeeds, but the seven-hour-old current reading and past forecast periods cannot produce a card.

Input: [case 25 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 26 · 2026-11-07

**Observation has no time** · **synthetic**

No timestamped observation and no forecast: parser must reject the unusable response.

Input: [case 26 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **error**.

Rejected input: `Weather response had no usable observations or forecast.`. No fabricated fallback card is shown.


## Day 27 · 2026-11-08

**Unexpected Fahrenheit source units** · **synthetic**

The adapter requested Celsius; source unit mismatch must fail rather than double-convert a number.

Input: [case 27 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **error**.

Rejected input: `Weather response used unexpected units.`. No fabricated fallback card is shown.


## Day 28 · 2026-11-09

**Misaligned hourly arrays** · **synthetic**

Three times paired with only one nonempty temperature array entry: reject the complete response.

Input: [case 28 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **error**.

Rejected input: `Weather response contained misaligned forecast periods.`. No fabricated fallback card is shown.


## Day 29 · 2026-11-10

**Past-only forecast** · **synthetic**

Valid raw periods all precede now; no future forecast card is invented.

Input: [case 29 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.

## Day 30 · 2026-11-11

**Timed observation with all measurements null** · **synthetic**

A valid observation time does not turn missing measurements into content.

Input: [case 30 in the raw JSON](fixtures/home_weather/cases.json) · Adapter result: **empty**.

**No card.** This channel skips its turn; there is no blank or all-clear card to render.
