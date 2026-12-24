# DOC-01: Format prose around dollar-delimited math

The approved formatting policy lets mdfmt wrap prices and shell variables
while preserving math and continuing to format unrelated content. Keep
markdownlint diagnostics independent. The formatter does not interpret TeX,
add escapes, change delimiters, or introduce a configuration option.

## Approaches

- Keep the document-wide guard: even `Costs $5` disables unrelated repairs.
- Use the upstream parser for everything: the pinned
  [markdownlint parser](https://github.com/DavidAnson/markdownlint/blob/b67636d47f335cf124990faae4a72c5e9fadd613/lib/micromark-parse.mjs#L73)
  enables micromark math with defaults. A probe with markdownlint 0.42.0
  paired `$20 to $` in `$20 to $30` and `$5 for $` in `Pay $5 for $x + y$`.
  This would expose the actual formula to wrapping.
- Chosen: use Markdown block boundaries and local inline protection, with
  whitespace and word boundary checks inspired by Pandoc and VS Code.
  The user accepted the divergence for formatting. Retain the existing
  diagnostic interpretation, including its treatment of paired prices.

## Boundaries

Use the native parser's math flow rules for fences: at least two dollars
at a valid block start, optional metadata without dollars, and a closing
run at least as long followed only by horizontal whitespace. An unclosed
block ends with its container or the document. Preserve the whole block,
including blank lines and apparent Markdown or code inside. A same-line
`$$x + y$$` is protected inline.

Within each paragraph or heading, an odd number of consecutive backslashes
escapes a dollar.
Ignore dollars owned by literal code, links, images, HTML comments and
other opaque Markdown. Respect the existing protection of tables and
metadata. Match complete dollar runs of equal length. For a single `$`:

- Open at a boundary, whitespace or punctuation on the outside, with
  non-whitespace on the inside. Close with the mirror conditions.
- Reconsider a rejected closer as an opener. `$10`, `\$5`, `$HOME and
  $PATH` and `$20 to $30` can wrap normally. In `Pay $5 for $x + y$`
  only `$x + y$` is indivisible. `$2 + 2 = 4$` is also math.
- Preserve ambiguous pairs such as `$ x + y $` locally when compatible
  with upstream syntax. Give clear formulas precedence over ambiguous
  pairs. Leave unmatched single dollars as text.

Consider adjacent unescaped single markers in the same paragraph or heading.
Prefer clear pairs, then pairs padded on both sides, then
remaining plausible matches, leftmost first within each class. Give
lowest priority to closing just after an opening bracket or between
punctuation and a TeX command: `Pay $5 for ($\alpha + β$)` must leave the
second marker free to open the expression. Thus
`Pay $5 for $ x + y $` protects the padded expression. Protect intraword
`a$x + y$b` and `$x + y$2` conservatively. Two prefix uses such as
`US$20 to US$30` or `$HOME and $PATH` remain text when the second marker
starts another amount or variable. A closing bracket before a suffix,
as in `$f(x + y)$2`, does not imply a second prefix. Treat longer matching
runs as opaque.

Preserve inline spans byte-for-byte, allowing wrapping on either side.
Keep the existing paragraph exclusion for multiline protected spans.
Do not let these checks bypass directives, rule permissions, or other
independent restrictions. Keep MD026's authorized heading edits.

## Safety and verification

Protect math from specialized rule edits as well as ordinary whitespace
edits. Only real supported code fences may reach external tools. Reparse
proposed changes to preserve math boundaries and original bytes, including
when a wrap would expose a block opener. Keep the existing batch policy.
The builder chooses the internal range representation and indexing; avoid
repeated scans of the document per dollar. Test second-pass stability,
unaffected neighbors, directives, escapes, ambiguous and mixed inputs,
container boundaries, and diagnostics with fixes disabled.
