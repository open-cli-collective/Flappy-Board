use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Message {
    pub id: String,
    pub lines: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<StyledCell>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StyledCell {
    pub at: CellPosition,
    pub value: StyledGlyph,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CellPosition {
    pub x: usize,
    pub y: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StyledGlyph {
    pub text: String,
    pub text_color: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Card {
    pub channel_id: String,
    pub item_id: String,
    pub parts: Vec<Message>,
    pub dwell_ms: u64,
    pub valid_on: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_until_ms: Option<i64>,
}

impl Card {
    /// Reflow ordinary content without losing text or changing already-fitting pages.
    pub fn fit(mut self, rows: usize, columns: usize) -> Self {
        assert!(rows > 0 && columns > 0, "A card needs a nonempty board");
        self.parts = self
            .parts
            .into_iter()
            .flat_map(|part| {
                if part.lines.len() <= rows
                    && part
                        .lines
                        .iter()
                        .all(|line| line.graphemes(true).count() <= columns)
                {
                    return vec![part];
                }
                let mut pages = Vec::new();
                let mut page = Vec::new();
                let mut blank_lines = 0;
                for line in &part.lines {
                    if line.trim().is_empty() {
                        blank_lines += 1;
                        continue;
                    }
                    let wrapped = wrap_line(line, columns);
                    let first = wrapped
                        .iter()
                        .position(|line| !line.trim().is_empty())
                        .unwrap();
                    let end = wrapped
                        .iter()
                        .rposition(|line| !line.trim().is_empty())
                        .unwrap()
                        + 1;
                    let group = &wrapped[first..end];
                    // Keep a source line together whenever its wrapped form fits one page.
                    if !page.is_empty()
                        && page
                            .len()
                            .saturating_add(blank_lines)
                            .saturating_add(group.len())
                            > rows
                    {
                        pages.push(std::mem::take(&mut page));
                    }
                    if !page.is_empty() {
                        page.extend(std::iter::repeat_n(String::new(), blank_lines));
                    }
                    blank_lines = 0;
                    for line in group {
                        if page.len() == rows {
                            pages.push(std::mem::take(&mut page));
                        }
                        page.push(line.clone());
                    }
                }
                if !page.is_empty() {
                    pages.push(page);
                }
                let multiple = pages.len() > 1;
                pages
                    .into_iter()
                    .enumerate()
                    .map(|(index, lines)| Message {
                        id: if multiple {
                            format!("{}:page:{}", part.id, index + 1)
                        } else {
                            part.id.clone()
                        },
                        lines,
                        cells: vec![],
                    })
                    .collect()
            })
            .collect();
        self
    }
}

fn wrap_line(line: &str, columns: usize) -> Vec<String> {
    let graphemes: Vec<&str> = line.graphemes(true).collect();
    let mut remaining = graphemes.as_slice();
    let mut lines = Vec::new();
    while remaining.len() > columns {
        let end = remaining[..=columns]
            .iter()
            .rposition(|grapheme| grapheme.chars().all(char::is_whitespace))
            .filter(|index| *index > 0)
            .unwrap_or(columns);
        lines.push(remaining[..end].concat().trim_end().to_owned());
        remaining = &remaining[end..];
        while remaining
            .first()
            .is_some_and(|grapheme| grapheme.chars().all(char::is_whitespace))
        {
            remaining = &remaining[1..];
        }
    }
    lines.push(remaining.concat());
    lines
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterruptKind {
    Aircraft,
    Space,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Interrupt {
    pub kind: InterruptKind,
    pub event_id: String,
    pub valid_until_ms: i64,
    pub score: i32,
    pub event_at_ms: i64,
    pub card: Card,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aircraft: Option<crate::aircraft_history::AircraftObservation>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Start {
    pub kind: InterruptKind,
    pub event_id: String,
    pub started_at_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OrdinaryShown {
    pub channel_id: String,
    pub item_id: String,
    pub shown_at_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Presentation {
    pub sequence: u64,
    pub channel_id: String,
    pub item_id: String,
    pub part: usize,
    pub parts: usize,
    pub dwell_ms: u64,
    pub message: Message,
    pub kind: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(lines: &[&str]) -> Card {
        Card {
            channel_id: "test".into(),
            item_id: "item".into(),
            parts: vec![Message {
                id: "message".into(),
                lines: lines.iter().map(|line| (*line).into()).collect(),
                cells: vec![],
            }],
            dwell_ms: 45_000,
            valid_on: Some("2026-10-12".into()),
            valid_until_ms: None,
        }
    }
    fn lines(card: &Card) -> Vec<&str> {
        card.parts
            .iter()
            .flat_map(|part| part.lines.iter().map(String::as_str))
            .collect()
    }
    #[test]
    fn optional_card_expiry_is_backward_compatible_and_survives_pagination() {
        let plain = card(&["A LONG LINE THAT NEEDS MORE THAN ONE PAGE"]);
        let value = serde_json::to_value(&plain).unwrap();
        assert!(value.get("validUntilMs").is_none());
        assert_eq!(serde_json::from_value::<Card>(value).unwrap(), plain);
        let mut expiring = plain;
        expiring.valid_until_ms = Some(1_800_000);
        let value = serde_json::to_value(&expiring).unwrap();
        assert_eq!(value["validUntilMs"], 1_800_000);
        assert_eq!(serde_json::from_value::<Card>(value).unwrap(), expiring);
        assert_eq!(expiring.fit(2, 8).valid_until_ms, Some(1_800_000));
    }
    #[test]
    fn optional_glyph_overrides_keep_the_renderer_json_contract() {
        let plain = serde_json::json!({"id":"message","lines":["WORD"]});
        let mut message: Message = serde_json::from_value(plain.clone()).unwrap();
        assert!(message.cells.is_empty());
        assert_eq!(serde_json::to_value(&message).unwrap(), plain);
        message.cells.push(StyledCell {
            at: CellPosition { x: 1, y: 0 },
            value: StyledGlyph {
                text: "e\u{301}".into(),
                text_color: "#ffcb69".into(),
            },
        });
        let styled = serde_json::json!({
            "id":"message", "lines":["WORD"],
            "cells":[{"at":{"x":1,"y":0},"value":{"text":"e\u{301}","textColor":"#ffcb69"}}]
        });
        assert_eq!(serde_json::to_value(&message).unwrap(), styled);
        assert_eq!(serde_json::from_value::<Message>(styled).unwrap(), message);
    }
    #[test]
    fn reflow_discards_cell_coordinates_before_post_fit_styling() {
        let mut source = card(&["A LONG WORD LINE"]);
        source.parts[0].cells.push(StyledCell {
            at: CellPosition { x: 7, y: 0 },
            value: StyledGlyph {
                text: "W".into(),
                text_color: "#ffcb69".into(),
            },
        });
        assert!(source
            .fit(2, 5)
            .parts
            .iter()
            .all(|part| part.cells.is_empty()));
    }
    #[test]
    fn wrapping_preserves_words_and_metadata_with_stable_page_ids() {
        let source = card(&[
            "HOME WEATHER",
            "",
            "THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG",
            "FORECAST TOMORROW IS PARTLY CLOUDY",
        ]);
        let fitted = source.clone().fit(3, 12);
        assert!(fitted.parts.len() > 1);
        assert!(fitted.parts.iter().all(|part| part.lines.len() <= 3
            && part
                .lines
                .iter()
                .all(|line| line.graphemes(true).count() <= 12)));
        assert_eq!(
            lines(&source)
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>(),
            lines(&fitted)
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
        );
        assert_eq!(fitted.channel_id, source.channel_id);
        assert_eq!(fitted.item_id, source.item_id);
        assert_eq!(fitted.dwell_ms, source.dwell_ms);
        assert_eq!(fitted.valid_on, source.valid_on);
        assert_eq!(fitted.parts[0].id, "message:page:1");
        assert_eq!(fitted, source.fit(3, 12));
        assert_eq!(fitted.clone().fit(3, 12), fitted);
    }
    #[test]
    fn long_tokens_split_only_between_complete_graphemes() {
        let token = "A👩‍💻e\u{301}🇺🇸BC👨‍👩‍👧‍👦D";
        let fitted = card(&[token]).fit(2, 3);
        assert_eq!(lines(&fitted), vec!["A👩‍💻e\u{301}", "🇺🇸BC", "👨‍👩‍👧‍👦D"]);
        assert_eq!(lines(&fitted).concat(), token);
        assert_eq!(
            lines(&card(&["ABCDEFGHIJK"]).fit(2, 4)),
            vec!["ABCD", "EFGH", "IJK"]
        );
    }
    #[test]
    fn wrapping_keeps_internal_blank_lines_without_empty_pages() {
        let fitted = card(&["", "FIRST", "", "SECOND", "", "", "THIRD", "", "", ""]).fit(3, 22);
        assert_eq!(fitted.parts.len(), 2);
        assert_eq!(fitted.parts[0].lines, vec!["FIRST", "", "SECOND"]);
        assert_eq!(fitted.parts[1].lines, vec!["THIRD"]);
    }
    #[test]
    fn pagination_keeps_each_wrapped_source_line_together() {
        let forecast = [
            "14:00 64F/18C PARTLY CLOUDY",
            "15:00 64F/18C PARTLY CLOUDY",
            "16:00 64F/18C PARTLY CLOUDY",
        ];
        let fitted = card(&[
            "HOME WEATHER",
            "64F/18C CLEAR",
            "FEELS LIKE 61F/16C",
            "WIND FROM N 5 MPH",
            "",
            forecast[0],
            forecast[1],
            forecast[2],
        ])
        .fit(6, 22);
        assert_eq!(fitted.parts.len(), 2);
        assert_eq!(fitted.parts[0].lines.len(), 4);
        assert_eq!(fitted.parts[1].lines.len(), 6);
        assert_eq!(
            fitted.parts[1]
                .lines
                .chunks(2)
                .map(|lines| lines.join(" "))
                .collect::<Vec<_>>(),
            forecast
        );
    }
    #[test]
    fn existing_wide_cards_keep_their_layout_and_ids() {
        let mut source = card(&[
            "HOME WEATHER",
            "",
            "23:00  54F/12C  HEAVY FREEZING RAIN",
            "",
        ]);
        source.parts.push(Message {
            id: "message:next".into(),
            lines: vec!["A SECOND PAGE".into()],
            cells: vec![],
        });
        assert_eq!(source.clone().fit(8, 56), source);
    }
}
