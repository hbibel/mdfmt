#[cfg(test)]
mod tests {
    use super::*;
    use crate::Source;

    #[test]
    fn source_regions_match_fixtures() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/parser/cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let source = Source::new(case["input"].as_str().unwrap().into());
            let parsed = parse(&source).unwrap();
            for expected in case["expect"].as_array().unwrap() {
                assert!(
                    parsed
                        .regions
                        .iter()
                        .any(|r| r.kind.name() == expected[0].as_str().unwrap()
                            && &source.text()[r.span.clone()] == expected[1].as_str().unwrap()),
                    "{} {expected}",
                    case["id"]
                );
            }
            for (index, region) in parsed.regions.iter().enumerate() {
                assert!(source.text().get(region.span.clone()).is_some());
                if let Some(parent) = region.parent {
                    assert!(parent < index);
                    assert!(parsed.regions[parent].span.start <= region.span.start);
                    assert!(parsed.regions[parent].span.end >= region.span.end);
                }
            }
        }
    }

    #[test]
    fn front_matter_matches_upstream_runtime_observations() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/parser/cases.json")).unwrap();
        let observations: serde_json::Value =
            serde_json::from_str(include_str!("../tools/parser-oracle/observations.json")).unwrap();
        for (case, observed) in cases
            .as_array()
            .unwrap()
            .iter()
            .zip(observations.as_array().unwrap())
        {
            let source = Source::new(case["input"].as_str().unwrap().into());
            let parsed = parse(&source).unwrap();
            let front = parsed
                .regions
                .iter()
                .find(|r| r.kind == RegionKind::FrontMatter);
            let actual = front
                .map(|r| {
                    source.text()[r.span.clone()]
                        .replace("\r\n", "\n")
                        .replace('\r', "\n")
                })
                .unwrap_or_default();
            let expected: Vec<_> = observed["frontMatterLines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect();
            // Compare content separately from trailing blank-line count, checked by exact fixture spans.
            assert_eq!(
                actual.trim_end(),
                expected.join("\n").trim_end(),
                "{}",
                case["id"]
            );
        }
    }
}
mod attention;
mod code_blocks;
mod comments;
mod container_prefix;
mod content;
mod diagnostic;
pub(crate) mod fragments;
mod heading;
mod html;
mod inline;
mod list_flow;
pub(crate) mod list_indentation;
mod math;
mod references;
mod table_flow;
pub(crate) use attention::{
    AttentionPair, BareMarker, CodeSpan, InlineAnalysis, InlineFields, inline_analysis,
};
pub(crate) use code_blocks::diagnostic_code_blocks;
pub(crate) use comments::masked_source as comment_masked_source;
pub(crate) use container_prefix::ContainerPath;
pub(crate) use content::{ContentFields, ContentKind, content_analysis};
pub(crate) use diagnostic::diagnostic_parse;
pub(crate) use heading::content as heading_content;
pub(crate) use html::html_tokens;
pub(crate) use inline::{label_end, label_end_math};
pub(crate) use list_flow::diagnostic_lists;
pub(crate) use references::{LinkKind, ReferenceAnalysis, ReferenceFields, reference_analysis};

