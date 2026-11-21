# Aircraft fixture notes

These 30 synthetic ADSB.lol v2 responses exercise the existing parser and aircraft-specific `fit_card`. They are not captured flights, routes, or coverage evidence. Use the fixed public Boston reference (42.36, -71.06; ZIP 02108; elevation 0; America/New_York). Each envelope uses the case's 16:00Z evaluation clock. There are 24 card cases, four empty selections, and two provider errors.

Four cases include top-level `listedRoutes` maps: three plausible Boston listings and an intentionally implausible SFO–HNL listing. These are synthetic normalized VRS cache results, outside the raw ADSB.lol payload. Run actual `route::enrich_aircraft` before `aircraft::fit_card`; no route is inferred from a callsign and none is a confirmed flight plan. The current implementation's 100-foot altitude rounding and optional-field behavior are deliberately preserved, even where the older behavioral spec differs. Eight-character source callsigns are usual; the final positive case intentionally exercises the adapter's longer accepted field limits.

Render questions:

- Do repeated identity and observation anchors make each multipart card understandable?
- Are the sparse position-only and type-only cards interesting enough to keep?
- Can BARO/GNSS and negative altitude be read without implying height above home?
- Does the US DST change on November 1 move the observation clock back one local hour without changing source age?
- Are high numeric boundary values readable, with no invented enrichment?

Regenerate these seven preview sets with `python3 docs/channel-previews/fixtures/aircraft/generate_preview_cases.py`: aircraft, city weather, daylight ledger, daylight twin/shadow, natural events, planetary vitals, and space. The solar/darkness and celestial-motion sets have separate generators. This generator creates documentation fixtures only and never imports a production adapter.
