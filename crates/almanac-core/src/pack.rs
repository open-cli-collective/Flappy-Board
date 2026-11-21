use crate::{
    model::{Card, CellPosition, Message, StyledCell, StyledGlyph},
    store::Store,
};
use chrono::{Datelike, Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Record {
    pub id: String,
    pub kind: String,
    pub lines: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emphasis: Option<String>,
    pub event_date: Option<NaiveDate>,
    pub source_urls: Vec<String>,
    pub verification: String,
    pub reuse: String,
    pub ready: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Pack {
    pub version: u32,
    pub records: Vec<Record>,
}

impl Pack {
    pub fn bundled() -> Result<Self, String> {
        let pack: Self = serde_json::from_str(include_str!("../../../content/seed.json"))
            .map_err(|e| e.to_string())?;
        pack.validate()?;
        Ok(pack)
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        let input = std::fs::read(path).map_err(|e| format!("Cannot read content pack: {e}"))?;
        let pack: Self =
            serde_json::from_slice(&input).map_err(|e| format!("Invalid content pack: {e}"))?;
        pack.validate()?;
        Ok(pack)
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err("Unsupported content pack version".into());
        }
        let mut ids = HashSet::new();
        for r in &self.records {
            if r.id.trim().is_empty() || !ids.insert(&r.id) {
                return Err("Missing or duplicate content ID".into());
            }
            if !crate::registry::find(&r.kind)
                .is_some_and(|channel| matches!(channel.adapter, crate::registry::Adapter::Curated))
            {
                return Err(format!("Unknown content kind: {}", r.kind));
            }
            if let Some(word) = &r.emphasis {
                if r.kind != "word_of_day"
                    || word.trim().is_empty()
                    || word.trim() != word
                    || word.contains(['\r', '\n', '\t'])
                    || !r.lines.iter().any(|line| line == &format!("✨ {word} ✨"))
                {
                    return Err(format!(
                        "Content {} emphasis must match its decorated word line",
                        r.id
                    ));
                }
            }
            if r.ready {
                if r.lines.is_empty()
                    || r.lines.iter().all(|line| line.trim().is_empty())
                    || r.lines.len() > 8
                    || r.lines.iter().any(|line| {
                        line.graphemes(true).count() > 56 || line.contains(['\r', '\n', '\t'])
                    })
                {
                    return Err(format!(
                        "Content {} must fit a nonempty designed 8x56 card",
                        r.id
                    ));
                }
                if r.source_urls.is_empty()
                    || r.source_urls.iter().any(|s| !s.starts_with("https://"))
                    || r.verification.trim().is_empty()
                    || r.reuse.trim().is_empty()
                {
                    return Err(format!(
                        "Ready content {} lacks source, verification or reuse metadata",
                        r.id
                    ));
                }
                if r.kind.ends_with("history") && r.event_date.is_none() {
                    return Err(format!("History item {} requires an exact eventDate", r.id));
                }
            }
        }
        Ok(())
    }
    pub fn cards(&self, date: NaiveDate, store: &Store) -> Result<Vec<Card>, String> {
        let mut cards = Vec::new();
        for kind in crate::registry::CHANNELS
            .iter()
            .filter(|channel| matches!(channel.adapter, crate::registry::Adapter::Curated))
            .map(|channel| channel.id)
        {
            let mut eligible: Vec<_> = self
                .records
                .iter()
                .filter(|r| {
                    r.ready
                        && r.kind == kind
                        && match r.kind.as_str() {
                            "science_history" => r.event_date.is_some_and(|d| {
                                d.month() == date.month()
                                    && d.day() == date.day()
                                    && d.year() < date.year()
                            }),
                            "century_history" => r.event_date.is_some_and(|d| {
                                d.month() == date.month()
                                    && d.day() == date.day()
                                    && d.year() == date.year() - 100
                            }),
                            _ => true,
                        }
                })
                .collect();
            eligible.sort_by(|a, b| a.id.cmp(&b.id));
            if eligible.is_empty() {
                continue;
            }
            let key = date.to_string();
            let pinned = store.daily(kind, &key)?;
            let record =
                if let Some(existing) = eligible.iter().find(|r| Some(&r.id) == pinned.as_ref()) {
                    *existing
                } else {
                    let window = if kind == "met_object" { 30 } else { 60 };
                    let recent = store.recent(
                        kind,
                        &date
                            .checked_sub_days(Days::new(window))
                            .unwrap_or(date)
                            .to_string(),
                    )?;
                    // When the pool is exhausted, choose the least recently displayed item.
                    let selected = eligible
                        .iter()
                        .find(|r| !recent.contains(&r.id))
                        .copied()
                        .unwrap_or_else(|| {
                            *eligible
                                .iter()
                                .max_by_key(|r| {
                                    recent
                                        .iter()
                                        .position(|id| id == &r.id)
                                        .unwrap_or(usize::MAX)
                                })
                                .unwrap()
                        });
                    store.pin(kind, &key, &selected.id)?;
                    selected
                };
            cards.push(Card {
                channel_id: kind.into(),
                item_id: record.id.clone(),
                parts: vec![Message {
                    id: record.id.clone(),
                    lines: record.lines.clone(),
                    cells: vec![],
                }],
                dwell_ms: 45_000,
                valid_on: Some(key),
                valid_until_ms: None,
            });
        }
        Ok(cards)
    }
    pub fn style_card(&self, card: &mut Card, columns: usize) {
        let Some(word) = self
            .records
            .iter()
            .find(|record| record.id == card.item_id && record.kind == card.channel_id)
            .and_then(|record| record.emphasis.as_deref())
        else {
            return;
        };
        let decorated = format!("✨ {word} ✨");
        let width = decorated.graphemes(true).count();
        for part in &mut card.parts {
            // Styling is rebuilt from final rows, so reflow cannot leave old coordinates.
            part.cells.clear();
            for (y, line) in part.lines.iter_mut().enumerate() {
                if line.trim() != decorated || width > columns {
                    continue;
                }
                let padding = (columns - width) / 2;
                *line = format!("{}{decorated}", " ".repeat(padding));
                part.cells.extend(
                    word.graphemes(true)
                        .enumerate()
                        .map(|(x, text)| StyledCell {
                            at: CellPosition {
                                x: padding + 2 + x,
                                y,
                            },
                            value: StyledGlyph {
                                text: text.into(),
                                text_color: "#ffcb69".into(),
                            },
                        }),
                );
            }
        }
    }
    pub fn audit(&self, year: i32) -> serde_json::Value {
        let mut counts = BTreeMap::new();
        for kind in crate::registry::CHANNELS
            .iter()
            .filter(|channel| matches!(channel.adapter, crate::registry::Adapter::Curated))
            .map(|channel| channel.id)
        {
            counts.insert(
                kind,
                self.records
                    .iter()
                    .filter(|r| r.ready && r.kind == kind)
                    .count(),
            );
        }
        let history_dates: HashSet<_> = self
            .records
            .iter()
            .filter(|r| r.ready && r.kind == "science_history")
            .filter_map(|r| r.event_date.map(|d| (d.month(), d.day())))
            .collect();
        serde_json::json!({"readyCounts":counts,"historyDistinctDates":history_dates.len(),"centuryTargetYear":year-100,"centuryTargetCount":self.records.iter().filter(|r|r.ready && r.kind == "century_history" && r.event_date.is_some_and(|d|d.year()==year-100)).count(),"draftCount":self.records.iter().filter(|r|!r.ready).count(),"validation":self.validate().err()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn record(id: &str, kind: &str, date: Option<&str>) -> Record {
        Record {
            id: id.into(),
            kind: kind.into(),
            lines: vec!["FIXTURE ONLY".into()],
            emphasis: None,
            event_date: date.map(|d| d.parse().unwrap()),
            source_urls: vec!["https://example.org/fixture".into()],
            verification: "test fixture".into(),
            reuse: "test fixture".into(),
            ready: true,
        }
    }
    fn card(record: &Record) -> Card {
        Card {
            channel_id: record.kind.clone(),
            item_id: record.id.clone(),
            parts: vec![Message {
                id: record.id.clone(),
                lines: record.lines.clone(),
                cells: vec![],
            }],
            dwell_ms: 45_000,
            valid_on: None,
            valid_until_ms: None,
        }
    }
    #[test]
    fn bundled_word_emphasis_follows_fitted_rows_on_compact_and_roomier_grids() {
        let pack = Pack::bundled().unwrap();
        for (rows, columns) in [(6, 22), (8, 32)] {
            for record in &pack.records {
                let mut fitted = card(record).fit(rows, columns);
                let before = fitted.clone();
                pack.style_card(&mut fitted, columns);
                let Some(word) = &record.emphasis else {
                    assert_eq!(fitted, before);
                    continue;
                };
                let decorated = format!("✨ {word} ✨");
                let padding = (columns - decorated.graphemes(true).count()) / 2;
                assert_eq!(
                    fitted.parts[0].lines[1],
                    format!("{}{decorated}", " ".repeat(padding))
                );
                assert_eq!(fitted.parts[0].lines[0], record.lines[0]);
                let letters: String = fitted
                    .parts
                    .iter()
                    .flat_map(|part| &part.cells)
                    .map(|cell| cell.value.text.as_str())
                    .collect();
                assert_eq!(&letters, word);
                for part in &fitted.parts {
                    assert!(part.lines.len() <= rows);
                    assert!(part
                        .lines
                        .iter()
                        .all(|line| line.graphemes(true).count() <= columns));
                    for cell in &part.cells {
                        assert!(cell.at.x < columns && cell.at.y < part.lines.len());
                        assert_eq!(
                            part.lines[cell.at.y].graphemes(true).nth(cell.at.x),
                            Some(cell.value.text.as_str())
                        );
                        assert_eq!(cell.value.text_color, "#ffcb69");
                        assert_ne!(cell.value.text, "✨");
                    }
                }
                let styled = fitted.clone();
                pack.style_card(&mut fitted, columns);
                assert_eq!(fitted, styled);
            }
        }
    }
    #[test]
    fn emphasis_uses_grapheme_coordinates_and_requires_exact_word_metadata() {
        let mut word = record("graphemes", "word_of_day", None);
        word.emphasis = Some("e\u{301}👩‍💻".into());
        word.lines = vec!["WORD OF THE DAY/NOUN".into(), "✨ e\u{301}👩‍💻 ✨".into()];
        let mut pack = Pack {
            version: 1,
            records: vec![word],
        };
        pack.validate().unwrap();
        for (rows, columns) in [(6, 22), (8, 32)] {
            let mut fitted = card(&pack.records[0]).fit(rows, columns);
            pack.style_card(&mut fitted, columns);
            let cells = &fitted.parts[0].cells;
            assert_eq!(cells.len(), 2);
            assert_eq!(cells[0].value.text, "e\u{301}");
            assert_eq!(cells[1].value.text, "👩‍💻");
            assert_eq!(
                cells[0].at,
                CellPosition {
                    x: (columns - 6) / 2 + 2,
                    y: 1
                }
            );
            assert_eq!(cells[1].at.x, cells[0].at.x + 1);
        }
        pack.records[0].emphasis = Some("DIFFERENT".into());
        assert!(pack.validate().is_err());
    }
    #[test]
    fn selections_pin_and_century_moves_with_year() {
        let store = Store::open(Path::new(":memory:")).unwrap();
        let pack = Pack {
            version: 1,
            records: vec![
                record("one", "word_of_day", None),
                record("two", "word_of_day", None),
                record("old", "century_history", Some("1926-10-12")),
            ],
        };
        pack.validate().unwrap();
        let date = "2026-10-12".parse().unwrap();
        assert_eq!(
            pack.cards(date, &store).unwrap(),
            pack.cards(date, &store).unwrap()
        );
        assert_eq!(pack.cards(date, &store).unwrap().len(), 2);
        assert_eq!(
            pack.cards("2027-10-12".parse().unwrap(), &store)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            pack.cards("2026-10-13".parse().unwrap(), &store).unwrap()[0].item_id,
            "two"
        );
    }
    #[test]
    fn invalid_ready_metadata_and_leap_dates() {
        let mut pack = Pack {
            version: 1,
            records: vec![record("leap", "science_history", Some("2000-02-29"))],
        };
        let store = Store::open(Path::new(":memory:")).unwrap();
        assert!(pack
            .cards("2026-02-28".parse().unwrap(), &store)
            .unwrap()
            .is_empty());
        assert_eq!(
            pack.cards("2028-02-29".parse().unwrap(), &store)
                .unwrap()
                .len(),
            1
        );
        pack.records[0].reuse.clear();
        assert!(pack.validate().is_err());
    }
}
