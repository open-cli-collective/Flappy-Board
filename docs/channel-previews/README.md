# Thirty days on the board

Start with the [design review and small-model recommendation](DESIGN-REVIEW.md), then inspect the channel files below. Every file covers **October 13–November 11, 2026**, with exact **6×22** cell text, blank rows, page breaks, and the existing 45-second dwell per page.

This is an offline design corpus. Real captures, timestamp-shifted replays, exact date calculations, sourced editorial records, and invented stress fixtures are labeled individually. **Synthetic content is not a forecast or verified history.** The live app, database, content pack, and configuration were not changed. Working adapters use public Boston (02108), not the operator's home; some planned fixtures explicitly override the observer for geographic edge cases.

## Channels

Working paths use the production raw parser or content-pack loader, channel adapter, paginator, and existing styling. Planned paths show **no actual output**, followed by clearly labeled authored layout proposals run through the generic paginator only. Counts below separate those paths.

| Channel | Content path | Dates | Actual candidates | Actual pages | Maximum pages/card | Proposal pages |
|---|---|---:|---:|---:|---:|---:|
| [Home weather](home_weather.md) | Working adapter | 30 | 24 | 53 | 3 | 0 |
| [Weather alerts](nws_alerts.md) | Working adapter | 30 | 26 | 26 | 1 | 0 |
| [City weather](city_weather.md) | Proposal only | 30 | 0 | 0 | 0 | 90 |
| [Daylight ledger](daylight_ledger.md) | Proposal only | 30 | 0 | 0 | 0 | 58 |
| [Daylight twin & shadow](daylight_twin_shadow.md) | Proposal only | 30 | 0 | 0 | 0 | 60 |
| [Earthquakes](earthquakes.md) | Working adapter | 30 | 26 | 28 | 3 | 0 |
| [Natural events](natural_events.md) | Proposal only | 30 | 0 | 0 | 0 | 27 |
| [Planetary vitals](planetary_vitals.md) | Proposal only | 30 | 0 | 0 | 0 | 30 |
| [Science history](science_history.md) | Working adapter | 30 | 30 | 57 | 2 | 0 |
| [A century ago](century_history.md) | Working adapter | 30 | 30 | 57 | 2 | 0 |
| [Museum object](met_object.md) | Working adapter | 30 | 30 | 66 | 3 | 0 |
| [Word of the day](word_of_day.md) | Working adapter | 30 | 30 | 60 | 3 | 0 |
| [Today's number](date_math.md) | Working adapter | 30 | 13 | 21 | 2 | 0 |
| [Sun & darkness](solar_darkness.md) | Proposal only | 30 | 0 | 0 | 0 | 31 |
| [Celestial motion](motion_celestial.md) | Proposal only | 30 | 0 | 0 | 0 | 30 |
| [Aircraft](aircraft.md) | Working adapter | 30 | 24 | 27 | 2 | 0 |
| [Space passes](space.md) | Proposal only | 30 | 0 | 0 | 0 | 24 |

## Reading these previews

- The interior of each fence is six rows of 22 grapheme cells. Borders are measuring guides. Blank cells are padded; text is not manually rewrapped for Markdown. Emoji can appear wider in a Markdown font than their single board cell.
- A case may have several eligible candidates; each is printed separately. These are input snapshots, not a month-long simulation of polling, budgets, repeat limits, or scheduler order. Empty and invalid responses get explicit outcomes, not fabricated display cards.
- Words and museum objects use isolated fixture packs. Four words and three museum objects currently ship; no science-history or century-history records ship. Fixture admission does not establish factual verification.
- Sources and raw payloads live alongside [the fixtures](fixtures/). API-shaped synthetic payloads are passed through real parsers where adapters exist. Curated channels consume the current Record/Pack JSON schema; there is no raw dictionary or museum API adapter to imply. Local-calculation proposals explicitly use proposed inputs, not invented vendor APIs.
- Historical weather model data replayed into forecast-shaped inputs are retrospective tests, not historical forecast verification. Any alert replay from another region is a labeled display exercise, not evidence of a Boston alert.
- Colors already implemented in WOTD are listed after each page. New palette ideas and hand-edited storytelling alternatives appear only in the design review. No model integration or new styling was implemented.

## Reproduce and verify

From the repository root, with saved fixture JSON available:

```sh
rtk cargo test -p almanac-core preview_tests::generate_channel_previews --locked -- --ignored --nocapture
rtk proxy node docs/channel-previews/verify.cjs
```

The Rust generator checks expected parser outcomes, all 30 dates, cell bounds, and text preservation. The JavaScript check compares every Markdown page to `SplitFlapCore.message`, including styled glyph overrides, and rejects renderer truncation. Both run offline and use only in-memory preview stores. Regeneration overwrites generated channel Markdown, this index, `outputs.json`, `summary.json`, and `verification.json`; the separately authored design review is retained.

[Machine-readable rendered cards](outputs.json) · [Coverage and page counts](summary.json) · [Renderer verification](verification.json)
