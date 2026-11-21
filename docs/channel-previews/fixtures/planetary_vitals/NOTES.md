# Planetary Vitals design proposal notes

These are 30 synthetic design dossiers, not output from a working production adapter, actual observations, or predictions for the displayed dates. Every case is expected=unimplemented. Only generic Card.fit is exercised by proposalLines.

The proposed aggregate wraps synthetic NOAA GML weekly text, NOAA SWPC Kp table rows, and local derived orbital quantities. It is not an implemented provider contract. CO₂ values are invented layout samples; the -999.99 sentinel and zero valid-day count mean missing. Newest valid weekly data wins; old CO₂ stays dated rather than becoming falsely current. Kp older than 24 hours, future-dated, malformed, or absent is omitted. Proposed short wording is QUIET below 3, UNSETTLED at 3..<4, ACTIVE at 4..<5, and GEOMAGNETIC STORM at 5+; this is not a local aurora forecast. Optional speed is explicitly an input, not a live measurement.

Render questions:

- Does the week label help without becoming a diagnostics footer?
- Is CO₂ readable in the board glyph set?
- Can GEOMAGNETIC STORM fit without dominating this quiet comparison?
- Are one- and two-line partial cards intentional enough?
- Should fractional Kp be rounded to one decimal for a calmer display?

Regenerate with `python3 docs/channel-previews/fixtures/aircraft/generate_preview_cases.py`. No production code or live settings are changed.
