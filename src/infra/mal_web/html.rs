//! HTML extraction helpers for MyAnimeList pages.

use crate::domain::relation::RelationKind;

/// Extract the HTML-escaped `data-items` attribute value.
pub(super) fn extract_data_items(html: &str) -> Option<String> {
    let start = html.find("data-items=\"")? + "data-items=\"".len();
    let rest = &html[start..];
    let end = rest.find('"')?;
    Some(html_unescape(&rest[..end]))
}

/// Decode the handful of HTML entities MyAnimeList emits inside the attribute.
pub fn html_unescape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(idx) = rest.find('&') {
        out.push_str(&rest[..idx]);
        rest = &rest[idx..];
        let Some(semi) = rest.find(';').filter(|s| *s <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..semi];
        let decoded = match entity {
            "quot" => Some('"'),
            "amp" => Some('&'),
            "apos" => Some('\''),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "nbsp" => Some(' '),
            other => other
                .strip_prefix('#')
                .and_then(|n| {
                    if let Some(hex) = n.strip_prefix('x').or_else(|| n.strip_prefix('X')) {
                        u32::from_str_radix(hex, 16).ok()
                    } else {
                        n.parse::<u32>().ok()
                    }
                })
                .and_then(char::from_u32),
        };
        match decoded {
            Some(ch) => {
                out.push(ch);
                rest = &rest[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn parse_tile_relations(section: &str, out: &mut Vec<(i64, RelationKind)>) {
    let mut cursor = 0usize;
    while let Some(rel_pos) = section[cursor..].find("class=\"relation\"") {
        let rel_start = cursor + rel_pos;
        let Some(div_end) = section[rel_start..].find("</div>") else {
            break;
        };
        let relation = relation_label(slice(section, rel_start, rel_start + div_end));
        let Some(title_pos) = section[rel_start..].find("class=\"title\"") else {
            break;
        };
        let title_start = rel_start + title_pos;
        let Some(link) = first_link(slice(section, title_start, title_start + 400)) else {
            cursor = rel_start + div_end;
            continue;
        };
        cursor = title_start + 200;
        if let Some((mal_id, true)) = mal_id_from_url(&link.0)
            && relation != RelationKind::Adaptation
        {
            out.push((mal_id, relation));
        }
    }
}

fn parse_table_relations(section: &str, out: &mut Vec<(i64, RelationKind)>) {
    let mut cursor = 0usize;
    while let Some(td_pos) = section[cursor..].find("nowrap\">") {
        let td_start = cursor + td_pos;
        let Some(close) = section[td_start..].find("</td>") else {
            break;
        };
        let relation = relation_label(slice(section, td_start, td_start + close));
        cursor = td_start + close;
        let Some(block_end) = section[cursor..].find("</tr>").map(|i| cursor + i) else {
            break;
        };
        let block = slice(section, cursor, block_end);
        for link in all_links(block) {
            if let Some((mal_id, true)) = mal_id_from_url(&link)
                && relation != RelationKind::Adaptation
            {
                out.push((mal_id, relation));
            }
        }
        cursor = block_end;
    }
}

/// Parse the "Related Entries" block of an anime page (fallback backend).
pub fn parse_related_entries(html: &str) -> Vec<(i64, RelationKind)> {
    let Some(start) = html.find("id=\"related_entries\"") else {
        return Vec::new();
    };
    let section = &html[start..];
    let end = section[1..].find("<h2").map_or(section.len(), |i| i + 1);
    let section = &section[..end];
    let mut results = Vec::new();
    parse_tile_relations(section, &mut results);
    parse_table_relations(section, &mut results);
    results.dedup();
    results
}

fn slice(text: &str, start: usize, end: usize) -> &str {
    let start = start.min(text.len());
    let end = end.min(text.len());
    if start >= end { "" } else { &text[start..end] }
}

fn relation_label(text: &str) -> RelationKind {
    let after_tag = text.find('>').map_or(text, |i| &text[i + 1..]);
    let label = after_tag
        .split('(')
        .next()
        .unwrap_or("")
        .split('<')
        .next()
        .unwrap_or("")
        .trim()
        .trim_end_matches(':')
        .trim();
    RelationKind::parse(label)
}

fn first_link(fragment: &str) -> Option<(String, String)> {
    let href = fragment.find("href=\"")? + "href=\"".len();
    let url_end = fragment[href..].find('"')? + href;
    let url = fragment[href..url_end].to_string();
    let after = &fragment[url_end..];
    let text_start = after.find('>')? + 1;
    let text_end = after[text_start..].find('<').map(|i| i + text_start)?;
    Some((url, after[text_start..text_end].trim().to_string()))
}

fn all_links(fragment: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut cursor = 0usize;
    while let Some(pos) = fragment[cursor..].find("href=\"") {
        let href = cursor + pos + "href=\"".len();
        let Some(end) = fragment[href..].find('"') else {
            break;
        };
        links.push(fragment[href..href + end].to_string());
        cursor = href + end;
    }
    links
}

fn mal_id_from_url(url: &str) -> Option<(i64, bool)> {
    let (kind, rest) = if let Some(rest) = url.split("/anime/").nth(1) {
        ("anime", rest)
    } else {
        ("manga", url.split("/manga/").nth(1)?)
    };
    let id: i64 = rest.split(['/', '?']).next()?.parse().ok()?;
    Some((id, kind == "anime"))
}
