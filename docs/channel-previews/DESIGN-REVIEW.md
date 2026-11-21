# Give the board something worth noticing

[Browse all 17 channel previews](README.md)

My recommendation is to try a small model as an **editor for sourced words, objects, and history**, after we settle a few house formats by hand. Keep weather measurements, event times, magnitudes, distances, and alert status under deterministic control. No model integration is part of this work.

The board should feel like a well-informed little observatory: it knows something good and gives you room to notice. Most of its charm should come from the world being interesting. A good sentence and one gold word will do more than a screen full of decoration.

## What the current output reveals

The 510 dated cases produced **395 pages through working content paths** and **350 clearly labeled proposal pages**. A separate existing Space test-button card is also shown. The renderer comparison found zero truncation warnings. These are stress-corpus counts, not estimates of how often events occur or what the live schedule will display.

| Measured sample | Result |
|---|---|
| 30 sourced WOTD records | 2 fit one page; 26 need two; 2 need three. |
| 9 real museum records | 3 need two pages; 6 need three. |
| 7 verified history records | 6 fit one page; 1 needs two. |
| 24 nonempty weather cases | Every case needs two or three pages. |
| 26 earthquake candidates | 25 fit one page; the long-place case needs three. |
| 30 exact date calculations | 13 produce cards; 8 of those need two pages; 17 dates correctly skip. |

The 74 fictional museum/history fixtures exercise layout and selection but do not establish factual coverage or good storytelling. Their visible fixture labels also consume space. The real records above are the better editorial comparison. [Full counts](summary.json) · [Renderer checks](verification.json)

The formatter already preserves text. The more interesting failure is that it preserves *too much of the original hierarchy*. Copy designed for a wider board becomes several smaller pages, and the first page does not always contain the reason to care. At the current 45 seconds per page, a third-page payoff arrives at least 90 seconds after the first page settles.

