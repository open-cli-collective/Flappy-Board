# Earth in Motion design proposal notes

These are 30 synthetic design dossiers, not output from a working production adapter, actual observations, or predictions for the displayed dates. Every case is expected=unimplemented. Only generic Card.fit is exercised by proposalLines.

Input uses the NASA EONET v3 GeoJSON FeatureCollection form. Point and Polygon geometries have a properties.date; the track example uses a LineString with matching geometryDates. All IDs, names, dates, and source records are synthetic; example.invalid makes fake source links unmistakable. The final three cases propose skipping stale (>30 days), invalid, or empty geometry. Distances use the fixed public Boston reference. Category rotation and two-hour repeat history are intentions, not exercised by this static formatter.

Render questions:

- Are category, event, place, and age distinguishable without extra punctuation?
- Does the longer wildfire name wrap cleanly while keeping its place attached?
- Should RECENT RECORD be shorter or omitted when a date already provides context?
- Does the polygon case avoid implying distance to a perimeter?
- Do calm storm/fire cards stay factual without an alarming visual treatment?

Regenerate with `python3 docs/channel-previews/fixtures/aircraft/generate_preview_cases.py`. No production code or live settings are changed.
