//! Offline, opt-in design dossier. Uses real parsers and layout without a live database or HTTP.
use crate::{
    aircraft, alerts,
    content::{Channel, Context, DateMath, HomeWeather},
    earthquakes,
    model::{Card, Message},
    pack::Pack,
    providers::{self, Location},
    registry::{self, Adapter},
    store::Store,
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashMap},
    fmt::Write,
    fs,
    path::Path,
};
use unicode_segmentation::UnicodeSegmentation;

const ROWS: usize = 6;
const COLUMNS: usize = 22;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    date: String,
    now: DateTime<Utc>,
    label: String,
    provenance: String,
    note: String,
    input: Value,
    expected: String,
    #[serde(default)]
    proposal_lines: Vec<String>,
    #[serde(default)]
    source_urls: Vec<String>,
    #[serde(default)]
    listed_routes: HashMap<String, crate::route::ListedRoute>,
}

fn location() -> Location {
    Location {
        postal_code: "02108".into(),
        latitude: 42.36,
        longitude: -71.06,
        timezone: "America/New_York".into(),
        elevation: 0.0,
    }
}

fn compose(id: &str, case: &Case) -> Result<Vec<Card>, String> {
    let location = location();
    let bytes = serde_json::to_vec(&case.input).unwrap();
    let context = Context {
        now: case.now,
        location: Some(&location),
        weather: None,
        alerts: None,
        earthquakes: None,
    };
    let cards = match id {
        "home_weather" => HomeWeather.candidates(&Context {
            weather: Some(&providers::parse_weather(&bytes, case.now)?),
            ..context
        }),
        "nws_alerts" => alerts::WeatherAlerts.candidates(&Context {
            alerts: Some(&alerts::parse_alerts(&bytes, &location, case.now)?),
            ..context
        }),
        "earthquakes" => earthquakes::Earthquakes.candidates(&Context {
            earthquakes: Some(&earthquakes::parse_earthquakes(&bytes, case.now)?),
            ..context
        }),
        "date_math" => DateMath.candidates(&context),
        "aircraft" => {
            let mut batch =
                aircraft::parse_aircraft(&bytes, &location, case.now.timestamp_millis())?;
            crate::route::enrich_aircraft(
                &mut batch.events,
                &batch.route_queries,
                &case.listed_routes,
            );
            batch.events.into_iter().map(|event| event.card).collect()
        }
        _ if matches!(registry::find(id).unwrap().adapter, Adapter::Curated) => {
            let pack: Pack = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            pack.validate()?;
            let store = Store::open(Path::new(":memory:"))?;
            pack.cards(case.date.parse().map_err(|e| format!("{e}"))?, &store)?
                .into_iter()
                .filter(|card| card.channel_id == id)
                .collect()
        }
        _ => Vec::new(),
    };
    Ok(cards)
}

fn fit(card: Card, pack: Option<&Pack>) -> Card {
    let before = card
        .parts
        .iter()
        .flat_map(|part| &part.lines)
        .flat_map(|line| line.chars())
        .filter(|c| !c.is_whitespace())
        .collect::<String>();
    let mut fitted = if card.channel_id == "aircraft" {
        aircraft::fit_card(card, ROWS, COLUMNS)
    } else {
        card.fit(ROWS, COLUMNS)
    };
    if let Some(pack) = pack {
        pack.style_card(&mut fitted, COLUMNS);
    }
    for part in &fitted.parts {
        assert!(part.lines.len() <= ROWS);
        assert!(part
            .lines
            .iter()
            .all(|line| line.graphemes(true).count() <= COLUMNS));
        for cell in &part.cells {
            assert!(cell.at.y < part.lines.len() && cell.at.x < COLUMNS);
            assert_eq!(
                part.lines[cell.at.y].graphemes(true).nth(cell.at.x),
                Some(cell.value.text.as_str())
            );
        }
    }
    if fitted.channel_id != "aircraft" {
        let after = fitted
            .parts
            .iter()
            .flat_map(|part| &part.lines)
            .flat_map(|line| line.chars())
            .filter(|c| !c.is_whitespace())
            .collect::<String>();
        assert_eq!(before, after, "Pagination lost or added content");
    }
    fitted
}

