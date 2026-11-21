# City weather · 30-day formatting preview

[All channels](README.md) · [Design review](DESIGN-REVIEW.md) · [Raw fixture inputs](fixtures/city_weather/cases.json)

October 13–November 11, 2026. Each interior is exactly **6 rows × 22 grapheme cells**. Borders are guides, not displayed content. Blank cells and page breaks are preserved. A Markdown font may give emoji a different width from one actual board cell. Working home-relative adapters use America/New_York and each case's explicit UTC clock. Planned fixtures identify any observer or time-zone overrides in their inputs.

**No live adapter exists.** Actual production output is **no live card** on every date below. Proposed pages are authored layout sketches passed only through the real generic paginator. Raw inputs are proposed contracts or synthetic provider-shaped fixtures; no implemented adapter converts them into these pages. These are neither predictions nor a completed integration.

## Coverage

| Date | Scenario | Provenance | Result | Pages |
|---|---|---|---|---:|
| [2026-10-13](#day-1--2026-10-13) | Warm Miami / cool Maine | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-14](#day-2--2026-10-14) | Reykjavík fog | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-15](#day-3--2026-10-15) | Copenhagen rain | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-16](#day-4--2026-10-16) | Clear desert morning | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-17](#day-5--2026-10-17) | Berlin overcast | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-18](#day-6--2026-10-18) | Light snow in Iceland | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-19](#day-7--2026-10-19) | Home comparison unavailable | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-20](#day-8--2026-10-20) | All six temperatures close | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-21](#day-9--2026-10-21) | Drizzle across northern cities | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-22](#day-10--2026-10-22) | Unknown city condition | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-23](#day-11--2026-10-23) | Auburn below freezing | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-24](#day-12--2026-10-24) | European clock-change eve | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-25](#day-13--2026-10-25) | Europe returns to standard time | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-26](#day-14--2026-10-26) | Green Valley stays on MST | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-27](#day-15--2026-10-27) | Heavy Icelandic snow | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-28](#day-16--2026-10-28) | Miami thunderstorms | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-29](#day-17--2026-10-29) | Equal-to-home comparison | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-30](#day-18--2026-10-30) | Negative Reykjavik temperature | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-10-31](#day-19--2026-10-31) | US clock-change eve | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-01](#day-20--2026-11-01) | US returns to standard time | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-02](#day-21--2026-11-02) | Missing Auburn temperature | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-03](#day-22--2026-11-03) | Freezing rain in Maine | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-04](#day-23--2026-11-04) | Ice grains in Iceland | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-05](#day-24--2026-11-05) | Copenhagen light showers | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-06](#day-25--2026-11-06) | Miami humid warmth | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-07](#day-26--2026-11-07) | Berlin rain showers | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-08](#day-27--2026-11-08) | Rime fog in Iceland | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-09](#day-28--2026-11-09) | Hail reported in Miami model code | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-10](#day-29--2026-11-10) | All city temperatures available / home absent | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |
| [2026-11-11](#day-30--2026-11-11) | Large north-south contrast | Synthetic design proposal; no production adapter or verified prediction | unimplemented | 0 |

0 rendered candidates · 0 actual pages · maximum 0 pages per candidate · 0 empty dates · 0 rejected dates · 90 proposal pages.


## Day 1 · 2026-10-13

**Warm Miami / cool Maine** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 1 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 75F/24C +23F        |
|AUBURN 12:00          |
|⛅ 46F/8C -5F          |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 43F/6C -9F          |
|COPENHAGEN 18:00      |
|🌧 57F/14C +5F         |
|GREEN VALLEY 09:00    |
|☀ 73F/23C +22F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 50F/10C -2F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 2 · 2026-10-14

**Reykjavík fog** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 2 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 77F/25C +23F        |
|AUBURN 12:00          |
|⛅ 48F/9C -5F          |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|🌫 41F/5C -13F         |
|COPENHAGEN 18:00      |
|🌧 46F/8C -7F          |
|GREEN VALLEY 09:00    |
|☀ 75F/24C +22F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 52F/11C -2F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 3 · 2026-10-15

**Copenhagen rain** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 3 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 79F/26C +23F        |
|AUBURN 12:00          |
|⛅ 50F/10C -5F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 46F/8C -9F          |
|COPENHAGEN 18:00      |
|🌧 48F/9C -7F          |
|GREEN VALLEY 09:00    |
|☀ 77F/25C +22F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 54F/12C -2F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 4 · 2026-10-16

**Clear desert morning** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 4 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 81F/27C +23F        |
|AUBURN 12:00          |
|⛅ 52F/11C -5F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 36F/2C -22F         |
|COPENHAGEN 18:00      |
|🌧 50F/10C -7F         |
|GREEN VALLEY 09:00    |
|☀ 79F/26C +22F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 55F/13C -2F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 5 · 2026-10-17

**Berlin overcast** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 5 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 82F/28C +23F        |
|AUBURN 12:00          |
|⛅ 54F/12C -5F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 37F/3C -22F         |
|COPENHAGEN 18:00      |
|🌧 52F/11C -7F         |
|GREEN VALLEY 09:00    |
|☀ 81F/27C +22F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 45F/7C -14F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 6 · 2026-10-18

**Light snow in Iceland** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 6 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 84F/29C +32F        |
|AUBURN 12:00          |
|⛅ 43F/6C -9F          |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|❄ 32F/0C -20F         |
|COPENHAGEN 18:00      |
|🌧 54F/12C +2F         |
|GREEN VALLEY 09:00    |
|☀ 82F/28C +31F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 46F/8C -5F          |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 7 · 2026-10-19

**Home comparison unavailable** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 7 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 86F/30C             |
|AUBURN 12:00          |
|⛅ 45F/7C              |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 41F/5C              |
|COPENHAGEN 18:00      |
|🌧 55F/13C             |
|GREEN VALLEY 09:00    |
|☀ 72F/22C             |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 48F/9C              |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 8 · 2026-10-20

**All six temperatures close** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 8 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 57F/14C +2F         |
|AUBURN 12:00          |
|⛅ 59F/15C +4F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 61F/16C +5F         |
|COPENHAGEN 18:00      |
|🌧 57F/14C +2F         |
|GREEN VALLEY 09:00    |
|☀ 59F/15C +4F         |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 61F/16C +5F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 9 · 2026-10-21

**Drizzle across northern cities** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 9 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 77F/25C +20F        |
|AUBURN 12:00          |
|⛅ 48F/9C -9F          |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 45F/7C -13F         |
|COPENHAGEN 18:00      |
|🌧 46F/8C -11F         |
|GREEN VALLEY 09:00    |
|☀ 75F/24C +18F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 52F/11C -5F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 10 · 2026-10-22

**Unknown city condition** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 10 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 79F/26C +20F        |
|AUBURN 12:00          |
|⛅ 50F/10C -9F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 46F/8C -13F         |
|COPENHAGEN 18:00      |
|🌧 48F/9C -11F         |
|GREEN VALLEY 09:00    |
|☀ 77F/25C +18F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|? 50F/10C -9F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 11 · 2026-10-23

**Auburn below freezing** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 11 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 81F/27C +29F        |
|AUBURN 12:00          |
|☀ 28F/-2C -23F        |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 36F/2C -16F         |
|COPENHAGEN 18:00      |
|🌧 50F/10C -2F         |
|GREEN VALLEY 09:00    |
|☀ 79F/26C +27F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 55F/13C +4F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 12 · 2026-10-24

**European clock-change eve** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 12 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 82F/28C +29F        |
|AUBURN 12:00          |
|⛅ 54F/12C +0F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 37F/3C -16F         |
|COPENHAGEN 18:00      |
|🌧 52F/11C -2F         |
|GREEN VALLEY 09:00    |
|☀ 81F/27C +27F        |
|BERLIN 18:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 45F/7C -9F          |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 13 · 2026-10-25

**Europe returns to standard time** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 13 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 84F/29C +29F        |
|AUBURN 12:00          |
|⛅ 43F/6C -13F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 39F/4C -16F         |
|COPENHAGEN 17:00      |
|🌧 54F/12C -2F         |
|GREEN VALLEY 09:00    |
|☀ 82F/28C +27F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 46F/8C -9F          |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 14 · 2026-10-26

**Green Valley stays on MST** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 14 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 86F/30C +29F        |
|AUBURN 12:00          |
|⛅ 45F/7C -13F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 41F/5C -16F         |
|COPENHAGEN 17:00      |
|🌧 55F/13C -2F         |
|GREEN VALLEY 09:00    |
|☀ 72F/22C +14F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 48F/9C -9F          |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 15 · 2026-10-27

**Heavy Icelandic snow** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 15 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 75F/24C +16F        |
|AUBURN 12:00          |
|⛅ 46F/8C -13F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|❄ 27F/-3C -32F        |
|COPENHAGEN 17:00      |
|🌧 57F/14C -2F         |
|GREEN VALLEY 09:00    |
|☀ 73F/23C +14F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 50F/10C -9F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 16 · 2026-10-28

**Miami thunderstorms** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 16 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|⛈ 82F/28C +31F        |
|AUBURN 12:00          |
|⛅ 48F/9C -4F          |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 45F/7C -7F          |
|COPENHAGEN 17:00      |
|🌧 46F/8C -5F          |
|GREEN VALLEY 09:00    |
|☀ 75F/24C +23F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 52F/11C +0F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 17 · 2026-10-29

**Equal-to-home comparison** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 17 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 79F/26C +25F        |
|AUBURN 12:00          |
|⛅ 54F/12C +0F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 46F/8C -7F          |
|COPENHAGEN 17:00      |
|🌧 48F/9C -5F          |
|GREEN VALLEY 09:00    |
|☀ 77F/25C +23F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 54F/12C +0F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 18 · 2026-10-30

**Negative Reykjavik temperature** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 18 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 81F/27C +25F        |
|AUBURN 12:00          |
|⛅ 52F/11C -4F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 21F/-6C -34F        |
|COPENHAGEN 17:00      |
|🌧 50F/10C -5F         |
|GREEN VALLEY 09:00    |
|☀ 79F/26C +23F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 55F/13C +0F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 19 · 2026-10-31

**US clock-change eve** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 19 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 12:00           |
|☀ 82F/28C +25F        |
|AUBURN 12:00          |
|⛅ 54F/12C -4F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 37F/3C -20F         |
|COPENHAGEN 17:00      |
|🌧 52F/11C -5F         |
|GREEN VALLEY 09:00    |
|☀ 81F/27C +23F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 45F/7C -13F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 20 · 2026-11-01

**US returns to standard time** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 20 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|☀ 84F/29C +25F        |
|AUBURN 11:00          |
|⛅ 43F/6C -16F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 39F/4C -20F         |
|COPENHAGEN 17:00      |
|🌧 54F/12C -5F         |
|GREEN VALLEY 09:00    |
|☀ 82F/28C +23F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 46F/8C -13F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 21 · 2026-11-02

**Missing Auburn temperature** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 21 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|☀ 86F/30C +34F        |
|AUBURN 11:00          |
|☁ TEMP UNAVAILABLE    |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 41F/5C -11F         |
|COPENHAGEN 17:00      |
|🌧 55F/13C +4F         |
|GREEN VALLEY 09:00    |
|☀ 72F/22C +20F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 48F/9C -4F          |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 22 · 2026-11-03

**Freezing rain in Maine** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 22 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|☀ 75F/24C +22F        |
|AUBURN 11:00          |
|🌧 30F/-1C -23F        |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 43F/6C -11F         |
|COPENHAGEN 17:00      |
|🌧 57F/14C +4F         |
|GREEN VALLEY 09:00    |
|☀ 73F/23C +20F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 50F/10C -4F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 23 · 2026-11-04

**Ice grains in Iceland** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 23 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|☀ 77F/25C +22F        |
|AUBURN 11:00          |
|⛅ 48F/9C -7F          |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|❄ 28F/-2C -27F        |
|COPENHAGEN 17:00      |
|🌧 46F/8C -9F          |
|GREEN VALLEY 09:00    |
|☀ 75F/24C +20F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 52F/11C -4F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 24 · 2026-11-05

**Copenhagen light showers** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 24 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|☀ 79F/26C +22F        |
|AUBURN 11:00          |
|⛅ 50F/10C -7F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 46F/8C -11F         |
|COPENHAGEN 17:00      |
|🌦 48F/9C -9F          |
|GREEN VALLEY 09:00    |
|☀ 77F/25C +20F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 54F/12C -4F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 25 · 2026-11-06

**Miami humid warmth** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 25 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|⛅ 88F/31C +29F        |
|AUBURN 11:00          |
|⛅ 52F/11C -7F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 36F/2C -23F         |
|COPENHAGEN 17:00      |
|🌧 50F/10C -9F         |
|GREEN VALLEY 09:00    |
|☀ 79F/26C +20F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 55F/13C -4F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 26 · 2026-11-07

**Berlin rain showers** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 26 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|☀ 82F/28C +31F        |
|AUBURN 11:00          |
|⛅ 54F/12C +2F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 37F/3C -14F         |
|COPENHAGEN 17:00      |
|🌧 52F/11C +0F         |
|GREEN VALLEY 09:00    |
|☀ 81F/27C +29F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|🌦 46F/8C -5F          |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 27 · 2026-11-08

**Rime fog in Iceland** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 27 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|☀ 84F/29C +31F        |
|AUBURN 11:00          |
|⛅ 43F/6C -11F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|🌫 28F/-2C -25F        |
|COPENHAGEN 17:00      |
|🌧 54F/12C +0F         |
|GREEN VALLEY 09:00    |
|☀ 82F/28C +29F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 46F/8C -7F          |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 28 · 2026-11-09

**Hail reported in Miami model code** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 28 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|⛈ 81F/27C +25F        |
|AUBURN 11:00          |
|⛅ 45F/7C -11F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 41F/5C -14F         |
|COPENHAGEN 17:00      |
|🌧 55F/13C +0F         |
|GREEN VALLEY 09:00    |
|☀ 72F/22C +16F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 48F/9C -7F          |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 29 · 2026-11-10

**All city temperatures available / home absent** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 29 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|☀ 75F/24C             |
|AUBURN 11:00          |
|⛅ 46F/8C              |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 43F/6C              |
|COPENHAGEN 17:00      |
|🌧 57F/14C             |
|GREEN VALLEY 09:00    |
|☀ 73F/23C             |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 50F/10C             |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```

## Day 30 · 2026-11-11

**Large north-south contrast** · **Synthetic design proposal; no production adapter or verified prediction**

Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.

Input: [case 30 in the raw JSON](fixtures/city_weather/cases.json) · Adapter result: **unimplemented**.

Source: <https://open-meteo.com/en/docs>


### Layout proposal only

Actual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.

**Page 1/3 · 45 seconds after settling**

```text
+----------------------+
|ELSEWHERE             |
|MIAMI 11:00           |
|☀ 77F/25C +18F        |
|AUBURN 11:00          |
|⛅ 48F/9C -11F         |
|REYKJAVÍK 16:00       |
+----------------------+
```

**Page 2/3 · 45 seconds after settling**

```text
+----------------------+
|❄ 19F/-7C -40F        |
|COPENHAGEN 17:00      |
|🌧 46F/8C -13F         |
|GREEN VALLEY 09:00    |
|☀ 75F/24C +16F        |
|BERLIN 17:00          |
+----------------------+
```

**Page 3/3 · 45 seconds after settling**

```text
+----------------------+
|☁ 52F/11C -7F         |
|                      |
|                      |
|                      |
|                      |
|                      |
+----------------------+
```
