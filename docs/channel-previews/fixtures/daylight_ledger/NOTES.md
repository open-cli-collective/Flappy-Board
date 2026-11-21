# The Daylight Ledger design proposal notes

These are 30 synthetic design dossiers, not output from a working production adapter, actual observations, or predictions for the displayed dates. Every case is expected=unimplemented. Only generic Card.fit is exercised by proposalLines.

These proposed local-engine outputs use synthetic UTC rise/set instants and explicit elapsed durations. Boston's synthetic trend loses 162 seconds per day, including November 1; local clock formatting follows the actual zone. Final cases intentionally change observer to exercise equatorial, southern, and polar wording. They are not forecasts. The seven required content lines may need a designed pair at 6×22.

Render questions:

- Can noon and total daylight share a readable row without hiding a required label?
- Does the weekly comparison earn its space?
- Is +0M 01S too precise for the nearly equatorial case?
- Are no-sunrise and no-sunset cases calm and clear?
- Does optional twilight crowd the main ledger?

Regenerate with `python3 docs/channel-previews/fixtures/aircraft/generate_preview_cases.py`. No production code or live settings are changed.
