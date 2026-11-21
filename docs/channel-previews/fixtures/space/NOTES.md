# Spacecraft Pass design proposal notes

These are 30 synthetic design dossiers, not output from a working production adapter, actual observations, or predictions for the displayed dates. Every case is expected=unimplemented. Only generic Card.fit is exercised by proposalLines.

Input is an explicitly proposed wrapper: GP response shape follows CelesTrak JSON/OMM fields, while derivedPass is separately invented. No SGP4/Skyfield propagator or production pass adapter is added. The orbital fields must never be used to assert that the invented pass occurs. Visual cases override the public observer to Tokyo so the stated late-night setting is clear; all angles remain hypothetical. First 24 entries have proposed cards; last six have intentional no-card proposals. ISS/Tiangong are the only spacecraft. Source-backed stable ISS fact: about one orbit per 90 minutes.

Render questions:

- Does DAYLIGHT PASS prevent viewers from mistaking geometry for a viewing promise?
- Is POTENTIALLY VISIBLE too long for a calm single card?
- Should low-elevation passes say PASSING NEARBY rather than OVERHEAD?
- Can name, height, direction, and one small fact fit a single 45-second interrupt?
- Do the six no-card cases make eligibility gaps visible privately without inventing board warnings?

Regenerate with `python3 docs/channel-previews/fixtures/aircraft/generate_preview_cases.py`. No production code or live settings are changed.
