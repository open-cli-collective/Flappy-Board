# Word of the day preview inputs

Thirty dated cases cover October 13–November 11, 2026. Each `input` is the actual `Pack`/`Record` JSON accepted by the current curated-content adapter. There is no dictionary API adapter: these are prepared editorial records, not provider responses. The dates are preview dates, not Merriam-Webster's published word-of-the-day calendar.

The first four records are copied unchanged from `content/seed.json`: PETRICHOR, CREPUSCULAR, PALIMPSEST and SESQUIPEDALIAN. Their existing verification and reuse notes are preserved.

The remaining 26 words were checked against their official Merriam-Webster dictionary pages on October 13, 2026. `evidence.json` records each source URL, the selected sense, and any word-history note in original paraphrase. Definitions, examples, audio and complete dictionary pages were not copied. Each card deliberately selects one sense; LIMERENCE, TORQUE, GOSSAMER and other entries have additional senses that the short card does not attempt to cover. An inaccessible ULTRACREPIDARIAN entry was replaced with the verified WIDDERSHINS entry.

The set ranges from LILT and AEON to FLIBBERTIGIBBET and TINTINNABULATION. LILT and PENUMBRA deliberately omit the second factual hook, making useful shorter controls. Other entries pair a clear gloss with one sourced detail. The baseline cards preserve longer copy so that the report can show the current pagination honestly.

The word marker and gold emphasis use the existing `emphasis` field. No renderer-only lines or hand-fitted output are injected. The report harness should run the actual `Pack.validate`, `Pack.cards`, `Card.fit(6, 22)` and `Pack.style_card` path.

`generate_curated.py` rebuilds all four curated fixture directories from its checked-in editorial source data and the unchanged seed pack. It uses no network and touches no production configuration or database. Its assertions check all 120 cases, unique IDs, the thirty dates, the seven exact baseline records, fictional labels, matching anniversary dates and the designed 8×56 source bound. The Rust/renderer report verification remains the authority for final 6×22 cell placement.

Editorial observations: a definition plus one surprising detail is usually enough. The longer baseline introductions and blank source lines can push the payoff onto a later part. A compact card should earn that extra part with a detail worth waiting for; shortening should happen in the curated record, not by clipping renderer output.