use crate::Source;
use markdown::mdast::Node;
use std::{ops::Range, sync::LazyLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RegionKind {
    Root,
    Blockquote,
    List,
    ListItem,
    Paragraph,
    Text,
    Link,
    Image,
    InlineCode,
    Table,
    Code,
    Html,
    Definition,
    FrontMatter,
    Protected,
    Heading,
    ThematicBreak,
    Break,
}

impl RegionKind {
    pub(crate) fn is_protected(self) -> bool {
        !matches!(
            self,
            Self::Root
                | Self::Blockquote
                | Self::List
                | Self::ListItem
                | Self::Paragraph
                | Self::Text
        )
    }

    #[cfg(test)]
    fn name(self) -> &'static str {
        match self {
            Self::Paragraph => "paragraph",
            Self::Link => "link",
            Self::Image => "image",
            Self::InlineCode => "inlineCode",
            Self::Table => "table",
            Self::Code => "code",
            Self::Html => "html",
            Self::Definition => "definition",
            Self::FrontMatter => "frontMatter",
            _ => "other",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Region {
    pub span: Range<usize>,
    pub kind: RegionKind,
    pub parent: Option<usize>,
}

#[derive(Debug, Clone)]
pub(crate) struct ParsedDocument {
    pub regions: Vec<Region>,
    pub tree: Node,
}

pub(crate) fn expanded_tabs(source: &Source) -> (Source, Vec<usize>) {
    let mut expanded = String::new();
    let mut offsets = vec![0];
    let mut width = 0;
    for (index, ch) in source.text().char_indices() {
        match ch {
            '\t' => {
                let spaces = 4 - width % 4;
                expanded.extend(std::iter::repeat_n(' ', spaces));
                offsets.extend(std::iter::repeat_n(index, spaces - 1));
                offsets.push(index + 1);
                width += spaces;
            }
            _ => {
                expanded.push(ch);
                offsets.extend(index + 1..=index + ch.len_utf8());
                if matches!(ch, '\r' | '\n') {
                    width = 0;
                } else if index != 0 || ch != '\u{feff}' {
                    width += ch.len_utf16();
                }
            }
        }
    }
    (source.mapped(expanded, &offsets), offsets)
}

pub(crate) fn diagnostic_list_parse(
    source: &Source,
) -> Option<(Source, ParsedDocument, Vec<usize>)> {
    let (mut expanded, offsets) = expanded_tabs(source);
    let mut parsed = parse_gfm(&expanded).ok()?;
    loop {
        let invalid = invalid_list_interruptions(&expanded, &parsed);
        if invalid.is_empty() {
            return Some((expanded, parsed, offsets));
        }
        let mut masked = expanded.text().to_owned();
        // Equal-width masks restore paragraph interruption without moving source spans.
        for marker in invalid {
            masked.replace_range(marker..marker + 1, "x");
        }
        expanded = expanded.derive(masked);
        parsed = parse_gfm(&expanded).ok()?;
    }
}

pub(crate) fn has_unmodeled_syntax(source: &Source, parsed: &ParsedDocument) -> bool {
    has_uncertain_container_prefixes(source, parsed)
        || parsed.regions.iter().any(|region| {
            let literal = &source.text()[region.span.clone()];
            (region.kind == RegionKind::Paragraph
                && literal
                    .as_bytes()
                    .windows(2)
                    .any(|pair| pair[0] == b':' && pair[1].is_ascii_alphabetic()))
                || (region.kind == RegionKind::Html && !literal.starts_with("<!--"))
        })
}

pub(crate) fn invalid_list_interruptions(source: &Source, parsed: &ParsedDocument) -> Vec<usize> {
    // Native container recovery can lose interruption state, including across quotes.
    fn visit(
        node: &Node,
        base: usize,
        source: &Source,
        mut interrupt: Option<usize>,
        output: &mut Vec<usize>,
    ) {
        let Some(children) = node.children() else {
            return;
        };
        for child in children {
            let Some(position) = child.position() else {
                continue;
            };
            if interrupt.is_some_and(|line| position.start.line > line + 1) {
                interrupt = None;
            }
            if let Node::List(list) = child
                && interrupt.is_some()
                && let Some(item) = list.children.first().and_then(Node::position)
            {
                let raw = &source.text()[base + item.start.offset..];
                let digits = raw.trim_start_matches(' ');
                let width = if list.ordered {
                    digits.bytes().take_while(u8::is_ascii_digit).count()
                } else {
                    0
                };
                if (list.ordered && &digits[..width] != "1")
                    || list
                        .children
                        .first()
                        .and_then(Node::children)
                        .is_none_or(Vec::is_empty)
                {
                    output.push(base + item.start.offset + raw.len() - digits.len() + width);
                }
            }
            visit(
                child,
                base,
                source,
                if matches!(
                    child,
                    Node::Blockquote(_) | Node::List(_) | Node::ListItem(_)
                ) {
                    interrupt
                } else {
                    None
                },
                output,
            );
            interrupt = match child {
                Node::Paragraph(_) => Some(position.end.line),
                Node::Code(_) => {
                    let raw = source.text()
                        [base + position.start.offset..base + position.end.offset]
                        .trim_start_matches([' ', '\t']);
                    if raw.starts_with("```") || raw.starts_with("~~~") {
                        None
                    } else {
                        Some(position.end.line)
                    }
                }
                _ => None,
            };
        }
    }
    let base = parsed
        .regions
        .iter()
        .find(|region| region.kind == RegionKind::Root && region.parent.is_some())
        .map_or(0, |region| region.span.start);
    let mut output = vec![];
    visit(&parsed.tree, base, source, None, &mut output);
    output
}

pub(crate) fn has_uncertain_container_prefixes(source: &Source, parsed: &ParsedDocument) -> bool {
    if !invalid_list_interruptions(source, parsed).is_empty() {
        return true;
    }
    parsed.regions.iter().any(|region| {
        if !matches!(
            region.kind,
            RegionKind::List
                | RegionKind::ListItem
                | RegionKind::Blockquote
                | RegionKind::Paragraph
                | RegionKind::Heading
                | RegionKind::Code
                | RegionKind::ThematicBreak
        ) {
            return false;
        }
        let mut container = matches!(region.kind, RegionKind::ListItem | RegionKind::Blockquote);
        let mut parent = region.parent;
        while let Some(index) = parent {
            let ancestor = &parsed.regions[index];
            container |= matches!(ancestor.kind, RegionKind::ListItem | RegionKind::Blockquote);
            parent = ancestor.parent;
        }
        if !container {
            return false;
        }
        let line_start = source
            .line_range(source.position(region.span.start).unwrap().line)
            .unwrap()
            .start;
        if source.text()[line_start..region.span.start].contains('\t') {
            return true;
        }
        if region.kind == RegionKind::Blockquote {
            let raw = source.text()[region.span.clone()].trim_start_matches([' ', '\t']);
            if let Some(after_marker) = raw.strip_prefix('>') {
                let marker = region.span.end - raw.len();
                let separator = after_marker
                    .bytes()
                    .take_while(|byte| matches!(byte, b' ' | b'\t'))
                    .count();
                if source.text()[line_start..marker + 1 + separator].contains('\t') {
                    return true;
                }
            }
            for line in crate::md013::covered_lines(source, region.span.clone()).skip(1) {
                let text = &source.text()[source.line_range(line + 1).unwrap()];
                let mut cursor = text.len() - text.trim_start_matches([' ', '\t']).len();
                let mut quoted = false;
                while text.as_bytes().get(cursor) == Some(&b'>') {
                    quoted = true;
                    cursor += 1;
                    cursor +=
                        text[cursor..].len() - text[cursor..].trim_start_matches([' ', '\t']).len();
                }
                if quoted && text[..cursor].contains('\t') {
                    return true;
                }
            }
        }
        if region.kind == RegionKind::ListItem {
            let raw = source.text()[region.span.clone()].trim_start_matches([' ', '\t']);
            let marker = region.span.end - raw.len();
            let digits = raw.bytes().take_while(u8::is_ascii_digit).count();
            let width = if digits > 0 { digits + 1 } else { 1 };
            let separator = raw[width..]
                .bytes()
                .take_while(|byte| matches!(byte, b' ' | b'\t'))
                .count();
            return source.text()[line_start..marker + width + separator].contains('\t');
        }
        false
    })
}

pub(crate) fn equivalent(
    source: &Source,
    parsed: &ParsedDocument,
    candidate: &Source,
    reparsed: &ParsedDocument,
) -> bool {
    equivalent_with_style_changes(source, parsed, candidate, reparsed, false, false, false)
}

pub(crate) fn equivalent_with_thematic_styles(
    source: &Source,
    parsed: &ParsedDocument,
    candidate: &Source,
    reparsed: &ParsedDocument,
) -> bool {
    equivalent_with_style_changes(source, parsed, candidate, reparsed, true, false, false)
}

pub(crate) fn equivalent_with_fence_styles(
    source: &Source,
    parsed: &ParsedDocument,
    candidate: &Source,
    reparsed: &ParsedDocument,
) -> bool {
    // Only the marker-only MD048 proposer uses this path. Code AST values,
    // languages and metadata stay exact; generic code-byte protection is unchanged.
    equivalent_with_style_changes(source, parsed, candidate, reparsed, false, true, false)
}

pub(crate) fn equivalent_with_heading_styles(
    source: &Source,
    parsed: &ParsedDocument,
    candidate: &Source,
    reparsed: &ParsedDocument,
) -> bool {
    crate::md003::source_contents(source, parsed)
        == crate::md003::source_contents(candidate, reparsed)
        && equivalent_with_style_changes(source, parsed, candidate, reparsed, false, false, true)
}

fn equivalent_with_style_changes(
    source: &Source,
    parsed: &ParsedDocument,
    candidate: &Source,
    reparsed: &ParsedDocument,
    thematic_styles: bool,
    fence_styles: bool,
    heading_styles: bool,
) -> bool {
    fn normalize(node: &mut Node) {
        node.position_set(None);
        if let Node::Text(text) = node {
            text.value = text
                .value
                .split_ascii_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
        }
        if let Some(children) = node.children_mut() {
            for child in children {
                normalize(child);
            }
        }
    }
    let mut before = parsed.tree.clone();
    let mut after = reparsed.tree.clone();
    normalize(&mut before);
    normalize(&mut after);
    let protected = |source: &Source, parsed: &ParsedDocument| {
        parsed
            .regions
            .iter()
            .filter(|r| {
                r.kind.is_protected()
                    && !(thematic_styles && r.kind == RegionKind::ThematicBreak)
                    && !(fence_styles && r.kind == RegionKind::Code)
                    && !(heading_styles && r.kind == RegionKind::Heading)
            })
            .map(|r| (r.kind, source.text()[r.span.clone()].to_owned()))
            .collect::<Vec<_>>()
    };
    before == after && protected(source, parsed) == protected(candidate, reparsed)
}

// Match upstream's built-in pattern after newline normalization, not the parser's
// metadata extension (which accepts a different set of closing delimiters).
static FRONT_MATTER: LazyLock<regex::Regex> = LazyLock::new(|| {
    // Upstream executes the translated pattern with RE2JS's ASCII whitespace,
    // not ECMAScript's Unicode whitespace (or Rust regex's Unicode \s).
    let space = r"[\t\n\x0c\r ]";
    let horizontal = r"[\t\x0c ]";
    regex::Regex::new(&format!(r"(?m)((^---{horizontal}*$[\s\S]+?^---{space}*)|(^\+\+\+{horizontal}*$[\s\S]+?^(\+\+\+|\.\.\.){space}*)|(^\{{{horizontal}*$[\s\S]+?^\}}{space}*))(\n|$)")).unwrap()
});

pub(crate) fn mdast(text: &str, options: &markdown::ParseOptions) -> Result<Node, String> {
    // A dependency panic must not unwind through the public formatting API.
    // Leave the host's panic hook intact rather than changing process-global state.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        markdown::to_mdast(text, options)
    }))
    .map_err(|_| "native parser panicked; input was not formatted".to_owned())?
    .map_err(|error| error.to_string())
}