fn render_card(text: &mut String, card: &Card) {
    for (i, part) in card.parts.iter().enumerate() {
        writeln!(
            text,
            "\n**Page {}/{} · {} seconds after settling**\n\n```text\n+{}+",
            i + 1,
            card.parts.len(),
            card.dwell_ms / 1000,
            "-".repeat(COLUMNS)
        )
        .unwrap();
        for row in 0..ROWS {
            let line = part.lines.get(row).map(String::as_str).unwrap_or("");
            writeln!(
                text,
                "|{}{}|",
                line,
                " ".repeat(COLUMNS - line.graphemes(true).count())
            )
            .unwrap();
        }
        writeln!(text, "+{}+\n```", "-".repeat(COLUMNS)).unwrap();
        if !part.cells.is_empty() {
            let gold = part
                .cells
                .iter()
                .map(|cell| format!("({}, {})", cell.at.x + 1, cell.at.y + 1))
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(text, "\nExisting styling: gold `#ffcb69` glyphs at (column, row), counted from 1: {gold}. Sparkle glyphs are present in the text; the code fence cannot reproduce their cell appearance.").unwrap();
        }
    }
}

fn proposal(id: &str, case: &Case) -> Option<Card> {
    (!case.proposal_lines.is_empty()).then(|| Card {
        channel_id: id.into(),
        item_id: format!("proposal:{id}:{}", case.date),
        parts: vec![Message {
            id: format!("proposal:{}", case.date),
            lines: case.proposal_lines.clone(),
            cells: Vec::new(),
        }],
        dwell_ms: 45_000,
        valid_on: Some(case.date.clone()),
        valid_until_ms: None,
    })
}

