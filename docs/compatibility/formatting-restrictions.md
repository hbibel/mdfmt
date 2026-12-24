# Formatting restrictions and review backlog

Use this inventory to explain why mdfmt left something unchanged and to review
one restriction at a time. The 75 entries describe overlapping checks, not 75
independent bugs or a fixed number of sessions.

Baseline: `bcc26ad9cf8b4220e80c2329e3c175a56e58e52c` (2026-12-22). This is a
source review. Examples illustrate the checks; links to tests and compatibility
reports identify existing evidence. No new runtime comparisons were made for
this inventory. The [roadmap](../superpowers/specs/2026-10-21-mdfmt-design.md)
records approved requirements; the [baseline](baseline.md) identifies the pinned
upstream sources. An unreviewed entry does not reopen an approved requirement.

## Starting a session

> Read `docs/compatibility/formatting-restrictions.md`. Resume the item under
> discussion, or take the next unreviewed ID. Check the current implementation
> and existing tests. Show me a case the restriction protects and any ordinary
> input it also blocks. Discuss whether to retain, relax, remove or defer it.
> Record the decision, reasons and next step under that ID.

Suggested next reviews: DOC-02, DOC-03, SAFE-03, DOC-06/07,
DOC-08/09, PAR-03–06, then DOC-04/05. These can affect unrelated content.
Continue through the remaining entries in document order. Group related checks
when useful, but record a result for each ID.

- Keep IDs stable. Change the status in parentheses in place: `Unreviewed`,
  `Under discussion`, `Retain`, `Relax`, `Remove`, `Deferred` or
  `Implemented and verified`.
- Append a dated note beneath the entry. Keep the baseline description and
  distinguish the user's decision from a proposal. For a deferral, record what
  would justify reopening it. For an unfinished review, leave the next question.
- Link the design, plan, commit and verification evidence as they become
  available. For a change, cover the original hazard, unaffected neighboring
  content, effective directives and second-pass idempotence. Keep the decision
  visible after updating the status to `Implemented and verified`.

```text
  - YYYY-MM-DD — Decision and rationale:
    Evidence / counterexample:
    Related IDs, design, plan and verification:
    Next step or open question:
```

## Document-wide checks (9)