pub(crate) fn parse(source: &Source) -> Result<ParsedDocument, String> {
    let mut parsed = parse_with_tables(source, MathMode::Formatting)?;
    math::protect(source, &mut parsed);
    Ok(parsed)
}

pub(crate) fn parse_gfm(source: &Source) -> Result<ParsedDocument, String> {
    parse_with_tables(source, MathMode::Off)
}

enum MathMode {
    Off,
    Formatting,
    Diagnostic,
}

fn parse_with_tables(source: &Source, mode: MathMode) -> Result<ParsedDocument, String> {
    let mut parsed = parse_with_math(source, mode)?;
    if !table_flow::candidates(source, &parsed).is_empty() {
        let recovered = parse_flow_diagnostics(source)?;
        for region in recovered
            .regions
            .into_iter()
            .filter(|region| region.kind == RegionKind::Table)
        {
            if !parsed
                .regions
                .iter()
                .any(|existing| existing.kind == RegionKind::Table && existing.span == region.span)
            {
                parsed.regions.push(Region {
                    span: region.span,
                    kind: RegionKind::Table,
                    parent: Some(0),
                });
            }
        }
    }
    Ok(parsed)
}

pub(crate) fn parse_flow_diagnostics(source: &Source) -> Result<ParsedDocument, String> {
    table_flow::recover(source, parse_with_math(source, MathMode::Diagnostic)?)
}

