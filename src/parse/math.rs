use super::{ParsedDocument, Region, RegionKind};
use crate::Source;
use std::{collections::HashMap, ops::Range};

pub(super) fn protect(source: &Source, parsed: &mut ParsedDocument) {
    let text = source.text();
    if !text.contains('$') {
        return;
    }
    let mut extra = vec![];
    let mut regions = parsed.regions.iter().enumerate().peekable();
    while let Some((parent, block)) = regions.next() {
        if !matches!(block.kind, RegionKind::Paragraph | RegionKind::Heading)
            || !text[block.span.clone()].contains('$')
        {
            continue;
        }
        let mut opaque = vec![];
        while let Some((_, child)) = regions.next_if(|(_, r)| r.span.start < block.span.end) {
            if matches!(
                child.kind,
                RegionKind::InlineCode | RegionKind::Html | RegionKind::Link | RegionKind::Image
            ) {
                opaque.push(child.span.clone());
            }
        }
        for span in matches_in(text, &block.span, &opaque) {
            extra.push(Region {
                span,
                kind: RegionKind::InlineCode,
                parent: Some(parent),
            });
        }
    }
    parsed.regions.extend(extra);
}

fn matches_in(text: &str, block: &Range<usize>, mut opaque: &[Range<usize>]) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut runs = Vec::new();
    let mut cursor = block.start;
    while cursor < block.end {
        if let Some(span) = opaque.first().filter(|s| s.start <= cursor) {
            cursor = cursor.max(span.end);
            opaque = &opaque[1..];
        } else if bytes[cursor] == b'\\' {
            cursor += 2;
        } else if bytes[cursor] == b'$' {
            let start = cursor;
            while cursor < block.end && bytes[cursor] == b'$' {
                cursor += 1;
            }
            runs.push(start..cursor);
        } else {
            cursor += 1;
        }
    }

    // Resolve longer fences first so an interior dollar cannot steal a later closer.
    let mut next = HashMap::new();
    let mut ends = vec![None; runs.len()];
    for (i, run) in runs.iter().enumerate().rev() {
        if run.len() > 1 {
            ends[i] = next.insert(run.len(), i);
        }
    }
    let mut spans = Vec::new();
    let mut singles = Vec::new();
    let mut i = 0;
    while i < runs.len() {
        if let Some(end) = ends[i] {
            spans.push(runs[i].start..runs[end].end);
            i = end;
        } else if runs[i].len() == 1 {
            singles.push(runs[i].start);
        }
        i += 1;
    }

    // Rank adjacent pairs before consuming either marker: in `Pay $5 for $x$`
    // the middle dollar must remain available to open the formula.
    let mut used = vec![false; singles.len()];
    for priority in [
        Pair::Tight,
        Pair::Padded,
        Pair::Ambiguous,
        Pair::LikelyOpener,
    ] {
        for (i, pair) in singles.windows(2).enumerate() {
            let (left, right) = (pair[0], pair[1]);
            if !used[i] && !used[i + 1] && rank(text, block, left, right) == Some(priority) {
                spans.push(left..right + 1);
                used[i] = true;
                used[i + 1] = true;
            }
        }
    }
    spans.sort_unstable_by_key(|s| s.start);
    spans
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Pair {
    Tight,
    Padded,
    Ambiguous,
    LikelyOpener,
}

fn rank(text: &str, block: &Range<usize>, left: usize, right: usize) -> Option<Pair> {
    let outside = |c: char| !c.is_alphanumeric() && c != '_';
    let inner = &text[left + 1..right];
    let before = text[block.start..left].chars().next_back();
    let after = text[right + 1..block.end].chars().next();
    let leading = inner.starts_with(char::is_whitespace);
    let trailing = inner.ends_with(char::is_whitespace);
    // In `Pay $5 for ($\alpha$)`, the opening parenthesis belongs to the
    // next expression even though both sides of the dollar are punctuation.
    let tex_command = text[right + 1..block.end]
        .strip_prefix('\\')
        .is_some_and(|s| s.starts_with(|c: char| c.is_ascii_alphabetic()));
    if inner.ends_with(['(', '[', '{']) || (inner.ends_with(outside) && tex_command) {
        Some(Pair::LikelyOpener)
    } else if !leading && !trailing && before.is_none_or(outside) && after.is_none_or(outside) {
        Some(Pair::Tight)
    } else if leading && trailing {
        Some(Pair::Padded)
    } else {
        let prefix = |c| !outside(c) || c == '{';
        let currency = inner.starts_with(|c: char| c.is_ascii_digit())
            && after.is_some_and(|c| c.is_ascii_digit())
            && (inner.ends_with(['-', '–', '—'])
                || (before.is_some_and(|c| c.is_ascii_uppercase())
                    && inner.ends_with(|c: char| c.is_ascii_uppercase())));
        let repeated = inner.starts_with(prefix) && after.is_some_and(prefix) && trailing;
        (!currency && !repeated).then_some(Pair::Ambiguous)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Source,
        parse::{RegionKind, parse},
    };

    fn spans(input: &str) -> Vec<&str> {
        let source = Source::new(input.into());
        parse(&source)
            .unwrap()
            .regions
            .into_iter()
            .filter(|r| r.kind == RegionKind::InlineCode)
            .map(|r| &input[r.span])
            .filter(|s| s.starts_with('$'))
            .collect()
    }

    #[test]
    fn inline_dollars() {
        assert_eq!(spans("Pay $5 for $x + y$"), ["$x + y$"]);
        assert_eq!(spans("Pay $5 for $ x + y $"), ["$ x + y $"]);
        assert_eq!(spans(r#"Pay $5 for "$\alpha + β$""#), [r"$\alpha + β$"]);
        assert_eq!(spans("Pay $5 for ($f(x + y)$2)"), ["$f(x + y)$"]);
        assert_eq!(spans("$a + b$\\\nthen $5"), ["$a + b$"]);
        assert_eq!(spans("a$x + y$b and $x + y$2"), ["$x + y$", "$x + y$"]);
        assert_eq!(spans("($2 + 2 = 4$), $z$."), ["$2 + 2 = 4$", "$z$"]);
        assert_eq!(spans("a $$x $ y$$ b $a$$b$"), ["$$x $ y$$", "$a$$b$"]);
        assert_eq!(spans("a $x +\ny$ b"), ["$x +\ny$"]);
        assert!(spans("a $x\n\ny$ b").is_empty());
    }

    #[test]
    fn literal_dollars() {
        assert_eq!(spans(r"é \$5 and \\$x + y$"), ["$x + y$"]);
        assert_eq!(spans(r"$x\$y + z$"), [r"$x\$y + z$"]);
        assert!(spans("US$20 to US$30 and $HOME or $PATH").is_empty());
        assert!(spans("AU$20 to AU$30").is_empty());
        assert!(spans("$20–$30").is_empty());
        assert!(spans("Set ${HOME} and ${PATH}").is_empty());
        assert!(spans("Pay $20 for `echo $HOME`").is_empty());
        assert!(spans("Pay $20 [now](a$b) <!-- $ -->").is_empty());
        assert_eq!(spans("`$x$` $`y`$"), ["$`y`$"]);
    }
}
