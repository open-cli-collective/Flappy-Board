# Object preview inputs

Thirty dated cases cover October 13–November 11, 2026. The raw `input` is the real curated `Pack` schema. It is not a Met API response and does not imply that an API-to-copy adapter exists.

The first three records are unchanged seed baselines: William the hippo, the celestial globe with clockwork, and the lion aquamanile with a disputed date. They retain every qualification and all original verification/reuse metadata.

Six additional real catalogue entries were checked on October 13, 2026. `evidence.json` records the object IDs, primary catalogue URLs and factual checks in original paraphrase. These introduce moving horses, eagle-shaped clockwork, two very different astrolabes, a jeweled chariot, and an ancient string-driven figure. The cards preserve approximate dates, uncertain attribution, missing parts and the catalogue's limitation on the smaller astrolabe's observational precision. The long maker name in object 451699 is an intentional layout stress case. No catalogue images or prose are reproduced.

The public collection API search probe returned HTTP 410 in this session. Official object pages remained accessible, so the six new real records use browser-verified catalogue facts. No failed response is represented as a successful API payload.

The final 21 objects are invented editorial/layout fixtures, not objects from The Met or any other actual collection. Every such record starts with `FICTIONAL FIXTURE`, uses an `https://example.invalid/fixtures/...` URL, and has the exact verification value `SYNTHETIC LAYOUT FIXTURE - not factual or publishable`. Its case provenance also says the object is invented. The invented names, dates, mechanisms and hooks must not be promoted to production content. `ready: true` only admits them to this isolated preview through the current validator.

The fictional set varies material labels, title lengths, punctuation, mechanisms, and quiet closing lines. It tests whether the board can convey one specific object and one memorable detail. Fictional copy does not establish real-world content availability or editorial research quality.

Regenerate all curated cases with the adjacent `../word_of_day/generate_curated.py`; it leaves the production pack untouched. Final 6×22 output must come from the actual Rust fitting and renderer verification pipeline.

Editorial observations: the real mechanical objects already have enough surprise without a manufactured punchline. Full catalogue titles and maker biographies are too much for every visit. Retain uncertainty in the short copy, and use a concrete action such as a spring moving horses to make the object imaginable without an image. The fixture label is source content; the current fitter does not repeat it automatically on every later page.
