# Elsewhere design proposal notes

These are 30 synthetic design dossiers, not output from a working production adapter, actual observations, or predictions for the displayed dates. Every case is expected=unimplemented. Only generic Card.fit is exercised by proposalLines.

Input is a proposed aggregate wrapper containing six synthetic Open-Meteo current responses, in the exact catalog order. Temperatures and signed Fahrenheit differences are calculated consistently. ZoneInfo supplies real time-zone and DST formatting. At 16:00Z these six zones all share the home date, so this set cannot prove the +1D/−1D marker. Unknown conditions use a question mark; missing temperatures remain missing. A production adapter may omit an unavailable row reading more quietly than this design's TEMP UNAVAILABLE text.

Render questions:

- Can all six cities fit in the intended two designed parts? The generic fit may create three; that is a design finding, not a production behavior.
- Does Reykjavík retain its accent and Green Valley remain legible?
- Are the comparison sign and F unit clear beside F/C temperatures?
- Do the two DST transitions change Europe and America independently?
- Should rime fog, freezing rain, and hail get small text qualifiers when icons overlap?

Regenerate with `python3 docs/channel-previews/fixtures/aircraft/generate_preview_cases.py`. No production code or live settings are changed.