The [Petrichor baseline](word_of_day.md#day-1--2026-10-13) gives the meaning early, which works. Later text depends on the preceding explanation of *ichor*. The [William the Hippo baseline](met_object.md#day-1--2026-10-13) makes us work through identity, date, and material before reaching the memorable belief about the statue. Those are editorial problems. Cutting at character 132 would make them worse.

**Qualifiers need to travel with their claims.** William's record correctly includes both “probably” and the ancient-belief framing, but pagination can separate that framing from the claim about harming the dead. Preserving every word somewhere in the sequence is weaker than preserving the meaning of each glance. A model must not turn a qualified interpretation into a confident fact while shortening it.

Weather has the opposite problem: lots of individually useful facts compete for six rows. Three hourly readings with dual-unit temperatures and long condition names form an inventory, not an immediately readable weather card. “THUNDERSTORM WITH HEAVY HAIL” is a useful stress test of the current paginator. It should not require a model to decide what the temperature or condition was.

Aircraft has an existing advantage: its specialized paginator repeats the identity and observation time on continuation pages. Ordinary channels do not have that protection. The very long earthquake-place fixture makes that difference visible. A later page can be valid text while losing the event it belongs to.

Three especially useful failures to inspect:

- [Earthquake, October 30](earthquakes.md#day-18--2026-10-30): page 1 is just the magnitude; page 2 is the location; page 3 is distance, depth, and age. That is 135 seconds of dwell for one event, with no complete glance.
- [Science history, October 24](science_history.md#day-12--2026-10-24): the real Lassell card ends page 1 with `BREWING FUNDED HIS`, then leaves `TELESCOPES` alone on page 2. A single word costs another 45 seconds. This is a small house-copy fix before it is a model problem.
- [City weather, October 13](city_weather.md#day-1--2026-10-13): this proposal strands Reykjavík's name on page 1 and its weather on page 2, then gives Berlin's temperature its own page 3. Future composition needs to keep a city's identity and measurements together. Its `+23F` comparison also needs an explicit `VS HOME` meaning. Similar single-row tails occur in the daylight ledger and optional moonless-time proposal.

## Fix meaning before adding personality

Two findings deserve attention before an automated editor:

1. **NWS time wording needs a distinction between the event and the message.** The [November 4 alert fixture](nws_alerts.md#day-23--2026-11-04) has future onset, later event end, and earlier information expiry. The current adapter prints `UNTIL` using the earlier lifetime boundary and omits onset. That can read as an event end even when the event has not begun. NWS defines `expires` as the information's expiry and `ends` as the event's expected end. Keep the conservative cache expiry, but give the display an explicit event-time label—or an explicitly labeled message-expiry time when that is all we know. Do not ask a language model to guess the missing time. [Official NWS schema](https://api.weather.gov/openapi.json)
2. **Cached weather needs visible age when it could be mistaken for now.** The [first weather case](home_weather.md#day-1--2026-10-13) deliberately replays a real 11:00 UTC observation at 16:00 UTC. The adapter accepts observations up to six hours old and does not print their age. The prose around the preview discloses this; the board does not. A compact observed-at label or a stricter freshness rule would make that meaning honest.

These are findings from the preview, not changes made to live behavior. The empty, canceled, stale, and malformed cases are equally useful: silence is an appropriate output when there is no trustworthy card to show.

## A house style that feels good at 6×22

Aim for one complete thought on one page. Two pages can work when both have a payoff and each carries enough identity to stand alone. Three pages should be an editorial exception worth defending. White space is useful, but a title and two labels should not consume the entire opening.

Use the same few jobs for each row: identify the subject, give the useful or surprising fact, then offer one detail that makes it stick. A channel name is less valuable than a clear subject. The source credit can remain outside the tiles where the app already supports it. Times, units, uncertainty, and the difference between “listed” and “confirmed” are part of the facts, not expendable decoration.

The current compact punctuation conventions are a good fit: `64F/18C`, short units, and restrained `&` or `+`. Some new raw editorial fixtures carry commas or spaced slashes; the Pack loader does not normalize those. That shows where a deterministic copy-style check would help. A model should not be responsible for remembering every mechanical rule.

Here is a **hand-edited proposal**, not current adapter output or a model benchmark. It keeps Petrichor's meaning and gives the coinage its own compact landing. The fuller etymology stays in the sourced record instead of being silently implied by this shorter card:

```text
+----------------------+
|WORD OF THE DAY/NOUN  |
|    ✨ PETRICHOR ✨     |
|RAIN'S EARTHY SCENT   |
|AFTER A DRY SPELL     |
|                      |
|A WORD COINED IN 1964 |
+----------------------+
```

The word would retain its existing gold treatment. The shorter selection omits the names of the coiners and the Greek etymology; that is an explicit editorial choice, not a claim that compression can keep every fact. The next experiment should compare this with a genuinely self-contained two-page version, not assume one page always wins.

For William, a different **hand-edited proposal** spends the space on the unusual belief and keeps the uncertainty in the same glance:

```text
+----------------------+
|THE MET/WILLIAM       |
|EGYPTIAN HIPPO        |
|THREE LEGS PROBABLY   |
|BROKEN IN ANTIQUITY   |
|TO PROTECT THE DEAD   |
|IN EGYPTIAN BELIEF    |
+----------------------+
```

This selection omits the material, approximate date range, and later restoration. They remain in the record. It demonstrates the tradeoff to judge, rather than a production copy change: identity, a surprising idea, and its qualifier survive together. Whether this feels better than a richer two-page story is a taste decision worth testing.

## Where each channel should land

| Channel | My direction | Model value |
|---|---|---|
| [Home weather](home_weather.md) | Current conditions first; one useful coming change; age when cached. Keep numbers and condition interpretation exact. | Low for the core card; optional short observation after the data is settled. |
| [Weather alerts](nws_alerts.md) | Official event name, precise timing, quiet authority. A warning deserves clarity, not a joke. | Avoid semantic rewriting of severity, timing, or instructions. |
| [City weather](city_weather.md) | A small window somewhere else. City identity and local time make the comparison interesting. | A little value in selecting an interesting comparison; template the measurements. |
| [Daylight ledger](daylight_ledger.md) | Today's daylight and the meaningful change. “Two minutes less” is easier to feel than a table of solar times. | Low; reliable calculations and a few good phrases suffice. |
| [Daylight twin & shadow](daylight_twin_shadow.md) | The twin is another date at the same place. Distinguish the past match from the next seasonal crossing; let the shadow card explain its simple physical thought experiment. | Low once the geometry and date search are verified; avoid a three-page sentence. |
| [Earthquakes](earthquakes.md) | Magnitude, intelligible place, relation to home, age. Keep identity on every page. A faraway large event is not automatically a local emergency. | Possibly shorten a geographic description with strict source preservation; never invent impact. |
| [Natural events](natural_events.md) | A specific thing happening on Earth, with freshness and scale. Do not turn damage into cheerful spectacle. | Moderate for a restrained, sourced explanation. |
| [Planetary vitals](planetary_vitals.md) | Value plus a meaningful comparison and date. A lone number is rarely a story. | Low until trend/baseline calculations exist; then occasional explanation. |
| [Science history](science_history.md) | Lead with the event or insight; year and anniversary support it. Source coverage comes before wit. | High for selecting the one comprehensible and surprising fact. |
| [A century ago](century_history.md) | Something recognizable across the century. Avoid labels and chronology crowding out what happened. | High for context and concise narrative, constrained to verified facts. |
| [Museum object](met_object.md) | Lead with what the object does or the human idea behind it. Catalogue inventory can follow when it earns space. | High; preserving attribution and uncertainty is essential. |
| [Word of the day](word_of_day.md) | Word, useful meaning, one sourced surprise or good example. Let the word have visual presence. | Highest-value first experiment. |
| [Today's number](date_math.md) | A genuinely pleasing property. The square/cube/palindrome should be understandable without a lecture. Quietly skip weak days. | Low; occasional editorial phrasing, not arithmetic. |
| [Sun & darkness](solar_darkness.md) | Distinguish sunset, twilight, and darkness. One useful transition rather than an almanac page. | Low until correct local calculations exist. |
| [Celestial motion](motion_celestial.md) | Choose one frame of reference and make scale tangible. A big velocity without a frame can mislead. | Moderate for an analogy after the measurement is pinned down. |
| [Aircraft](aircraft.md) | Identity and an intriguing journey can carry the card. Keep `LISTED` and the observation time; missing identity is not permission to invent one. | Low for facts; optional type/context enrichment would need its own verified source. |
| [Space passes](space.md) | Distinguish a geometric/daylight notice from a visually promising invitation to look up. Direction, time zone, visibility conditions, and freshness matter. | Low for predicting a pass; moderate for one human sentence after prediction works. |

The eight unimplemented paths in that table are design directions, not evidence that those feeds or calculations work. Their proposed copy is manually authored and their inputs are synthetic. The real-content baselines and fictional layout exercises in the history/museum files must also be judged separately: a charming invented fact is not a content success.

## Emotional range without constant excitement

I would start with three treatments: ordinary information in the existing warm white; a small gold accent for curiosity or a rare, delightful detail; a separate restrained alert treatment tied to official severity. Preserve the existing dark mechanical surface. Most pages should stay visually quiet so a change has room to register.

Use a symbol as a compact cue, not as a reward stamped on every fact. One sparkle can belong to a wonderful word. A rising arrow can mean a measured increase. Neither should replace a unit, uncertainty, or a warning label. Emoji appearance and color need actual board review; Markdown only verifies cell text.

“Remarkable” should come from evidence: unusually close, unusually large for that region, rare in a known history, or a surprising sourced connection. Do not let a model promote ordinary weather to “record-breaking” because the phrasing is more fun. Numerical outliers need a valid comparison period. Humor belongs around harmless curiosities and human ingenuity; hazard reporting should keep its dignity.

## The small-model experiment I would actually run

Start with WOTD and the real museum records in this corpus. Have a small model propose one-page and two-page edits from a bounded packet of verified facts. Require it to identify which source facts it used and omitted, and to keep protected qualifiers, names, dates, and numbers. Store the approved copy with its source record and reuse it; there is no reason to request a fresh rewrite every time a card rotates.

Keep deterministic validation after the editor: six rows, 22 grapheme cells, permitted symbols/colors, intact protected facts, valid references, and a fallback to approved copy if validation fails. Structured JSON can make an editor's output easier to consume, but it does not establish factual truth or visual taste. Some schema limits also still require application-side validation. [Claude structured-output documentation](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)

The comparison should be blind: current output, a carefully hand-authored template, and the model's proposal for the same facts. Score immediate comprehension, independent readability of every page, preservation of qualifiers, and whether the interesting detail actually earns a smile or a “wow.” Measure factual failure rate, number of pages, latency, and actual cost. Choose the smallest model that passes that test; this work does not establish that Luna, Haiku, or any particular model already can.

My order would be: fix the two time/age ambiguities, establish one- and two-page examples by hand, replenish verified editorial data, then run that comparison. The model's opportunity is editorial judgment. The board still needs a dependable layout system and good taste about what deserves attention.

## Limits of this review

The generated pages are checked against the real renderer's cell grid. This is not a TV-distance legibility test, an animation review, a month of live operation, or a model evaluation. Historical weather is retrospective model data, not proof of forecasts that were available at the time. Synthetic hazard scenarios intentionally overrepresent rare/extreme conditions to exercise formatting; their frequency says nothing about the real world.