fn parse_with_math(source: &Source, mode: MathMode) -> Result<ParsedDocument, String> {
    let text = source.text();
    if !source.metadata_stable(text) {
        return Err("candidate changes configured front-matter recognition".into());
    }
    let bom = usize::from(text.starts_with('\u{feff}')) * 3;
    let mut normalized = String::new();
    let mut offsets = vec![bom];
    let mut chars = text[bom..].char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        let mut end = bom + index + ch.len_utf8();
        if ch == '\r' {
            if chars.peek().is_some_and(|(_, c)| *c == '\n') {
                chars.next();
                end += 1;
            }
            normalized.push('\n');
            offsets.push(end);
        } else {
            normalized.push(ch);
            for offset in (bom + index + 1)..=end {
                offsets.push(offset);
            }
        }
    }
    let front_end = if let Some(end) = source.front_matter_end() {
        if end < bom || !text.is_char_boundary(end) {
            return Err("invalid configured front-matter boundary".into());
        }
        end
    } else {
        FRONT_MATTER
            .find(&normalized)
            .filter(|m| m.start() == 0)
            .map_or(bom, |m| offsets[m.end()])
    };
    let mut options = markdown::ParseOptions::gfm();
    options.constructs.math_flow = !matches!(mode, MathMode::Off);
    options.constructs.math_text = matches!(mode, MathMode::Diagnostic);
    let root = mdast(&text[front_end..], &options)?;
    let mut parsed = ParsedDocument {
        tree: root.clone(),
        regions: vec![Region {
            span: 0..text.len(),
            kind: RegionKind::Root,
            parent: None,
        }],
    };
    if front_end > bom {
        parsed.regions.push(Region {
            span: bom..front_end,
            kind: RegionKind::FrontMatter,
            parent: Some(0),
        });
    }
    fn visit(node: &Node, base: usize, parent: usize, parsed: &mut ParsedDocument) {
        let kind = match node {
            Node::Root(_) => RegionKind::Root,
            Node::Paragraph(_) => RegionKind::Paragraph,
            Node::Text(_) => RegionKind::Text,
            Node::Blockquote(_) => RegionKind::Blockquote,
            Node::List(_) => RegionKind::List,
            Node::ListItem(_) => RegionKind::ListItem,
            Node::Heading(_) => RegionKind::Heading,
            Node::ThematicBreak(_) => RegionKind::ThematicBreak,
            Node::Break(_) => RegionKind::Break,
            Node::Link(_) | Node::LinkReference(_) => RegionKind::Link,
            Node::Image(_) | Node::ImageReference(_) => RegionKind::Image,
            Node::InlineCode(_) | Node::InlineMath(_) => RegionKind::InlineCode,
            Node::Table(_) => RegionKind::Table,
            Node::Code(_) | Node::Math(_) => RegionKind::Code,
            Node::Html(_) => RegionKind::Html,
            Node::Definition(_) => RegionKind::Definition,
            _ => RegionKind::Protected,
        };
        let current = if let Some(pos) = node.position() {
            let index = parsed.regions.len();
            parsed.regions.push(Region {
                span: (base + pos.start.offset)..(base + pos.end.offset),
                kind,
                parent: Some(parent),
            });
            index
        } else {
            parent
        };
        if let Some(children) = node.children() {
            for child in children {
                visit(child, base, current, parsed);
            }
        }
    }
    visit(&root, front_end, 0, &mut parsed);
    if text.contains(['\u{2028}', '\u{2029}']) {
        parsed.regions.push(Region {
            span: 0..text.len(),
            kind: RegionKind::Protected,
            parent: Some(0),
        });
    }
    Ok(parsed)
}