#[test]
#[ignore = "writes offline Markdown preview artifacts; run explicitly after preparing fixture files"]
fn generate_channel_previews() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/channel-previews");
    fs::create_dir_all(&root).unwrap();
    let start: DateTime<Utc> = "2026-10-13T16:00:00Z".parse().unwrap();
    let date_cases: Vec<_> = (0..30).map(|day| {
        let now = start + Duration::days(day);
        let mut case = Case {
            date: now.date_naive().to_string(), now,
            label: "Exact look-ahead calculation".into(),
            provenance: "static calculation".into(),
            note: "Real DateMath adapter for this date; a date with no selected mathematical fact correctly has no card.".into(),
            input: json!({"now":now,"location":location()}),
            expected: "empty".into(), proposal_lines: Vec::new(), source_urls: Vec::new(), listed_routes: HashMap::new(),
        };
        if !compose("date_math", &case).unwrap().is_empty() { case.expected = "card".into(); }
        case
    }).collect();
    fs::create_dir_all(root.join("fixtures/date_math")).unwrap();
    fs::write(
        root.join("fixtures/date_math/cases.json"),
        serde_json::to_vec_pretty(&date_cases).unwrap(),
    )
    .unwrap();
    let mut summary = Vec::new();
    let mut outputs = Vec::new();
    let mut index = String::from("# Thirty days on the board\n\nStart with the [design review and small-model recommendation](DESIGN-REVIEW.md), then inspect the channel files below. Every file covers **October 13–November 11, 2026**, with exact **6×22** cell text, blank rows, page breaks, and the existing 45-second dwell per page.\n\nThis is an offline design corpus. Real captures, timestamp-shifted replays, exact date calculations, sourced editorial records, and invented stress fixtures are labeled individually. **Synthetic content is not a forecast or verified history.** The live app, database, content pack, and configuration were not changed. Working adapters use public Boston (02108), not the operator's home; some planned fixtures explicitly override the observer for geographic edge cases.\n\n## Channels\n\nWorking paths use the production raw parser or content-pack loader, channel adapter, paginator, and existing styling. Planned paths show **no actual output**, followed by clearly labeled authored layout proposals run through the generic paginator only. Counts below separate those paths.\n\n| Channel | Content path | Dates | Actual candidates | Actual pages | Maximum pages/card | Proposal pages |\n|---|---|---:|---:|---:|---:|---:|\n");
    for channel in registry::CHANNELS {
        let id = channel.id;
        let fixture = format!("fixtures/{id}/cases.json");
        let cases: Vec<Case> = serde_json::from_slice(
            &fs::read(root.join(&fixture)).unwrap_or_else(|e| panic!("{fixture}: {e}")),
        )
        .unwrap();
        assert_eq!(cases.len(), 30, "{id} needs 30 dates");
        let implemented = channel.implemented();
        let curated = matches!(channel.adapter, Adapter::Curated);
        let mut text = format!("# {} · 30-day formatting preview\n\n[All channels](README.md) · [Design review](DESIGN-REVIEW.md) · [Raw fixture inputs]({fixture})\n\nOctober 13–November 11, 2026. Each interior is exactly **6 rows × 22 grapheme cells**. Borders are guides, not displayed content. Blank cells and page breaks are preserved. A Markdown font may give emoji a different width from one actual board cell. Working home-relative adapters use America/New_York and each case's explicit UTC clock. Planned fixtures identify any observer or time-zone overrides in their inputs.\n\n", channel.name);
        if implemented {
            text.push_str("**Working content path.** Each case below is passed through the current parser/adapter and production pagination. These are independent content snapshots, not a simulation of the live schedule or real forecasts. Each candidate is shown; eligibility, budgets, dwell, and repeat policies still govern actual playback.\n\n");
        } else {
            text.push_str("**No live adapter exists.** Actual production output is **no live card** on every date below. Proposed pages are authored layout sketches passed only through the real generic paginator. Raw inputs are proposed contracts or synthetic provider-shaped fixtures; no implemented adapter converts them into these pages. These are neither predictions nor a completed integration.\n\n");
        }
        if curated {
            let pack = Pack::bundled().unwrap();
            let count = pack
                .records
                .iter()
                .filter(|r| r.kind == id && r.ready)
                .count();
            writeln!(text, "**Production pack baseline:** {count} ready records currently ship for this channel. The fixture pack for each date is isolated and admitted only for this preview; it does not replenish or alter the live content pack. Synthetic records are not verified editorial content.\n").unwrap();
        }
        if id == "aircraft" {
            text.push_str("**Route coverage:** four cases add explicitly synthetic, normalized VRS lookup results outside the raw ADSB.lol payload. They exercise the real `enrich_aircraft` plausibility check and continuation-page fitter. This preview does not replay VRS release downloads, CSV imports, or cache refreshes; a LISTED route is not a confirmed live flight plan.\n\n");
        }
        if id == "space" {
            text.push_str("## Existing test button output\n\nThis is the real generic sample card used by the Space passes test button; it makes no orbital prediction.\n");
            render_card(
                &mut text,
                &fit(
                    crate::runtime::demo_card("test", "TEST SPACE PASSES", "2026-10-13"),
                    None,
                ),
            );
        }
        text.push_str("## Coverage\n\n| Date | Scenario | Provenance | Result | Pages |\n|---|---|---|---|---:|\n");
        let mut sections = String::new();
        let mut pages = Vec::new();
        let mut empty = 0;
        let mut errors = 0;
        let mut provenance = BTreeMap::new();
        let mut proposal_pages = 0;
        for (i, case) in cases.iter().enumerate() {
            assert_eq!(
                case.date,
                (start + Duration::days(i as i64)).date_naive().to_string(),
                "{id} has an unexpected date"
            );
            assert_eq!(
                case.date,
                case.now
                    .with_timezone(&chrono_tz::America::New_York)
                    .date_naive()
                    .to_string(),
                "{id} preview date differs from its adapter clock"
            );
            *provenance.entry(&case.provenance).or_insert(0usize) += 1;
            let result = compose(id, case);
            let status = if !implemented {
                "unimplemented"
            } else {
                match &result {
                    Err(_) => "error",
                    Ok(cards) if cards.is_empty() => "empty",
                    _ => "card",
                }
            };
            assert_eq!(
                status, case.expected,
                "{id} {} ({}) returned {result:?}",
                case.date, case.label
            );
            let pack = curated.then(|| serde_json::from_value::<Pack>(case.input.clone()).unwrap());
            let fitted: Vec<_> = result
                .as_ref()
                .ok()
                .into_iter()
                .flatten()
                .cloned()
                .map(|card| fit(card, pack.as_ref()))
                .collect();
            let case_pages: usize = fitted.iter().map(|card| card.parts.len()).sum();
            let proposed = if !implemented {
                proposal(id, case).map(|card| fit(card, None))
            } else {
                None
            };
            proposal_pages += proposed.as_ref().map_or(0, |card| card.parts.len());
            if status == "empty" {
                empty += 1;
            }
            if status == "error" {
                errors += 1;
            }
            pages.extend(fitted.iter().map(|card| card.parts.len()));
            writeln!(
                text,
                "| [{}](#day-{}--{}) | {} | {} | {} | {} |",
                case.date,
                i + 1,
                case.date,
                case.label.replace('|', "/"),
                case.provenance.replace('|', "/"),
                status,
                case_pages
            )
            .unwrap();
            writeln!(sections, "\n## Day {} · {}\n\n**{}** · **{}**\n\n{}\n\nInput: [case {} in the raw JSON]({fixture}) · Adapter result: **{status}**.\n", i+1, case.date, case.label, case.provenance, case.note, i+1).unwrap();
            for url in &case.source_urls {
                writeln!(sections, "Source: <{url}>\n").unwrap();
            }
            if let Err(error) = &result {
                writeln!(
                    sections,
                    "Rejected input: `{error}`. No fabricated fallback card is shown.\n"
                )
                .unwrap();
            }
            if status == "empty" {
                sections.push_str("**No card.** This channel skips its turn; there is no blank or all-clear card to render.\n");
            }
            for (candidate, card) in fitted.iter().enumerate() {
                writeln!(
                    sections,
                    "\nCandidate {} · `{}` · {} pages · {} seconds total dwell",
                    candidate + 1,
                    card.item_id,
                    card.parts.len(),
                    card.parts.len() as u64 * card.dwell_ms / 1000
                )
                .unwrap();
                render_card(&mut sections, card);
            }
            if let Some(card) = &proposed {
                sections.push_str("\n### Layout proposal only\n\nActual live output: none. This manually authored copy has only been run through `Card::fit`; it is not adapter output.\n");
                render_card(&mut sections, card);
            }
            outputs.push(json!({"channelId":id,"date":case.date,"label":case.label,"provenance":case.provenance,"status":status,"error":result.err(),"cards":fitted,"proposal":proposed}));
        }
        let total: usize = pages.iter().sum();
        let maximum = pages.iter().copied().max().unwrap_or(0);
        writeln!(text, "\n{} rendered candidates · {total} actual pages · maximum {maximum} pages per candidate · {empty} empty dates · {errors} rejected dates · {proposal_pages} proposal pages.\n", pages.len()).unwrap();
        text.push_str(&sections);
        fs::write(root.join(format!("{id}.md")), text).unwrap();
        writeln!(
            index,
            "| [{}]({id}.md) | {} | 30 | {} | {total} | {maximum} | {proposal_pages} |",
            channel.name,
            if implemented {
                "Working adapter"
            } else {
                "Proposal only"
            },
            pages.len()
        )
        .unwrap();
        summary.push(json!({"id":id,"name":channel.name,"implemented":implemented,"cases":cases.len(),"cards":pages.len(),"pages":total,"maxPages":maximum,"multiPageCards":pages.iter().filter(|&&n|n>1).count(),"emptyDates":empty,"rejectedDates":errors,"proposalPages":proposal_pages,"provenance":provenance}));
    }
    assert_eq!(outputs.len(), registry::CHANNELS.len() * 30);
    fs::write(
        root.join("outputs.json"),
        serde_json::to_vec_pretty(&outputs).unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("summary.json"),
        serde_json::to_vec_pretty(&summary).unwrap(),
    )
    .unwrap();
    index.push_str("\n## Reading these previews\n\n- The interior of each fence is six rows of 22 grapheme cells. Borders are measuring guides. Blank cells are padded; text is not manually rewrapped for Markdown. Emoji can appear wider in a Markdown font than their single board cell.\n- A case may have several eligible candidates; each is printed separately. These are input snapshots, not a month-long simulation of polling, budgets, repeat limits, or scheduler order. Empty and invalid responses get explicit outcomes, not fabricated display cards.\n- Words and museum objects use isolated fixture packs. Four words and three museum objects currently ship; no science-history or century-history records ship. Fixture admission does not establish factual verification.\n- Sources and raw payloads live alongside [the fixtures](fixtures/). API-shaped synthetic payloads are passed through real parsers where adapters exist. Curated channels consume the current Record/Pack JSON schema; there is no raw dictionary or museum API adapter to imply. Local-calculation proposals explicitly use proposed inputs, not invented vendor APIs.\n- Historical weather model data replayed into forecast-shaped inputs are retrospective tests, not historical forecast verification. Any alert replay from another region is a labeled display exercise, not evidence of a Boston alert.\n- Colors already implemented in WOTD are listed after each page. New palette ideas and hand-edited storytelling alternatives appear only in the design review. No model integration or new styling was implemented.\n\n## Reproduce and verify\n\nFrom the repository root, with saved fixture JSON available:\n\n```sh\nrtk cargo test -p almanac-core preview_tests::generate_channel_previews --locked -- --ignored --nocapture\nrtk proxy node docs/channel-previews/verify.cjs\n```\n\nThe Rust generator checks expected parser outcomes, all 30 dates, cell bounds, and text preservation. The JavaScript check compares every Markdown page to `SplitFlapCore.message`, including styled glyph overrides, and rejects renderer truncation. Both run offline and use only in-memory preview stores. Regeneration overwrites generated channel Markdown, this index, `outputs.json`, `summary.json`, and `verification.json`; the separately authored design review is retained.\n\n[Machine-readable rendered cards](outputs.json) · [Coverage and page counts](summary.json) · [Renderer verification](verification.json)\n");
    fs::write(root.join("README.md"), index).unwrap();
    println!(
        "Wrote {} channel dossiers, {} dated cases to {}",
        registry::CHANNELS.len(),
        outputs.len(),
        root.display()
    );
}
