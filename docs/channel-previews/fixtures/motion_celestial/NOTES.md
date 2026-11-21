# Motion Celestial proposal fixtures

Hypothetical authored design inputs and copy, not a calculated ephemeris, observation, forecast or working adapter. Only the generic board paginator processes proposalLines.

All 30 cases intentionally return `unimplemented`. Their inputs use proposed local-calculation schemas, never a purported provider response. Seasonal values, extreme regimes and star event times are authored assumptions. Simple interval/path arithmetic only checks internal consistency; it is not an astronomy engine. Cases explicitly flag rare scenarios that do not describe Boston on their printed dates.

The six-row target is deliberately sparse; the optional moonless row tests a second page. Clear-sky energy is energy per horizontal area, not electricity output. Astronomical darkness uses a proposed −18° threshold. Path distances remain separate. No geometric star crossing promises visibility.

Regenerate both new sets offline with `rtk proxy python3 docs/channel-previews/fixtures/solar_darkness/generate_proposals.py`. No live configuration, content or data changes.