[Parser checks](../../src/parse.rs#L220-L388) distinguish two scopes:

- DOC-02–03 (also DOC-01 at baseline) stop 20 fixes across the document and prevent
  [external code formatting](../../src/code_formatters/fences.rs#L60-L67).
  They affect MD003, MD004, MD005, MD007, MD009, MD010, MD012, MD013, MD022,
  MD023, MD027, MD029, MD030, MD031, MD032, MD035, MD048, MD049, MD050 and
  MD058. MD019, MD021, MD026, MD047 and MD051 can still apply.
- DOC-06–09 stop all rule edits and external formatting. The
  [pipeline](../../src/pipeline.rs#L112-L141) and the other
  [formatting stages](../../src/lib.rs#L300-L479) check for uncertain list or
  quote boundaries. A diagnostic-only reparse cannot authorize a repair.

DOC-04/05 use a separate protection mechanism. In all three cases, enabled
rules can still report findings. See the [parser evidence](parser-evaluation.md)
and [reflow regressions](../../tests/reflow.rs#L255-L382).

- DOC-01 (Implemented and verified) — Dollar signs now trigger
  [local math protection](parser-evaluation.md#dollar-delimited-math-and-remaining-document-guards).
  At baseline, the formatter could not validate math boundaries. A single
  `$` anywhere in a paragraph blocked wrapping throughout the document,
  even in `$10`, `\$5`, `$HOME` or inline code. Fenced code bodies were
  outside the paragraph scan. See PAR-04 and PRO-03.
  - 2026-12-24 — Relax. The user accepted a formatting divergence because
    upstream pairs the dollar signs in `$20 to $30`, and in `Pay $5 for $x + y$`
    it pairs the price with the formula opener. Keep diagnostics independent.
    Preserve math locally, including unclosed display blocks through their
    container end. Other document guards and SAFE-03 still apply.
    [Design](../superpowers/specs/2026-12-24-dollar-math-design.md),
    [plan](../superpowers/plans/2026-12-24-dollar-math.md),
    commits `aaab4d3`, `b205020` and `8403fb4`.
    Native regression coverage: [reflow and directives](../../tests/reflow.rs),
    [blank lines](../../tests/md012.rs), [EOF](../../tests/md047.rs),
    [tabs](../../tests/md010.rs), [fence styles](../../tests/md048.rs)
    and [external formatting](../../tests/code_formatters.rs).
    All 596 native tests passed on Linux, along with the pinned reflow,
    MD010, MD012, MD013, MD047 and MD048 suites. A separate [MD048 probe](md048.md)
    identified an existing diagnostic difference inside display math.
    Next review: DOC-02.
- DOC-02 (Unreviewed) — Colon immediately followed by an ASCII letter anywhere
  in a paragraph's raw source. This catches extension directives such as
  `:::note`, but also `docker:latest`, `:smile:` and `mailto:hello@example.org`
  inside a link. `Note: text` and `https://example.org` do not match that
  pair. This is separate from markdownlint directives (CFG-03–06).
- DOC-03 (Unreviewed) — Any parsed HTML region whose source does not start
  with `<!--`. Whitespace can matter inside `<pre>` or styled elements, but
  even `<br>` or `<kbd>Enter</kbd>` blocks unrelated fixes. An HTML-looking
  string inside code is not itself an HTML node. See PRO-08.
- DOC-04 (Unreviewed) — U+2028 LINE SEPARATOR anywhere adds a
  [protected region over the entire source](../../src/parse.rs#L632-L638).
  JavaScript and native multiline matching can disagree about line starts.
  Even a separator inside a literal can prevent ordinary reflow elsewhere.
- DOC-05 (Unreviewed) — U+2029 PARAGRAPH SEPARATOR triggers the same guard
  for the same line-boundary ambiguity. For both DOC-04 and DOC-05, exact
  protected-source checks reject changed text, but
  [explicitly authorized edits](../../src/edit.rs#L277-L308) can bypass
  generic protection. Check each affected rule before assuming a total freeze.
- DOC-06 (Unreviewed) — Tabs in structural list prefixes, including indentation
  and marker padding such as `-\titem`. The parsers can disagree on whether a
  line is a list item or literal code. Even an unrelated heading is left alone.
  See [MD004 regressions](../../tests/md004.rs#L189-L238) and PAR-01.
- DOC-07 (Unreviewed) — Tabs in blockquote prefixes, including after `>` and
  on later quoted lines. A prefix like `>\ttext` can change the interpretation
  of nested lists or code. See [MD027 regressions](../../tests/md027.rs#L151).
- DOC-08 (Unreviewed) — A native list starts where the previous paragraph or
  indented code still constrains interruption. For example, in
  `9.\ntext\n2. item`, upstream treats `2. item` as prose. The ambiguity can
  cross newly opened quotes or list containers. A blank gap resets the check.
  See [MD029 regressions](../../tests/md029.rs#L298-L340) and DOC-09.
- DOC-09 (Unreviewed) — At a DOC-08 boundary, the ordered digits must be
  exactly `1`, and the first item must have content, even for an unordered
  list. `01. item`, `2. item` and empty markers can otherwise create a false
  list. This does not ban ordinary lists starting at other numbers.
  See [MD030 interruption evidence](md030.md) and RULE-11.

## Paragraph reflow checks (11)

These checks skip an entire MD013 paragraph. A paragraph can contain several
physical lines in a list or quote. See [layout eligibility](../../src/reflow/layout.rs#L25-L81),
[reflow permissions](../../src/reflow.rs#L12-L59) and
[MD013 evidence](md013.md). A later rejection of all proposed wraps is SAFE-03.

- PAR-01 (Unreviewed) — A tab remains anywhere in the paragraph after earlier
  fixes. Even `alpha\tbeta` prevents wrapping because tab width and indentation
  are context-dependent. See RULE-05 and DOC-06/07.
- PAR-02 (Unreviewed) — The paragraph overlaps a table range, including a
  [recovered table](../../src/parse.rs#L510-L533). Wrapping could split a row
  that the ordinary parse classified as prose. See PRO-02.
- PAR-03 (Unreviewed) — A link or reference link spans lines, for example
  `[multi\nline](url)`. Repacking the paragraph could change link source or
  continuation prefixes. Even text before and after the link stays put.
- PAR-04 (Unreviewed) — Inline code or math crosses a line ending. The source
  line break and indentation belong to the literal, even if it renders on one
  line. Compare single-line spans in PRO-04.
- PAR-05 (Unreviewed) — An image, emphasis, strong, strikethrough or other
  protected inline region spans lines. Delimiters and embedded prefixes
  cannot be treated as plain text gaps. Hard breaks are exempt (PRO-10).
- PAR-06 (Unreviewed) — A multiline HTML comment inside a paragraph triggers
  the same multiline check. Joining through it could move hidden content or a
  directive. An ordinary standalone comment does not trigger DOC-03.
- PAR-07 (Unreviewed) — MD013 is disabled on any covered line. Joining enabled
  text with a disabled continuation would move text across the permission
  boundary. See CFG-02–06.
- PAR-08 (Unreviewed) — The paragraph touches or overlaps a recognized
  markdownlint directive, even one targeting a different rule. The
  [range check](../../src/config/directives.rs#L217-L244) protects the
  directive itself and its position.
- PAR-09 (Unreviewed) — An effective line-only override disables MD009, MD027
  or MD047 on a covered line. Reflow could move trailing spaces, quote spacing
  or the file ending to a line with different permissions. See CFG-05/06.
- PAR-10 (Unreviewed) — MD012 is active on a line consisting entirely of
  [JavaScript whitespace](../../src/config/mod.rs#L24-L28) within a paragraph.
  A line of non-breaking spaces can be content to GFM but blank to MD012.
  Joining it can change which blank-line edits succeed. See RULE-06.
- PAR-11 (Unreviewed) — The reflow code skips a zero width because there is
  no usable packing target. This is defensive: the
  [configuration schema](../../src/config/option-schema.json#L11) requires
  `line_length` of at least 1. Zero is not a supported way to disable MD013.

## Protected regions and break opportunities (12)

These entries describe what ordinary text edits and reflow leave intact.
Dedicated rules can have narrower permission. See the
[parser mapping](../../src/parse.rs#L594-L631), [edit boundaries](../../src/edit.rs#L48-L108)
and [layout gaps](../../src/reflow/layout.rs#L76-L132). An indivisible token
can exceed the width; ordinary text around it can still wrap.

- PRO-01 (Unreviewed) — Recognized front matter is metadata, not Markdown
  prose. Preserve its exact prefix, including matched whitespace. Defaults
  recognize `---`…`---`, `+++`…`+++` or `...`, and `{`…`}` at the start.
  A [custom pattern](front-matter.md) replaces default recognition. See SAFE-04.
- PRO-02 (Unreviewed) — Preserve table rows, cells, delimiters and alignment
  bytes. Reflow or padding changes can alter column structure. Blank lines
  outside the table are a separate decision (PAR-02, RULE-17).
- PRO-03 (Unreviewed) — Fenced and indented code bodies retain literal content
  and indentation. The fence markers and optional body formatting have
  separate permissions (RULE-14, CODE-01–12). Display math stays literal,
  including apparent code fences inside it (DOC-01).
- PRO-04 (Unreviewed) — Inline code and math are indivisible. Spaces inside
  commands or formulas cannot be used to wrap the surrounding prose.
  Multiline spans also trigger PAR-04.
- PRO-05 (Unreviewed) — Keep inline and reference links and images whole.
  Preserve labels, destinations and titles; never convert inline links to
  references to satisfy width. See PAR-03 and the narrow RULE-16 exception.
- PRO-06 (Unreviewed) — Reference definitions are not paragraphs. Rewriting
  `[id]: /url "title"` can change resolution for distant uses. See the
  [reference diagnostics](reference-diagnostics.md).
- PRO-07 (Unreviewed) — Keep emphasis, strong and strikethrough units intact
  during reflow. Whitespace can change which delimiters pair. Only dedicated
  emphasis style edits can change those markers (RULE-15).
- PRO-08 (Unreviewed) — Preserve ordinary HTML comments as source, including
  hidden text. A single-line comment need not stop neighboring prose from
  wrapping. See PAR-06/08 for multiline comments and directives.
- PRO-09 (Unreviewed) — Headings and thematic breaks use block syntax.
  Wrapping `# Title` or changing `---` as prose can change the block type.
  See RULE-01, RULE-08/09 and RULE-12.
- PRO-10 (Unreviewed) — Two trailing spaces or a backslash can encode a hard
  break. Keep the marker and line ending, but wrap text on either side.
  See [hard-break cases](../../tests/reflow.rs#L236-L253).
- PRO-11 (Unreviewed) — Only ordinary spaces and soft line endings form prose
  gaps. A non-breaking space in `10 kg` keeps the units together. A long
  token with no eligible gap can remain a finding. See PAR-10.
- PRO-12 (Unreviewed) — Unclassified parser nodes map to `RegionKind::Protected`.
  Without a specific model, generic text edits could corrupt syntax. Check
  the node's ancestors too; a plain text child does not grant permission.

## Rule-specific restrictions (17)

These are conditional repairs. The [formatting pipeline](../../src/lib.rs#L180-L483)
has edit paths for 25 built-in rules. The other 28 only diagnose; see the
[rule inventory](rules.json). For individual MD rules, the matching
`tests/mdNNN.rs` contains regression cases. DOC-02–09 and CFG-01–06 can
prevent otherwise eligible repairs. DOC-01 protects math locally.

- RULE-01 (Unreviewed) — [MD003](../../src/md003.rs#L140-L229) skips multiline
  heading content, mismatched source, tabbed prefixes and line-count changes
  that affect overrides. Setext needs nonempty level 1/2 content and a prefix
  of spaces or `>` only. A new underline after a list marker can escape its
  container. See [heading style evidence](md003.md).
- RULE-02 (Unreviewed) — [MD004](../../src/md004.rs#L149) changes only the
  unordered marker. Changing `+` to `-` can merge adjacent lists or create a
  thematic break. A failed validation rejects the marker batch. See RULE-12.
- RULE-03 (Unreviewed) — [MD005/MD007](../../src/parse/list_indentation.rs#L196-L314)
  adjust only spaces before markers. Reject unclear ownership, excessive
  padding, structural changes and edits opposed by MD023, MD027 or MD030.
  MD005 defers unordered repairs to MD007 when a sibling enables it, avoiding
  competing indentation targets. See [list indentation](list-indentation.md).
- RULE-04 (Unreviewed) — [MD009](../../src/md009.rs#L149-L198) skips trailing
  whitespace on code, heading, table and metadata lines or inside protected
  spans. Removal can destroy hard breaks or literal spaces even where a
  diagnostic is enabled. See PRO-10.
- RULE-05 (Unreviewed) — [MD010](../../src/md010.rs#L160-L215) does not expand
  protected tabs. Overflow or replacement bytes above four times input size
  plus 1 MiB reject the expansion batch to bound allocation. See PAR-01.
- RULE-06 (Unreviewed) — [MD012](../../src/md012.rs#L80-L132) rejects a
  deletion batch if removing blanks changes structure or protected text.
  A blank can be the only separator between blocks. See PAR-10 and RULE-07.
- RULE-07 (Unreviewed) — [MD022/MD031/MD032](../../src/blank_lines.rs#L206-L313)
  withhold separators that change list tightness, code ownership, metadata
  or a line override's target. MD012 can cap plain blank lines. Exceeding
  4,096 lines, 1 MiB or the bounded fallback checks can withhold the stage.
  See [block separators](block-separators.md) and SAFE-07.
- RULE-08 (Unreviewed) — [MD023](../../src/md023.rs#L143) and
  [MD027](../../src/md027.rs#L237) preserve required indentation, quote
  separators and literal whitespace. Deleting a list continuation prefix
  can move a heading or code block outside its item. See RULE-03.
- RULE-09 (Unreviewed) — [MD026](../../src/md026.rs#L47-L94) exempts recognized
  terminal entities and emoji shortcodes: `&amp;` and `:smile:` need their
  punctuation. Otherwise apply the configured suffix removal when enabled
  and permitted. See [approved heading behavior](md026.md).
- RULE-10 (Unreviewed) — [MD029](../../src/md029.rs#L181-L214) never changes
  the first ordered marker, even when reported. Changing `9.` to `1.` alters
  the rendered start. Later digit changes must preserve list ownership.
- RULE-11 (Unreviewed) — [MD030](../../src/md030.rs#L49-L110) skips empty
  markers and targets above four spaces, which can introduce code. If MD013
  is active anywhere in the list and single/multiline padding differs, skip
  padding changes because wrapping can switch the applicable option.
- RULE-12 (Unreviewed) — [MD035](../../src/md035.rs#L69) requires at least
  three identical `*`, `-` or `_` markers with optional spaces/tabs. A
  replacement such as `---` can become a setext underline or metadata
  delimiter. See RULE-02 and SAFE-04.
- RULE-13 (Unreviewed) — [MD047](../../src/md047.rs#L89-L121) withholds an
  EOF newline at metadata, a table, a generic protected node or HTML other
  than a closed comment. Code and display math require a proven closing fence.
  The newline could become part of the protected content. See DOC-04/05.
- RULE-14 (Unreviewed) — [MD048](../../src/md048.rs#L119-L174) rejects
  backtick conversion when the info contains backticks, or any conversion
  that absorbs an adjacent info character. Both changed ends need permission;
  the code, language and container must survive reparsing. See PRO-03.
- RULE-15 (Unreviewed) — [MD049/MD050](../../src/emphasis_styles.rs#L168-L236)
  require matching parser ownership, both ends enabled for the same style,
  and stable delimiter pairing. Skip protected contexts, intraword underscore
  conversions and new MD026 violations. A failed batch above 16 pairs gets
  no pair-by-pair retry. See [emphasis evidence](emphasis-styles.md).
- RULE-16 (Unreviewed) — [MD051](../../src/md051.rs#L75-L194) only corrects
  case for a single-line native inline destination matching `#[A-Za-z0-9_-]+`
  with one unambiguous case-insensitive target. Skip encoded, ignored,
  protected, reference and DocFX tab destinations. Guessing can retarget a
  link. See [link fragments](link-fragments.md).
- RULE-17 (Unreviewed) — [MD058](../../src/md058.rs#L96-L162) skips table
  separators in list items, at uncertain boundaries or before a line with an
  effective override. Inserting a blank can change list structure or redirect
  `disable-next-line`. See PRO-02 and CFG-06.

## Batch and transaction safety (7)

A rejected rule batch can leave unrelated fixes from other stages intact.
A transaction rollback restores original Markdown. A processing error returns
no successful formatted result. See [formatting conflicts](formatting-conflicts.md)
and [interaction tests](../../tests/formatting_conflicts.rs).

- SAFE-01 (Unreviewed) — [Semantic comparison](../../src/parse.rs#L430-L471)
  rejects candidates whose reparse changes the expected Markdown tree.
  Ordinary reflow ignores positions and normalizes ASCII whitespace in text.
  A change in list nesting still fails. Some rules use specialized comparisons.
- SAFE-02 (Unreviewed) — The same comparison checks protected kinds and
  exact source in order. Equal rendered text does not justify changing link
  spelling or literal whitespace. Dedicated marker changes have narrow
  exceptions. See PRO-01–12 and DOC-04/05.
- SAFE-03 (Unreviewed) — [MD013 validates all wraps together](../../src/reflow.rs#L95-L109).
  At width 10, wrapping `alpha beta # heading` would create a heading.
  A failed application, reparse or comparison discards every wrap in that
  batch, including safe ones in other paragraphs. See
  [structural hazards](../../tests/reflow.rs#L267-L287) and SAFE-01/02.
- SAFE-04 (Unreviewed) — [Metadata stability](../../src/edit.rs#L289-L327)
  rejects edits inside the protected prefix and changes to recognition,
  including a new match where none existed. Otherwise a second run could
  treat prose as metadata. Some stages withhold the edit; the transaction
  can also fail. See [front-matter tests](../../tests/custom_front_matter.rs).
- SAFE-05 (Unreviewed) — [Range and conflict checks](../../src/edit.rs#L256-L315)
  reject invalid spans, overlaps and touching edits where one is an insertion.
  There is no unambiguous replacement order. A conflict outside candidate
  validation can become a processing error.
- SAFE-06 (Unreviewed) — A repeated source in the same formatting phase
  proves a cycle. The [Markdown transaction](../../src/lib.rs#L105-L178)
  rolls back all edits, diagnoses the original and reports `rule-conflict`.
  Known opposing proposals can instead be withheld locally (RULE-03/07).
- SAFE-07 (Unreviewed) — [History limits](../../src/stabilize.rs#L33-L63)
  allow 256 states per phase and 32 times input bytes plus 1 MiB per tracker.
  Exhaustion returns `WorkLimit` rather than partial output or a false cycle.
  Individual rule budgets can instead skip a batch (RULE-03/05/07/15).

## External code formatting (12)

The [optional code stage](../../src/code_formatters/mod.rs#L62-L155) runs
after ordinary Markdown formatting. DOC-02–03 and DOC-06–09 can prevent
selection altogether. Ineligible fences are generally skipped silently;
execution failures preserve the body and produce warnings. See the
[formatter contract](code-formatters.md) and [tests](../../tests/code_formatters.rs).

- CODE-01 (Unreviewed) — Require `--format-code` or the explicit process-I/O
  API with code formatting enabled. Ordinary formatting must not launch
  installed executables implicitly. Both fix controls apply (CFG-01).
- CODE-02 (Unreviewed) — [Fence selection](../../src/code_formatters/fences.rs#L60-L108)
  requires enabled MD013 with `code_blocks` not false. Respect the user's
  code-checking scope even for short code that a formatter could change.
- CODE-03 (Unreviewed) — The complete native fence must permit MD013 edits.
  A recognized directive inside a code string can block the whole body;
  reformatting only some lines could invalidate the program. See CFG-03–06.
- CODE-04 (Unreviewed) — Require an exact supported language label:
  `rust`/`rs`, `go`/`golang`, `python`/`py` or `json`. The
  [adapter registry](../../src/code_formatters/adapters.rs#L11-L19) does not
  guess from content or normalize case; `Rust` is not `rust`.
- CODE-05 (Unreviewed) — Skip extra info such as `rust ignore`. The adapter
  knows the language but does not interpret additional metadata. See CODE-02.
- CODE-06 (Unreviewed) — Skip indented code, unclosed or unverified fences,
  empty bodies, recovered-only blocks and mismatches with the parser's code
  value. [Extraction](../../src/code_formatters/fences.rs#L145-L206) must
  establish exactly which bytes belong to the program.
- CODE-07 (Unreviewed) — A missing or tabbed container prefix during extraction
  prevents restoring list or quote indentation reliably. Even a valid program
  could end up in the wrong Markdown block. See DOC-06/07 and CODE-06.
- CODE-08 (Unreviewed) — Subtract the restored UTF-16 prefix width from the
  effective code width. The [command builder](../../src/code_formatters/adapters.rs#L21-L31)
  rejects results outside 1–4096, even for gofmt. A narrow quoted block can
  leave zero usable columns. See PAR-11.
- CODE-09 (Unreviewed) — Bound work to 64 eligible bodies, 1 MiB input/output,
  64 KiB stderr, 5 seconds per invocation and 30 seconds per document.
  [Process cleanup limits](../../src/code_formatters/runner_unix.rs) can block
  further launches. These bounds prevent runaway subprocesses and allocation.
- CODE-10 (Unreviewed) — Unavailable tools, failed launches, nonzero exits,
  timeouts or failed cleanup cannot supply trusted replacement bytes.
  Preserve the body; independent successful bodies can still change. See
  [runner](../../src/code_formatters/runner.rs) and CODE-09.
- CODE-11 (Unreviewed) — Reject non-UTF-8, NUL-containing, empty or
  [unstable output](../../src/code_formatters/mod.rs#L157-L177) and output
  that [changes Markdown outside the selected code values](../../src/code_formatters/fences.rs#L208-L247).
  A newly introduced closing fence can expose code as prose. See SAFE-01.
- CODE-12 (Unreviewed) — On non-Unix platforms the
  [runner](../../src/code_formatters/runner.rs#L29-L39) skips execution with
  a warning because bounded nonblocking transport is unavailable.

## Configuration and selection (7)

These controls express user intent. See the [configuration contract](configuration.md),
[directive implementation](../../src/config/directives.rs#L92-L166) and
[ordering tests](../../tests/config_directives.rs). Unless `noInlineConfig`
disables scanning, recognized HTML markdownlint comments count even inside
code and front matter. An omitted rule list targets all rules for a toggle.

- CFG-01 (Unreviewed) — `fix: false` in resolved configuration or
  `FormatOptions` stops edits, including external formatting, while retaining
  enabled diagnostics. [Fix controls](../../src/pipeline.rs#L120-L127) are
  distinct from `--check`, which computes changes without writing them.
- CFG-02 (Unreviewed) — Effective disabled rules have no fixes or findings on
  affected lines. [Rule settings](../../src/config/rules.rs) include defaults,
  IDs, aliases, tags and `enabled`. `markdownlint-configure-file` merges
  settings for the whole file before the other directive passes.
- CFG-03 (Unreviewed) — `markdownlint-disable` affects the directive line
  onward until changed by `enable` or `restore`. `capture` saves the enabled
  set and `restore` reinstates it. Respect scoped exceptions across paragraphs.
- CFG-04 (Unreviewed) — `markdownlint-disable-file` and `enable-file` set the
  starting permissions for the entire file, even for earlier lines. Scoped
  directives can change that initial state. See CFG-03.
- CFG-05 (Unreviewed) — `markdownlint-disable-line` protects the current
  physical line for the selected rules. An edit spanning other lines needs
  permission throughout. See PAR-07–09.
- CFG-06 (Unreviewed) — `markdownlint-disable-next-line` protects the next
  physical line. Line-changing fixes can be withheld even for another rule
  to avoid shifting the target. See PAR-09 and RULE-01/07/17.
- CFG-07 (Unreviewed) — [File selection](../../src/config/select.rs#L430)
  applies exclusions, ignore settings and applicable Git ignore filters before
  formatting. An excluded path never reaches the formatter. Literal paths and
  glob expansion have different filters; see [selection tests](../../tests/config_selection.rs).
