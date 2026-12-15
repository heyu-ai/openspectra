# Changelog

All notable changes to this project will be documented in this file.

This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Because
OpenSpectra reimplements the closed-source `spectra` CLI, deliberate
divergences from the v2.3.1 oracle are tracked here alongside user-visible
changes.

## [Unreleased]
### Added

- **Presets (OpenSpec 2.4.0), read side.** A project can link preset collections
  with `presets:` in its `config.yaml` (a local `path:` or a git `repo:` +
  `sha:`, cached under the per-user data folder). A change records `preset:`
  instead of `schema:`; `new change` takes `--preset` (default: the first linked
  preset; `--schema` means no preset), `status` shows `Preset:` and
  `instructions` merges the preset's `context` and `rules` ahead of the
  project's. The preset's schema outranks a same-named project schema.
  `validate` no longer warns about the `preset` key. Not yet: `operations` and
  `lifecycle` are accepted but ignored, and `preset add|update|extract` do not
  exist. See `docs/reverse-engineering/presets.md`.

## [0.16.0] - 2026-11-16
### Changed

- **`validate` follows OpenSpec 2.0.0 (owner ruling D1, #265).** The rule
  authority moves from OpenSpec 1.13.2 to 2.0.0, following the rule changes
  1.14.0–2.0.0 added except the deliberate divergences below and the items
  `docs/reverse-engineering/validate.md` lists as not ported. `validate` and
  `validate --format openspec` both get the new findings:
  - a requirement under an unrecognized `## ... Requirements` section
    (`## DEPRECATED Requirements`, `## Requirements`) is an ERROR, not a
    WARNING; a requirement inside an HTML comment is no longer reported as
    misplaced;
  - new WARNINGs: text in a delta that archive would not carry into the main
    spec; a `#### Scenario:` with no WHEN/GIVEN step or no THEN step (delta and
    main spec); an unknown top-level key in `.openspec.yaml`;
  - headings with an ATX closing run (`## Purpose ##`, `## ADDED Requirements ##`)
    read as their plain form, a line starting ```` ```npm test``` ```` no longer
    opens a code fence, and `###Requirement:` without a space is checked by
    the main-spec structure rules.

  Measured on three real projects, plain `validate` verdicts did not change
  and one more change fails `--strict` (see
  `docs/reverse-engineering/validate.md`, "Corpus impact").
- `validate --json --format openspec` exits 1 with an `unreadable_config` or
  `unparseable_config` status, without validating anything, when
  `<spec_dir>/config.yaml` cannot be read or is not valid YAML (OpenSpec 2.0.0,
  which reads `openspec/config.yaml`).
- **Deliberate divergences from OpenSpec 2.0.0 (#265):** `created_by`,
  `created_with`, `archived_by` and `archived_at`, which `spectra new change`
  and `archive` write, are not reported as unknown `.openspec.yaml` keys; and
  the default (oracle) format keeps validating when the config is broken, as
  the oracle 3.0.0 does; and the 500-character requirement limit keeps its
  1.13.2 behavior (INFO on main specs, nothing on ADDED), because with every
  OpenSpec 2.0.0 rule applied `--strict` failed 100 more items on three real
  projects, all of them involving that WARNING and 99 only because of it.

## [0.15.0] - 2026-11-14
### Changed

- **Deliberate divergence from OpenSpec 1.13.2 (D13, ADR-0002).**
  `validate` (both the scenario-loss ERROR and the archive-refusal check) and
  `archive` now share one scenario matcher for `## MODIFIED Requirements`.
  A scenario keeps its identity when its title changes but its slug
  (`#### Scenario: <slug> -- <title>`) stays the same, if that slug occurs
  once on each side. A scenario without a slug also keeps its identity when
  the MODIFIED block adds a slug and keeps the same title.
- A MODIFIED block can drop a scenario on purpose with a
  `<!-- removed-scenario: <slug or full name> -->` line. The marker excuses
  only the scenario it names. A marker that matches no dropped scenario is
  reported as INFO, so `--strict` does not fail on it. `archive` removes the
  marker lines before it writes the main spec.
- Messages for scenario loss keep their existing wording.


## [0.14.6] - 2026-11-11
### Fixed

- `archive` now preserves trailing `#` characters in requirement names that
  are not preceded by whitespace (e.g. `Support C#`), aligning with CommonMark
  and preventing false-positive duplicate collisions (#188).
- `archive` delta parsing now accepts bullet-formatted REMOVED requirements
  (`- ### Requirement:`, `* ### Requirement:`, `+ ### Requirement:`, and
  backticked variants) and `+` bullet RENAMED pairs (#188).
- `archive` delta parsing now emits warnings when requirements appear outside
  delta sections (such as under `## Notes` or before the first section)
  instead of silently discarding them (#188, #262).
- Documented in `update.md` that oracle 3.0.0 deletes unowned files under
  `.claude/commands/spectra/`, while OpenSpectra intentionally leaves them
  untouched (#188, #189 D5).
- `new change` now emits the oracle 3.0.0 error messages for invalid
  non-kebab-case names (`Invalid change name '<name>'. Must be kebab-case
  (e.g., 'add-feature').`) and `YYYY-MM-DD-` date-prefixed names (`Invalid
  change name '<name>'. The YYYY-MM-DD- date prefix is reserved for archived
  changes. Use '<rest>' instead.`) (#108).
- On macOS, user-level schema resolution (`user_schemas_dir`) now always reads
  `$HOME/Library/Application Support/openspec/schemas` and ignores
  `XDG_DATA_HOME`, matching oracle 3.0.0 and `global_config` (#232).
- `archive` now emits a warning on stderr when `.spectra/touched/<name>.json`
  exists but cannot be read or parsed as JSON, instead of silently swallowing
  the error; `trace migrate` now records per-capability read/UTF-8 errors
  without aborting the rest of the migration batch; and `archive.md` /
  `openspec-compat.md` document the requirement-rename reuse limitation and
  v3.0.0 `RENAMED` probe findings (#179).

## [0.14.5] - 2026-11-10
### Fixed

- `spectra drift` now extracts FilePath anchors with full modern TS/JS
  extensions (`.tsx`, `.jsx`, `.js`, `.mts`, `.cts`) and a word-boundary check,
  preventing paths like `story-lab/src/App.tsx` from being truncated into
  phantom `.ts` anchors that trigger false-positive Broken reports
  (#243 Shape B).

## [0.14.4] - 2026-11-10

### Fixed

- Isolated `fsutil::tests::read_umask_reports_the_mask_actually_in_effect_and_restores_it`
  in a single-test subprocess so its transient `0o777` / `0o057` `umask`
  windows cannot leak into sibling unit-test threads creating files in parallel
  (#217).

## [0.14.3] - 2026-11-10

### Changed

- Updated CLI `--help` descriptions (`archive`, `init`, `schemas`, `templates`,
  `status`, `instructions`, `validate`, `list`, `show`, `park`, `unpark`,
  `task`, `schema`, `new change`, `trace migrate`, and `completion`),
  `README.md` command surface / `archive` flags / `drift` Tasks collision
  status / release tag examples, and `CHANGELOG.md` release comparison links.

### Fixed

- `instructions apply --json` (including `--compact`) now omits the
  `instruction` key when a custom schema has no `apply.instruction` (or no
  `apply` section), matching the v3.0.0 oracle's raw JSON bytes instead of
  serializing `"instruction": null` (#225).

## [0.14.2] - 2026-11-03

### Added

- Phase 1 deterministic workflow checking and capture tools under `scripts/`
  (`scripts/verify-capture.py`, `scripts/workflow-check.py`, and
  `scripts/test_workflow_tools.py`), together with
  `docs/adr/0001-openspectra-quality-workflow-upgrade.md` and the 148-trial
  empirical evaluation report in `docs/research/skill-evaluation-2026-11.md`.
  `verify-capture.py` records command execution receipts (`stdout.txt`,
  `stderr.txt`, `result.json` with SHA-256 digests) under
  `$VERIFY_PROJECT_ROOT/.scratch/captures/` without shell interpolation or
  symlink traversal; `workflow-check.py` provides `propose` (`.openspec.yaml`
  `schema` preservation, `no-spec` vs `spec-driven` delta checks, and direct
  binary `--` separator guards) and `apply` (behavioral RED-to-GREEN transcript
  verification and nonexistent CLI subcommand guards).

### Fixed

- `validate --json --format openspec` now validates missing explicitly typed
  items into OpenSpec 1.13.2 finding envelopes instead of writing a not-found
  error to stderr (#227). Typed identifiers are checked before path lookup;
  existing drive-prefix/colon refusal is retained.
- `validate --archived` uses OpenSpec checkbox counts, including ordered
  lists, padded/empty markers, blank descriptions, and fenced examples.
  Findings include the singular/plural task count and completed/total ratio;
  hidden archive directories are excluded. Its OpenSpec report keeps UTF-16
  item order, distinct from active-item collation. Other commands' task
  parsing is unchanged.
- Active-item ordering in OpenSpec validation reports uses ICU4X 2.1.1
  (CLDR 48), including non-ASCII and canonically equivalent text. Per owner
  ruling #227, the comparison baseline is fixed en-US, regardless of
  `LANG`/`LC_ALL`; this deliberately does not follow OpenSpec's host-locale
  variability. The capture tool pins the same locale, and the generated
  envelope replay runs under a different host locale to guard that boundary.

## [0.14.1] - 2026-10-11

### Fixed

- `show` now rejects absolute spec paths and any `..` path component,
  including `a/../b`, in both default lookup and `--item-type spec` (#235).
  Nested IDs such as `a/b` remain supported. This is an owner-approved
  security divergence from oracle 3.0.0, which accepts those paths;
  it is a lexical input restriction, not a symlink sandbox. The old
  `spec::load` comment no longer incorrectly claims to guard `show`.

- `archive` no longer mistakes an emptied first `## Requirements` section
  for an empty capability when other sections still contain requirements
  (#184). It now archives the change and preserves those requirements and
  their trace history, matching the probed oracle 3.0.0 behavior. `validate`
  shares this check and no longer reports the false retirement error;
  independent structural archive-simulation findings remain. Delta
  application still targets only the first section; the explicit-retirement
  and `--no-validate` rules for genuinely empty capabilities are unchanged.

## [0.14.0] - 2026-09-30

### Added

- The rest of the v3.0.0 command surface (W12). Acceptance A1 now has no
  missing command or flag except `feedback`, which is intentionally not
  ported (owner ruling W12-1: the oracle's version submits nothing and only
  points at the Spectra.app issue tracker; no skill or template calls it), so
  `spectra feedback` is an unrecognized subcommand:
  - `spectra decisions [KEYWORD] [--json]` lists the `### ` decisions under
    `## Decisions` in every active and archived change's `design.md`, resolves
    `**Supersedes**: <change> / <heading>` (marking the replaced decision, or
    reporting an unresolvable reference) and filters by a case-insensitive
    keyword. Archived changes are listed by directory name, where the oracle
    uses raw `readdir` order (deliberate divergence). See
    `docs/reverse-engineering/decisions.md`.
  - `spectra demo` creates a sample change with a random
    `spx-<adjective>-<pokemon>` name and one of the oracle's eight themes; the
    theme files are byte-exact captures kept in `assets/demo/` and verified by
    the new `scripts/capture-demo.py`.
  - `show --item-type change|spec` restricts the lookup to one kind (so a spec
    that shares a change's name is reachable), with the oracle's
    `Unknown type` / `Change '…' not found.` / `Spec '…' not found.` errors.
    `--deltas-only` and `-r/--requirements` are accepted and, as in the oracle,
    change nothing.

- Built-in implementation switch (migration plan Phase 1, D6):
  `OPENSPECTRA_IMPL=oss|oracle|shadow` (else `.spectra/impl`, else
  `~/.config/openspectra/impl`, else `oss`) decides whether OpenSpectra or the
  reference `spectra` binary (`OPENSPECTRA_ORACLE_BIN`) runs a call. `shadow`
  returns the reference result and logs read-only differences to
  `~/.local/state/openspectra/shadow.jsonl`; `oss` logs failures to
  `errors.jsonl`. New `spectra impl [--json]` shows the active mode, and
  `scripts/shadow-report.py` summarizes the logs.

- `drift --json` and `instructions apply --json` (including `--compact`) start
  with the v3.0.0 `dormancy` object (`status`, `reason`, `age_days`,
  `idle_days`: a change older than five days whose directory has no commit in
  three days is `triggered`), and `drift --json` adds `recommended_action`
  (`apply` / `ingest` / `archive --skip-specs` by severity).
- `instructions apply --json` tasks carry the v3.0.0 dependency fields:
  `number`, `prerequisites` (from `[after: …]` right after the number),
  `unresolved_prerequisites`, `cycle_member`, `mixed_format`; `parallel`
  switches to the dependency graph (ready tasks, at least two) whenever any
  task declares prerequisites, and the `[after: …]` block is removed from the
  description.

- `spectra scope` (v3.0.0, #165): the read-only implementation scope of the
  working tree or of one change (`--change`), optionally against an explicit
  pre-implementation base (`--base`). Reports each file's committed / staged /
  unstaged / untracked diffs with libgit2-format patches, the scope source
  (touched tracking, review base, or an approximation), limitations
  (binary / non-UTF-8 / submodule content, missing or invalid base,
  approximated attribution, pre-existing dirty paths), and a `snapshot_id`
  that `--check-snapshot` verifies later. Human output, JSON, error messages
  and their precedence match the oracle; the remaining libgit2-only edge cases
  (worktree rename detection, intent-to-add rendering, rename similarity near
  50%, abbrev collisions) are deliberate divergences per the D8 ruling to keep
  the git CLI — see `docs/reverse-engineering/scope.md` §10.

- `spectra instructions` accepts the v3.0.0 flags its own skill templates
  call: `--agent` renders an embedded skill for one of the six agents
  (placeholders, `/spectra:` invocation syntax, plan directory), `--compact`
  and `--summary` project the apply JSON, `--omit-context` drops `context`
  from artifact JSON while keeping the new `contextRef`, and `--type
  bug-fix|refactor` selects a proposal template variant. Validation errors and
  their order match the oracle.
- Artifact JSON includes `contextRef` (`fnv1a64:<hex>:<bytes>` of the trimmed
  context) whenever `context` is present, as v3.0.0 does.
- `task start <id>` and `task done --file <path>` (repeatable), the v3.0.0
  per-task touched tracking: `task start` captures a git fingerprint baseline
  in `.spectra/task-baselines/<change>/<id>.json` (and, on first use, a
  `review_base` in the tracking file); `task done` records the paths changed
  since that baseline, or the `--file` paths (#190).
- The v3.0.0 built-in `no-spec` schema (proposal → design/tasks, design
  optional), captured by the new `scripts/capture-schemas.py`. `schemas`
  lists it after `spec-driven`, and every command resolves it.
- `new change --schema`, `--agent` (written as `created_with`), and
  `--description` (accepted and, as in the oracle, not stored). Like the
  oracle, neither `--schema` nor `--agent` is validated.
- `archive --preview` (read-only, no confirmation prompt) and `archive
  --json`, with the v3.0.0 human and single-line JSON shapes. Execution JSON
  reports `snapshot_created: false`, because OpenSpectra has no unarchive
  snapshot (#111); preview and archive list capabilities by name where the
  oracle uses filesystem order.
- Five embedded skills the enumeration had missed: `test-scope`,
  `commit-archive`, `ingest-plan-mapping`, `ingest-context-mapping`, and
  `verify-spec-coverage` (20 in total).

### Changed

- `status --change <name> --json` keeps two fields the v3.0.0 oracle does not
  emit, `isPlanningComplete` and `artifacts[].requires`; this additive
  extension (`docs/reverse-engineering/artifact-workflow.md`) is now recorded
  as a deliberate divergence (owner ruling, 2026-09-28). No existing field
  differs, and `parity-known.tsv` already lists both as `oss-only`.
- `analyze` follows v3.0.0 (W10; every rule pinned by
  `docs/reverse-engineering/golden/analyze-3.0.0.json`, 240 oracle runs that
  `scripts/capture-analyze.py` captures and the tests replay byte for byte):
  a fifth **Localization** dimension (`locWrongLanguage` for proposal/design/
  tasks written in English under locale `tw`/`cn`/`ja`, listed first among
  the findings); new findings `gapNewCapabilityNoPurpose`,
  `conGoalsNonGoalsOverlap`, `conNumericClaimMismatch` and the two
  `covDeltaValidation` Purpose errors; specs count only as one-level
  `specs/<dir>/spec.md`; Coverage runs with any two artifacts and Consistency
  with design or with proposal plus tasks; capabilities come from the first
  backtick token of every line in the Capabilities section and must name a
  spec directory; `covMissingTask` searches task lines only, skips REMOVED and
  checks RENAMED FROM names; design topics match by significant tokens (60%)
  after a numbering prefix is stripped; `ambAbstractScenario` accepts
  GIVEN/WHEN-with-data/table lines as concrete; `ambNoScenario` skips REMOVED
  and RENAMED; weak language skips headings; findings are grouped per kind
  within Coverage, Ambiguity and Gaps; a repeated delta section heading
  replaces the earlier one. The multi-change error reads `Multiple changes
  found. Specify one: …`, and the human report is coloured on a terminal
  (unless `--no-color`/`NO_COLOR`). On the three-project corpus 29 of 31
  changes are byte-identical; the other two differ only in finding order
  because OpenSpectra visits spec directories in name order rather than
  `readdir` order. Deliberate divergences (alphabetical `params` keys, name
  order, conflict order within a section pair, no `CLICOLOR_FORCE`) are listed
  in `docs/reverse-engineering/analyze.md`.
- `spectra show` without an item name now fails at run time with
  `Error: Please specify an item name.` (exit 1) instead of a clap usage
  error (exit 2), matching the oracle.
- **`schema validate` and `schema fork` follow v3.0.0** (W7g, owner ruling
  D11; `docs/reverse-engineering/schema.md`). `schema validate` without a name
  validates `spec-driven` (not the configured schema, not every project
  schema); success prints `✓ Schema '<name>' is valid (<n> artifacts)` or
  `{artifactCount, name, valid}`; failure prints nothing on stdout (or
  `{error, name, valid: false}` with `--json`) and
  `Error: Schema validation failed: <ERR>` on stderr; `--verbose` is inert.
  Every command that loads a project schema (`status`, `instructions`,
  `schema fork`, …) reports the v3.0.0 errors — `Schema parse error: <serde
  message>` or `Invalid schema: …` — in the v3.0.0 check order. `version` is
  now required; `apply` and artifact `instruction` are optional (without
  `apply`, the apply phase requires every artifact). Forks of `spec-driven`
  list artifacts as proposal, specs, design, tasks. On a terminal the `✓` of
  both commands is green.
- `instructions` omits the `Instruction:` section (and the JSON
  `instruction` key) when the artifact has none, and the `Template:` section
  when the template file is missing or empty, as v3.0.0 does.
- Deliberate divergences from v3.0.0 (D11): template and `generates` paths
  that are absolute or contain `..` are still rejected; a missing or empty
  template is accepted but warned about on stderr (`Warning: Template …`);
  fork targets must be one directory under `schemas/` (`""` and `.` are now
  rejected too); `--force` still replaces the target atomically; a project
  schema is still forked as a verbatim copy with only `name:` rewritten.
- `drift` Structure: a FilePath anchor resolves only when the file is in the git
  index (untracked files, and every path outside a repository, are broken; a
  tracked file deleted only on disk still resolves), and broken anchors are
  ordered by category (FilePath, Symbol, Function, CliFlag) and then by text,
  as v3.0.0 does.
- **`validate` rules follow OpenSpec 1.13.2** (owner ruling D1; W9b). Which
  findings exist, their level, each item's verdict, and the message wording and
  issue `path`/`line` now match OpenSpec field for field
  (`docs/reverse-engineering/validate.md`; pinned by
  `golden/validate-openspec-1.13.2.json`, regenerated by
  `scripts/capture-validate-openspec.py`). User-visible effects:
  - **Main specs that were valid and are now invalid**: a main spec is read as
    OpenSpec reads it — Purpose/Requirements at any heading level, every child
    heading of Requirements is a requirement, a scenario is any child heading
    with a body. New ERRORs: a delta header (`## MODIFIED Requirements`) left in
    a main spec, a `### Requirement:` outside `## Requirements`, a duplicated
    requirement header, and a plain `### Heading` requirement without a
    scenario. On yibi-mvp this invalidates `E07-content-cms-admin`,
    `E08-content-browsing-app/F030-content-library`,
    `E14-ai-interactive/F019-little-know-it-all`,
    `E20-growth-insights/F022-growth-report` and `process-development-dod`.
  - **New WARNINGs** (fail under `--strict`): a Purpose shorter than 50
    characters (on yibi-mvp, `E08-content-browsing-app`,
    `E12-device-interactive`, `E19-sleep-routine` and `E22-subscription` now
    fail `--strict`), a requirement outside any delta section, a tracked task
    file with no checkbox.
  - **Changes that were invalid and are now valid**: a delta that archive would
    refuse (MODIFIED/RENAMED target missing, ADDED already present, MODIFIED
    into a structurally broken main spec) is an INFO
    `Archive would refuse this delta: …`, not an ERROR (yibi-mvp `0046`); a
    REMOVED target that is already gone is not reported; a repeated
    `## ADDED Requirements` section is merged; a stray `### Notes` inside a
    requirement no longer hides its scenarios (0098's false "missing scenario").
    `archive` itself still refuses all of these.
  - **Changes that were valid and are now invalid**: a `#### Scenario:` with no
    body does not count as a scenario.
  - A `specs/spec.md` at a change's specs root is now an ERROR on that change
    instead of aborting the whole bulk run; a delta in a non-`spec.md` file
    (`specs/x.md`) and a `spec.md` with no delta section get their own ERROR.
  - Each finding is reported once: scenario loss is no longer repeated at
    `changes/<name>`, and a duplicate/conflicting name yields one ERROR per
    conflict instead of three.
  - Paths: delta findings use the path relative to the change's `specs/`
    (`auth/spec.md`, was `specs/auth/spec.md`), change-level findings use
    `file`, main-spec findings use OpenSpec's `file`/`requirements[<i>]`/
    `overview` paths; most delta findings no longer carry a `line`.
  - Task-numbering WARNINGs apply only to changes on the built-in
    `spec-driven` schema.
  - Still OpenSpectra-only (owner ruling D12-6 keeps them): an unrecognized
    `<!-- @trace` footer, a corrupt or missing trace sidecar, or a blocked
    capability retirement is an ERROR at `changes/<name>`.
- **`validate` output follows the reference binary by default; `--json
  --format openspec` gives OpenSpec 1.13.2's report** (owner rulings D3, D12;
  W9a). Breaking for scripts that read the previous v2 JSON or the
  `<name> OK` / `FAIL (n issues)` lines:
  - Human output is the oracle 3.0.0 shape: `✓ <name> — valid` /
    `✗ <name> — invalid`, then every `  error: <message>`, then every
    `  warn: <message>`, with no summary line; on a terminal the glyph and the
    label are colored. When any item is invalid, stderr gets
    `Error: Validation failed.` (exit code 1, unchanged).
  - `--json` (and `--json --format oracle`) prints the oracle array
    `[{"change"|"spec": <name>, "errors": [...], "valid": …, "warnings": [...]}]`.
    ERRORs go to `errors`, WARNINGs to `warnings`; of the INFO findings only
    `Archive would refuse this delta: …` is shown, as a warning (the oracle
    also warns there); the rest (stray headers, `skip_specs` accepted, long
    requirement text) are not shown. Messages keep OpenSpec's wording; a
    finding in a delta file is prefixed `specs/<cap>/spec.md: `.
  - `--json --format openspec` prints OpenSpec 1.13.2's report field for
    field: `version: "1.0"`, `summary.totals`/`byType` as
    `{items, passed, failed}` with one `byType` entry per requested type,
    `root: {path, source: "nearest"}`, issue keys `level, path, line,
    message`, items sorted like OpenSpec's `localeCompare`, the
    `{"status": [...]}` envelope for an unknown (with "Did you mean") or
    ambiguous item, and the `--report findings` report. `--format` requires
    `--json`. It replaces the OpenSpectra v2 JSON (`version: "2.0"`,
    `totals.total`, `root.spec_dir`); `summary.totals.failed` is still there.
  - Scopes: `--all`, and `--changes --specs` together, validate changes and
    specs (OpenSpec's meaning; the oracle validates only changes for `--all`
    and only specs for both flags — a deliberate divergence). `validate` with
    no argument validates every active change, as the oracle does (it used to
    pick the single active change and error when there were several). In the
    oracle shape changes come in `list --json` order, then specs by id.
  - `validate <item>` still accepts a spec name (the oracle only takes
    changes). A name shared by a change and a spec now validates the change,
    as the oracle does (`--type spec` selects the spec; it used to be an
    "Ambiguous item" error); only `--json --format openspec` keeps OpenSpec's
    `ambiguous_item` status. `validate <item> --all` is accepted and validates
    only the item, as the oracle does (it used to be a usage error).
  - `--report findings` in the oracle shape keeps the items with at least one
    error or warning line (an OpenSpectra design; the oracle has no
    `--report`).
- `drift` detects task collisions like v3.0.0 (detection used to be off):
  `tasks_blocked_external` when a commit since `created` touched a path the task
  names, `tasks_maybe_resolved` when a commit subject contains the task's verb
  and a keyword; every entry carries `task_description`, `commit_sha` (7
  characters), `commit_subject` and `commit_date` (author, UTC). The Tasks score
  is `min(blocked, 4) + min(maybe, 3)`, its status is `git unavailable` when
  there is no git history, and human output lists both blocks.
- `instructions apply` preflight follows v3.0.0: the "Affected code" section
  understands `New:`/`Removed:` and `新增`/`刪除` labels, `（修改）`-style
  annotations and comma-separated items (only Modified items can be missing);
  drift candidates are filtered to known top-level folders; `lastCommit` is the
  newest first-parent content change (merges included, chmod-only ignored); and
  drift compares the dates as strings.
- A directory holding an `openspec` entry is a project root even without
  `.spectra.yaml` (v3.0.0), so pure OpenSpec projects work directly with
  spec_dir `openspec`; the nearest marker wins and `.spectra.yaml` decides when
  both sit together. The not-initialized error now reads `Not initialized.
  Run 'spectra init' to initialize.` like v3.0.0.
- `init` writes an empty `.gitkeep` into `changes/archive/` and `specs/`, as
  v3.0.0 does.
- **A fresh `spectra init` now defaults to `spec_dir: docs/openspec`**
  (was `openspec`; owner ruling D9). This is a deliberate divergence: v3.0.0
  defaults to `docs/spectra`, and OpenSpec's convention is `openspec/`.
  Trade-off: OpenSpec 1.13.2's CLI hard-codes `<project root>/openspec`, so
  running it at the repo root of such a project finds no specs. A project
  that already has an `openspec` entry keeps `openspec` (ruling D10), and
  `.spectra.yaml` without `spec_dir` still resolves to `openspec`, so existing
  projects are unaffected. `.spectra.yaml` now follows the v3.0.0 template
  (19 lines, `spec_dir` always written explicitly, even for `--dir openspec`);
  only its "New projects initialize at …" comment differs, naming
  `docs/openspec`. `init --help` documents the new default for `--dir`.
  **Known limitation: run commands from the project root.** In a
  `docs/openspec` project, `docs/` itself contains an entry named `openspec`,
  so a command run from `docs/` (or below) takes `docs/` as the project root:
  `.spectra.yaml` is not read, and `.spectra/` state (in-progress, parked,
  baselines) goes to `docs/.spectra/` (measured). v3.0.0 resolves the root
  the same way on this layout. A fix to root discovery is tracked separately.
- `instructions --json` reports the project's `locale` like v3.0.0: `tw` →
  `Traditional Chinese (繁體中文)`, `ja` → `Japanese (日本語)`, `en` or unset →
  `English`, any other value verbatim (it was always `English`). A non-string
  `locale` in `.spectra.yaml` (a number, a list) no longer fails every command:
  scalars become strings and anything else counts as unset.
- `instructions apply` follows the schema's `apply.tracks` like v3.0.0: tasks
  come from the tracked file, a schema without `tracks` is `ready` once its
  required artifacts exist (no task count), and `contextFiles` lists every
  done artifact by id, custom ids included. `schema fork` keeps `tracks` in the
  written schema.
- `status` lists artifacts in the v3.0.0 order — Kahn rounds of the dependency
  graph, each round sorted by id — instead of the schema's declaration order.
  Built-in schemas are unaffected; custom schemas such as one declaring
  `proposal, specs, design, tasks` now print `proposal, design, specs, tasks`
  like the oracle.
- A custom schema may omit `apply.instruction` (v3.0.0 accepts it):
  `instructions apply --json` reports `"instruction": null` and the human output
  omits the Instruction block. Such a schema used to fail to parse.
- `scripts/parity-probe.py` (A3) also compares the human form of every probed
  read-only command byte-for-byte, and stderr in both forms; the new rows in
  `parity-known.tsv` are the analyze, drift, list and validate differences it
  exposed.
- The built-in `spec-driven` schema's texts match v3.0.0: the `design`
  instruction and template gain the Design Source section (and the template a
  `**Supersedes**:` convention for decisions), and the `specs` instruction
  gains the `## Purpose` rule for new capabilities and a scenario-subject rule.
  `scripts/capture-schemas.py` now captures and verifies `spec-driven` as well.
- Human `spectra drift` output is the v3.0.0 table (`Drift Report: <c>`,
  dimension / status / score rows, `Broken anchors`, `Severity: <LEVEL>
  drift`, `> <recommendation>`, with the oracle's TTY colours) instead of
  OpenSpectra's Markdown layout.
- `drift`: the Time status quotes an invalid `created` value
  (`invalid created date "notadate"`) and gains `, git unavailable` when HEAD
  cannot be resolved; the Tasks status is `no tasks.md` when the file is
  missing; `created` is read only when `.openspec.yaml` has both `schema` and
  `created`, as `show` already does.
- `task done` reports (human line, JSON `task_desc`, touched record) the task
  description without the legacy `[P] ` prefix and the `[after: …]` block, as
  v3.0.0 does; `tasks.md` is unchanged.
- **BREAKING (D7, #190): touched-file tracking follows Spectra 3.0.0.**
  `task done` no longer records every dirty file: without a `task start`
  baseline or `--file` it records nothing and warns
  `touched_tracking_skipped_no_baseline_or_explicit_files` (outside git:
  `git_tracking_unavailable`). OpenSpectra's own per-change baseline (#98,
  written by `new change`) is removed, so an archive whose tasks never ran
  `task start` gets an empty trace `code` list, as with the oracle. `task
  done --json` is one line with `provenance`, `touched_files`, and
  `warnings`; the human line starts with `✓`; task IDs are matched as the
  exact decimal index (`01`, `1.1`, `abc` report `Task <id> not found for
  change '<name>'`); every `task done` that resolves a change creates the
  0-byte `.spectra/touched/<change>.lock`; and several active changes report
  `Use --change to specify one:`. A tracking file that cannot be parsed or
  belongs to another change now fails the command instead of being moved
  aside. Tracking files written by older versions are still read. The
  replay of the oracle golden compares all 14 scenarios byte for byte, and
  the divergence ledger is gone.
- **BREAKING (W7a): `list`, `list --specs`, `show`, and `schema which` use
  the Spectra 3.0.0 shapes.** `list` entries gain `summary` (from
  `proposal.md`'s Why/Problem/Summary section, 30 characters), human lines
  show `[done/total]` and the summary, `--sort modified|created` follows the
  oracle (newest file mtime in whole seconds; the raw `created` string), and
  change directories with upper-case or underscore names are no longer
  dropped. `list --specs --json` entries are `{id, path}`. `show <change>
  --json` has `created, deltaSpecs, design, name, proposal, schema, tasks`
  and `show <spec> --json` is `{files, name}`, with the matching human
  output; any directory under `specs/` now resolves. `schema which` prints
  `{name, resolved, sources}`, works outside a project, and defaults to
  `spec-driven`. On macOS, user schemas live in
  `~/Library/Application Support/openspec/schemas`, as in the oracle and
  OpenSpec. Where the oracle breaks sort ties by filesystem order,
  OpenSpectra uses the name.
- `archive` prints `✓ Archived: <change> → <archived id>` instead of
  `Archived '<change>' as '<archived id>'.`, as v3.0.0 does.
- `new change` prints the v3.0.0 three-line output (`✓ Created change:`,
  `Path:`, `Schema:`) instead of `Created change '<name>' in <dir>.`.
- The `spec-driven` description in `schemas` is the v3.0.0 text,
  `proposal → specs → tasks (design optional)`.

### Fixed

- `schemas` lists a project or user schema whenever its `schema.yaml` exists,
  even when the schema fails to load (missing `version`, broken YAML,
  `schema.yaml` being a directory, failed semantic checks), like v3.0.0.
  `artifacts` is then read leniently: the string `id` of each entry under a
  top-level `artifacts` list, in file order, and `[]` when the file cannot be
  read or parsed. Such schemas used to be skipped silently, so a schema
  without `version` (required since #224) vanished from the list (#226).
- A project schema named after a built-in (`spec-driven`, `no-spec`) is loaded
  strictly by `schemas`, like v3.0.0 (owner ruling on #226): if it fails to
  load, the command fails with that error (`Error: Schema parse error: …` or
  `Error: Invalid schema: …`, exit 1, nothing on stdout, `spec-driven` checked
  first); if it loads, it replaces the built-in in place, still tagged
  `package`, with the file's `name` and `description`. It used to be skipped
  silently when broken, and listed as `(project)` after the built-ins when
  valid. Such a schema whose `template`/`generates` leaves its directory makes
  `schemas` fail, where v3.0.0 lists it — the D11-1/D11-7 rejection applies.
- `schema fork <source> ""` no longer leaves a `schemas/..stage-*` directory
  behind (which `schemas` then listed), and `schema fork --force` onto a
  regular file no longer leaks `schemas/.<target>.backup-*`.
- `init --force` in a project that already has `.spectra.yaml` keeps that file
  byte for byte and scaffolds its configured `spec_dir` (`--dir` still wins;
  `openspec` when the field is absent), like v3.0.0. It used to rewrite
  `.spectra.yaml` with the default `spec_dir`, disconnecting projects whose
  specs live elsewhere. Unlike v3.0.0, an unparseable `.spectra.yaml` is an
  error (nothing written) instead of a silent fallback to `openspec`.
- `instructions` renders the configured `spec_dir` in the proposal and specs
  instruction/template text instead of a hard-coded `openspec/specs/`.
  `new artifact` keeps writing the unrendered `{{SPEC_DIR}}` placeholder, as
  the oracle does.
- Active changes whose names start with a `YYYY-MM-DD-` date (e.g.
  `changes/2026-05-05-foo/`) are no longer mistaken for archived ones and
  hidden (#219, owner ruling W12-3), matching v3.0.0. Affected: `list` /
  `list --json` (and `--sort`), `validate` over changes (`--changes`, `--all`,
  the default, and the `--format openspec` "did you mean" suggestions),
  `status --all`, and the lone-change auto-selection of `drift`, `analyze`,
  `status`, `instructions`, `new artifact`, `task start` / `task done`,
  `archive` (including `--preview`). Only `changes/archive/` and hidden
  directories are excluded now; `new change` still rejects date-prefixed
  names, as the oracle does.

## [0.13.0] - 2026-09-27

### Added

- `spectra trace migrate [--dry-run] [--check] [--json]` (OpenSpectra-only)
  moves the inline `<!-- @trace -->` footers of every canonical spec into its
  `spec.trace.yaml` sidecar, and reports sidecar requirement names that no
  longer match the spec (for example after a rename done by the oracle). It is
  idempotent and exits 1 if a sidecar is corrupt or if `spec.md` points to a
  sidecar that is missing. `--check` writes nothing and exits 1 whenever
  anything needs attention, for use in CI (#98, #179).

### Changed

- Archive writes trace data to `specs/<cap>/spec.trace.yaml`, one entry per
  archive listing the added, modified, removed and renamed requirements plus
  `code`, instead of an inline `<!-- @trace -->` footer under every requirement.
  `spec.md` keeps a single `<!-- @trace-sidecar: spec.trace.yaml -->` pointer
  under its title. Existing inline footers, including those the oracle keeps
  writing in a mixed setup and those pasted into a delta block, are absorbed
  into the sidecar by the next archive that touches that capability. A
  REMOVED delta aimed at a requirement holding an unrecognized footer fails
  instead of discarding it, and so does a MODIFIED one unless its pasted block
  keeps that footer. MODIFIED requirements now leave a trace record too. A
  footer is recognized whether or not there is whitespace between `<!--` and
  `@trace`; one inside an indented code block is left alone, and so is a
  pointer example there; an unchanged ADDED/MODIFIED block pasted with such a
  footer is still a no-op; and a footer is attributed to its requirement in
  any `##` section, not only the first `## Requirements`. A `spec.md` whose
  pointer names a missing sidecar fails the archive instead of starting a new,
  empty sidecar (#179). This deliberately diverges from the oracle (v3.0.0
  still writes inline footers), per the downstream ADR-0029 D3 (#98).

### Fixed

- `list`, `task done`, `drift`, `archive --mark-tasks-complete`, and the
  archived-change task check in `validate` now recognize `*` and `+`
  checkbox bullets and treat any marker other than `x`/`X` (`[~]`, `[-]`)
  as pending, matching the v3.0.0 oracle and `instructions apply`.
  Previously only `- [ ]`/`- [x]` counted, so a `task done <id>` taken from
  the apply task list could flip a different line. `task done` on a
  `[~]`/`[-]` task reports done without changing `tasks.md`, as the oracle
  does. Because `--mark-tasks-complete` leaves `[~]`/`[-]` in place, an
  archived change with such a task now fails `validate`'s archived-task
  check (the oracle has no archived validation; this follows OpenSpec,
  which also treats unknown markers as incomplete).
- `archive --mark-tasks-complete` now also flips blank checkboxes with no
  description (`- [ ]`, `- [ ] `), matching the v3.0.0 oracle. They still do
  not count as tasks for numbering or progress.

## [0.12.0] - 2026-09-25

### Added

- OpenSpec 1.12-compatible validation scopes for changes, canonical specs,
  archived task completion, and combined validation; additive v2 JSON includes
  finding severity, grounded lines, item types, per-type totals, root metadata,
  and full/findings report modes.
- Requirement-level `show --diff`, batch `status --all`, status dependency
  edges, planning completion, and explicit skipped-artifact state.
- Complete custom-schema management with `schema init`, `schema validate`, and
  `schema which`, plus project → user → package resolution.
- `skip_specs` and guarded `retire_capabilities` change metadata.

### Changed

- Touched-file tracking is now task-scoped: `spectra new change` and each
  `task done` checkpoint dirty-file fingerprints, so files that were already
  dirty before a change and are never edited by its tasks no longer land in
  `.spectra/touched/<name>.json` or the archive `@trace` `code:` list. Archive
  also omits paths that no longer exist on disk. Both deliberately diverge from
  the v2.3.1 oracle's session-wide collection (#98).
- Archive is now a rollback-capable transaction. This deliberately diverges
  from Spectra 2.3.1's move-first ordering so a failed spec write cannot strand
  a half-archived change.
- Schema forks now adopt the target identity and preserve the complete source
  tree and YAML formatting rather than retaining the source `name`.
- Canonical capability discovery supports nested IDs consistently across list,
  show, validate, analyze inputs, and archive.

### Fixed

- Prevent MODIFIED requirements from silently dropping existing scenarios.
- Ignore Markdown structure inside correctly matched fenced code blocks in both
  validation and archive.
- Treat already-synced delta operations idempotently while preserving genuine
  spelling and content conflicts.
- Preserve a new capability's authored Purpose and warn when a delta tries to
  replace an existing capability's Purpose.
- Canonicalize rebuilt specs to exactly one final newline.

## [0.11.0] - 2026-08-29

### Added

- **`spectra schema fork <SOURCE> [NAME]`** (#59 partial) — copies a
  schema definition (built-in or project) into a new project schema
  directory. Oracle-aligned behavior (probed on v2.3.1): the `name:`
  field is not rewritten, default target is `<source>-custom`, `--force`
  overwrites (with clean removal of stale templates), and `--json` is
  accepted but inert. Path-traversal validation prevents the target name
  from escaping `<spec_dir>/schemas/`. Forking a project schema preserves
  its `tracks` and `version` fields.

## [0.10.0] - 2026-08-27

### Added

- **`spectra schemas` lists project schemas** (#59 partial) — discovers
  `<spec_dir>/schemas/*/schema.yaml` and lists them alongside the built-in
  `spec-driven` schema. Project entries use the directory name (not the
  YAML `name:` field), force description to `null`, and report source as
  `"project"` — matching the oracle v2.3.1 probed behavior documented in
  `docs/reverse-engineering/schemas.md`.

- **`spectra new artifact` uses custom schema templates** (#59 partial) —
  resolves the change's schema and writes that schema's template when
  available. Falls back to the built-in template when the schema is not
  found (deliberate divergence: the oracle writes a 0-byte file). Parse
  and load errors from present-but-broken schemas now warn on stderr
  instead of being silently swallowed.

### Fixed

- Workspace dependency version mismatch (`spectra-core` 0.8.0 vs workspace
  0.9.0) that blocked `cargo build` on a fresh checkout.

## [0.9.0] - 2026-08-25

## [0.8.0] - 2026-08-12

### Added

- **`spectra templates [--schema NAME] [--json]`** (#58, closes #58) — reports
  the built-in `spec-driven` schema's template metadata (artifact id,
  template filename, has-content flag) in schema authoring order, matching
  the oracle's text and 2-space pretty JSON output byte-for-byte, including
  colored-TTY output (only the word `Templates` is bolded) and the
  unknown-schema failure contract. Available outside an initialized
  project; an explicit `--schema` name is validated against the built-in
  registry, but with no flag the command always reports the built-in
  schema's templates regardless of a project's own configured schema — the
  oracle was probed directly (`/Applications/Spectra.app` via a forced TTY)
  and confirmed it ignores the project's schema selector entirely for this
  command. Custom schema template loading remains fail-loud, tracked by
  #59/#126. Documented in `docs/reverse-engineering/templates.md`.

## [0.7.0] - 2026-08-12

### Added

- **`spectra search <QUERY> [--limit N] [--json]`** (#63) — a dependency-free
  lexical search over the project's Markdown artifacts. Ranks whole files with
  BM25 (`k1=1.2`, `b=0.75`), normalizes scores to `(0, 1)`, and tokenizes Han
  ideographs (Unified, Ext A/B/C-I, Compatibility, Ext G-H), Japanese kana, and
  Korean Hangul into unigram + bigram tokens. Deliberately diverges from the
  oracle's vector/RRF semantic ranking (maintainer-approved Option 2): no
  embedding model, no persistent index, no network. The `--json` shape
  (`{query, results:[{path, score, snippets}]}`) matches the consumer contract;
  successful output omits the oracle's index/model `error` field. Result paths
  are containment-checked (canonicalized and required to resolve inside the
  project root; symlinked entries are skipped) so a query can never surface a
  file outside the project. Documented in `docs/reverse-engineering/search.md`.
- **Artifact `instructions --json` now surfaces `context:` and per-artifact
  `rules:` from `<spec_dir>/config.yaml`** (#127), between `instruction` and
  `locale`, matching the oracle's probed contract: context trimmed (a blank
  value omits the key), rules flattened to the requested artifact's list,
  both keys entirely absent when unset or unmatched, and apply/human output
  unchanged. Projects that filled in the tutorial comments `spectra init`
  itself writes now actually reach the agent, closing the last silent-loss
  gap in the #117 family.
- `scripts/calibrate-anchor-budget.py` — a verification contract for the
  over-cap sampling model, not a printer. Asserts the oracle's exact anchor
  *identities* (not just counts) over twelve cases spanning all four categories
  at 40–137 candidates, including one that would fail if `Function` were
  sampled in document order rather than extraction order; exits non-zero on
  divergence and preserves the failing jail.

### Fixed

- **No active changes is now a successful empty state for auto-resolving read
  commands** (#134). On an initialized project with no active changes,
  `status`, `instructions`, `drift`, and `analyze` now exit 0 and print the
  oracle's plain-text sentinel to stdout, including with `--json`, instead of
  exiting 1 with an `Error:` prefix on stderr. Required-change operations such
  as `task done` retain the error path. Plain `validate` now also matches the
  probed empty output (`[]` under `--json`). This restores reliable exit-code
  behavior for scripts and CI steps that run read/report commands before a
  change exists.

- **`spectra drift` now matches the oracle's Symbol stop-list** (#133). A
  fresh-jail v2.3.1 sweep found 20 probe-confirmed omissions across Rust
  standard-library types and traits, Rust keywords and idiom, formats and
  languages, and Gherkin terms. Designs using these tokens now produce a smaller Symbol anchor
  set, aligning the Structure denominator with the oracle.

- **`spectra drift` no longer caps the Structure denominator at 50** (#119).
  `ANCHOR_CAP` was implemented as `truncate(50)`, so every design with more
  than 50 anchors reported exactly `N/50` and silently dropped everything past
  index 50 from the broken set. The oracle does not truncate: above the cap it
  keeps an evenly spaced sample of at most 12 anchors *per category* (index
  `i * n / 12`), leaving a category of 12 or fewer whole — so an over-cap
  denominator is 12 per over-cap category plus the full count of each
  under-cap one (12/24/36, but 17 for 60 FilePath + 5 Function), never a
  value between 51 and the raw count. Pinned by probe at the 50/51
  boundary, at n = 53/60/77, and across one to three categories.

  This also closes the repo's longest-standing reverse-engineering unknown
  (#8/#51): the oracle's apparent "Symbol narrowing filter" — 12 of ~83
  prose candidates, with no semantic predicate that explained the selection —
  is this same per-category sampling. Probed: 30 Symbol candidates keep all
  30 (including the `Data`/`Model` pair that motivated the mystery), 83 keep
  exactly 12 at `floor(i * 83 / 12)`. The apparent narrowing was not a separate
  semantic filter; #133 later closed an independent stop-list gap.

- **`spectra drift` FilePath anchors are reported as written, and no longer
  name a string absent from the design** (#123). The recovered regex has no
  left boundary, so the oracle turns `frontend/src/services/apiClient.ts` into
  the anchor `src/services/apiClient.ts` and reports "file does not exist" for
  text that appears nowhere in the change — a finding nobody can grep for, and
  the cause of all six surviving broken anchors on a 29-change corpus (a 0/6
  true-positive rate). Probed and confirmed oracle-faithful before diverging:
  with the full path present on disk the oracle still reports it broken, and it
  resolves only when the truncated path exists. Extraction now keeps leading
  path segments, drops matches that begin mid-token (`mysrc/foo.rs` no longer
  yields a phantom `src/foo.rs`), and drops paths with a `..` segment, which
  would otherwise let a file *outside* the project satisfy a design reference.
  Resolution is deliberately widened to the union of the written path and the
  oracle's truncation, so a project rooted at its own sub-project keeps
  resolving as before. The same union is applied to the `.started` baseline
  probe, so both questions use one resolution rule — which does mean a path
  whose *truncated* form resolved at the baseline is reported broken rather than
  as a forward reference (a false positive in a repo-root layout). Both layouts
  are probed and recorded in the RE doc: restricting the baseline probe instead
  turns a real nested-root deletion into a missed one, so the union is kept.

- **A freshly scaffolded `design.md` matches the oracle exactly** (#51). `JSON`
  was missing from the recovered Symbol stop-list — the last divergence on an
  untouched template, now `0/20` on both binaries. Probed per token; the
  "all-caps acronyms are dropped" theory is refuted (`ALTER`, `TABLE`,
  `COLUMN`, `README`, `CRITICAL`, `YAML`, `HTTP`, `SQL` are all kept).

- **`park` / `unpark` / `list --parked` now interoperate with the oracle**
  (#118). Parking is a *move*, not a flag: the oracle relocates the whole
  change directory to `<git common dir>/spectra-app/changes/<name>/`, and
  OpenSpectra's empty `.spectra/changes/<name>.parked` marker was invisible to
  it and blind to it — `list --parked` reported `No parked changes.` on a
  repository with 15. OpenSpectra now uses the same store, so changes parked
  by either binary are seen by both, including from a linked git worktree
  (the *common* git dir, not `.git/worktrees/<name>/`).

  A parked change stays addressable by `status`, `show`, `drift`, and
  `instructions`, matching the oracle; only `list` and `validate` hide it.
  `list --parked --json` now keys its array on `parked` (was `changes`) with
  `status: "parked"` on every entry; `park`/`unpark` print
  `Parked change: <name>` / `Unparked change: <name>` and emit
  `{"parked": "<name>"}` / `{"unparked": "<name>"}`. Error strings and exit
  codes match the oracle for unknown, already-active, and already-parked
  names. `park`/`unpark` accept the oracle's looser id charset
  (`^[a-z0-9-]+$`), so archived-prefixed names such as `2026-01-01-old` park
  and list like any other. See
  [`docs/reverse-engineering/park.md`](docs/reverse-engineering/park.md).

  **Two deliberate divergences**, both where the oracle destroys data: `park`
  refuses to overwrite an existing parked change of the same name (the oracle
  replaces it silently — probed), and refuses the name `archive` (the oracle
  moves the entire `changes/archive/` tree into the parked store).

  **Migration:** a pre-existing `.spectra/changes/<name>.parked` marker is no
  longer read. Nothing is lost — the change is still in
  `<spec_dir>/changes/` — but it lists as active again; re-run
  `spectra park <name>` to move it into the shared store.
- **A custom `schema:` in `<spec_dir>/config.yaml` no longer silently falls
  back to the built-in workflow** (#117). That file had no reader at all, so a
  project selecting its own schema ran `spec-driven` with exit 0, no warning,
  and normal-looking output — while `instructions` emitted the generic text
  with the project's own artifact instructions missing entirely. `status`,
  `instructions` now resolve the selector (`--schema` first, then the change's
  own `.openspec.yaml`, then the project `config.yaml`, then the built-in — the
  change-level key dominates, and since `spectra new change` stamps it, it is
  set on essentially every real change) and refuse to run on anything else:
  - a name that resolves nowhere reports the oracle's message byte for byte
    (`Schema not found: Schema 'X' not found in project, user, or built-in
    locations`);
  - a name whose `<spec_dir>/schemas/<name>/schema.yaml` *does* exist gets a
    distinct message naming that file — claiming it was "not found in project
    … locations" would be false.

  Resolution runs **after** the change is loaded, matching the oracle's probed
  order (`Change 'X' not found.` precedes any schema error). `new artifact` is
  deliberately **not** gated: probed, the oracle never errors on the selector
  there and the command has no `--schema` flag. It does resolve it for template
  lookup though — with a resolvable custom schema the oracle writes *that*
  schema's template, and with an unresolvable one it writes a **0-byte** file
  where OpenSpectra writes the built-in template. Both are recorded in
  `schemas.md`; the custom-template half is #126.

  **`spectra new change` now stamps the project's configured schema** instead of
  hardcoding `spec-driven`, matching the oracle. That is what keeps the gate
  reachable: the change-level key outranks `config.yaml`, so the old hardcode
  meant every change OpenSpectra created in a custom-schema project recorded a
  schema it does not use and then passed the gate — silently re-opening the
  fallback this entry is about.

  This is the stopgap half of #117. Actually loading a custom schema (and
  listing project schemas in `spectra schemas`, which the oracle does) is
  tracked by #126; the sibling `context:` / `rules:` keys the oracle also reads
  from `config.yaml` by #127.

### Changed

- **The recommended CI drift gate filters to `FilePath` broken anchors.** The
  README previously gated on `severity == "light"`; both that and an
  unfiltered `broken_anchors` check are unusable, and measured to be: a healthy
  committed change that merely *mentions* `--json` and `--force` in prose
  reports `2/4 anchors broken` and severity `heavy`, because every extracted
  flag is unconditionally `not in --help`. Filtering to `FilePath` leaves the
  one verdict that consults the change's `.started` baseline, so the gate means
  "does not resolve now, and either resolved at the baseline or has no usable
  baseline". Verified both directions. Note `spectra init` gitignores
  `.spectra/`, so CI has no baseline unless the workflow rebuilds one. The
  README recipe does, from the merge-base, and is pull-request-only for that
  reason: on a push to the default branch the merge-base is HEAD itself and the
  gate could never fail. The README now also states what the gate cannot
  catch: on a committed change `git grep` self-matches the design, so a deleted
  function or type is invisible to *both* binaries.

- **Broken CliFlag and Function anchors are reported as broken again** (#119),
  reverting that half of #83. Measured over 26 real changes, withholding them
  put every Structure score out of step with the oracle and let a CI drift
  gate stay green while drift existed. `--flag` anchors are broken with reason
  `not in --help` and `git grep`-missing functions with
  `function not found in repo`, both matching the v2.3.1 oracle byte for byte.
  The remaining #83 divergence is narrower: a missing FilePath that did not
  exist at the change's `.started` baseline is still `forward reference` in
  `unresolved_anchors` rather than broken. `unresolved_anchors` keeps its shape
  and place in the JSON.

## [0.6.0] - 2026-08-02

### Added

- **`spectra init --tools <list>`** (#89) writes the instruction files for an
  explicit set of AI tools at init time, reusing the `update` write path
  instead of a second implementation. This is the last piece of #55: a brand
  new project can now be bootstrapped with openspectra alone.

### Changed

- **`spectra drift` now separates unresolvable design anchors from broken
  anchors** (#83). JSON reports them in a new additive
  `unresolved_anchors` array with the same `{ anchor, category, reason }`
  shape as `broken_anchors`; human output uses a separate heading. CliFlags,
  repository-missing Functions, and FilePaths that never existed at the
  change's `.started` baseline are unresolved. A missing FilePath that did
  exist at baseline remains broken, and a missing/unusable baseline preserves
  the prior broken fallback. Unresolved anchors no longer increment the
  Structure broken count or contribute to its score, `total_score`, severity,
  or exit-code inputs. This is a deliberate divergence from the v2.3.1 oracle,
  which counts these references as broken.

### Fixed

- **`spectra update` no longer silently skips the Claude slash commands**
  (#92). With `claude_slash_commands: true` the 10 gated
  `.claude/commands/spectra/*.md` files were never written -- the flag was
  read and then ignored, so the whole write set was a silent no-op. They are
  now written through the same gated path as the other tool files.
- **`spectra init` default artifacts match the v2.3.1 oracle** (#94), closing
  6 divergences -- notably the missing `config.yaml` and `changes/archive/`,
  and a `.spectra.yaml` that was written as a single line.
- **Newly created files get the oracle's `0666 & ~umask` mode** (#93).
  `write_via_temp` created its temp file `0600` and only applied the target's
  mode when the target already existed, so every *new* file kept `0600`. The
  mode is now probed against the oracle at four umask values (000/002/022/077);
  022 and 077 alone cannot distinguish an `0666` base from `0644`, so the base
  was only pinned once 000 and 002 were measured. Existing targets keep their
  mode, and a symlinked target is no longer replaced at the widened mode.

## [0.5.0] - 2026-07-24

### Added

- **`spectra update [PATH] [--force]`** (#55) rewrites the instruction files of
  every detected AI tool — 23 of them (`.claude/`, `.cursor/`, …,
  `.github/prompts`) — to the current schema. Detection is filesystem
  existence of each tool's path; the write set, stdout, exit codes, and error
  strings are byte-for-byte aligned with the v2.3.1 oracle, verified in CI
  against a captured golden tree without needing the closed-source binary.

  Per-file behavior is **probed, not inferred**: skills/commands/prompts are
  full-overwrite (`Plain`), 11 root-level marker files (`CLAUDE.md`,
  `.cursorrules`, …) are merged only within their
  `<!-- SPECTRA:START … -->`/`<!-- SPECTRA:END -->` block via a plain substring
  splice with no line anchoring, and `.claude/settings.json` is a key-sorted
  JSON merge. Two oracle bugs are preserved deliberately (an unsubstituted
  `{{SPEC_DIR}}` literal in every `spectra-ask` file; a bare io error when a
  detection path is a regular file), both documented in
  [`docs/reverse-engineering/update.md`](docs/reverse-engineering/update.md).

  Two deliberate divergences, both security rulings this repo already made for
  change directories: writes to a `Managed`/`ClaudeSettings` path use a
  hardened atomic write (`O_EXCL` temp + exact-mode `fchmod` + `rename`), so a
  symlinked target is replaced rather than followed and an interrupted run
  cannot truncate a user's `CLAUDE.md`. A read-only `Managed` file therefore
  succeeds where the oracle exits 1. Symlinked *ancestor* directories are still
  followed, matching the oracle (recorded as a residual risk).

- **`spectra config <path|list|get|set|unset|reset|edit>`** (#57) manages the
  global user config file (`~/Library/Application Support/openspec/config.yaml`
  on macOS, `${XDG_CONFIG_HOME:-~/.config}/openspec/config.yaml` elsewhere,
  absolute XDG paths only) and needs no initialized project. Output shapes,
  key ordering, and error strings are pinned against the v2.3.1 oracle; see
  [`docs/reverse-engineering/config.md`](docs/reverse-engineering/config.md).

  Deliberate divergences, all documented: writes go through the same hardened
  atomic write as `update` (in place → temp+rename), so a mode-555 config
  *directory* fails where the oracle writes in place and succeeds, and a
  symlinked `config.yaml` is replaced rather than written through. `HOME` unset
  or empty errors instead of resolving via the OS password database (avoids a
  new dependency).

- **`spectra completion generate|install|uninstall`** (#60) produces and
  installs shell completion scripts, built on `clap_complete`. `generate`
  supports bash, zsh, fish, elvish, and powershell, and detects the shell from
  `$SHELL` when the argument is omitted.

  **Deliberately more capable than the oracle**: v2.3.1's `install`/`uninstall`
  were probed and found to be no-op stubs that print a hint and write nothing.
  Issue #60 explicitly waives byte-for-byte alignment here (the artifact is a
  shell script, not a data contract), so OpenSpectra actually writes and
  removes the files — bash into `$XDG_DATA_HOME/bash-completion/completions/`,
  fish into `$XDG_CONFIG_HOME/fish/completions/`, and zsh into
  `$ZDOTDIR/.zfunc/`. **No rc file is ever modified**; zsh instead prints a
  one-time hint naming the directory it actually wrote to (so a `ZDOTDIR`
  user is not sent to `~/.zfunc`), single-quoted so a path containing spaces
  does not word-split when pasted. `install`/`uninstall` cover bash/zsh/fish
  only — elvish and powershell report a clear error pointing at `generate`.

  Writes go through a `create_new` temp file plus `rename`, so a symlink at
  either the completion path or the temp path is replaced rather than
  followed — a plain write would truncate whatever it pointed at, which is
  how an early revision could overwrite a user's `.bashrc`. Environment
  overrides (`XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `ZDOTDIR`, `HOME`) are
  honoured only when absolute; empty or relative values are treated as unset
  per the XDG spec, rather than resolving against the current directory.

- **`spectra in-progress add <NAME>`** (#61) records a write-only in-progress
  marker. The oracle keeps this state in a SQLite table
  (`.git/spectra-app/spectra.db`); OpenSpectra stores it as a
  `.spectra/changes/<name>.in-progress` sidecar instead, which is
  indistinguishable through the CLI because **no command reads the marker** —
  `list`, `list --json`, `list --parked`, `status`, `analyze`, and `show` are
  byte-identical before and after, and a regression test locks all six of
  those invocations against a fixture whose `list --json` reads `"done"`
  beforehand (otherwise a marker leaking into that field would produce
  identical bytes and the lock would prove nothing). Other
  oracle behaviors reproduced deliberately: success prints nothing and exits 0,
  a name with no corresponding change is accepted and recorded (ghost change),
  repeated adds are idempotent, and there is no `--json` flag and no removal
  subcommand (both exit 2). See
  [`docs/reverse-engineering/in-progress.md`](docs/reverse-engineering/in-progress.md).

  Two deliberate divergences, both documented: traversal names are rejected,
  and `archive`/`new change` clear a stale marker (the oracle orphans it).

## [0.4.0] - 2026-07-20

### Added

- **`spectra schemas [--json]`** (#56) lists the built-in workflow schema
  registry (only `spec-driven`). An sdd drop-in requirement — the sdd plugin
  shells out to `spectra schemas`. Text, `--json`, and colored-TTY output are
  pinned byte-for-byte against the v2.3.1 oracle
  (`docs/reverse-engineering/schemas.md` + `golden/schemas-2.3.1.{json,txt}`).

### Fixed

Four `analyze`/`instructions` fidelity gaps found by a mob review of the 0.3.0
work but not landed with it, each re-pinned against the v2.3.1 oracle:

- **`analyze` now flags all nine weak-language words**, not five. `consider`,
  `possibly`, `TODO`, and `TKTK` (alongside `should`/`may`/`might`/`TBD`/`???`)
  are flagged as `ambWeakLanguage`, matching the oracle and the word list the
  `specs` instruction text already advertised.
- **`analyze` scans only the literal `spec.md` in each capability directory.**
  It previously walked every `*.md` under `specs/`, so a sidecar like
  `notes.md` produced phantom findings the oracle never emits.
- **An empty-description checkbox (`- [ ] ` with only trailing whitespace) is
  no longer counted as a task.** `instructions apply` dropped it from its task
  list but `tasks.md` parsing (`spectra tasks`, `task done <id>`) still counted
  it, so an id taken from `instructions apply` could silently mark the wrong
  line done. All checkbox call sites now share one predicate and drop the line,
  matching the oracle.

### Security

- Added a regression test pinning that `new artifact --force` cannot overwrite
  a file outside the change directory through a pre-planted symlink at the
  artifact path. The 0.3.0 atomic temp-file + `rename` install already replaces
  the symlink entry rather than following it (unlike the oracle, which follows
  the link); the test locks that guarantee against a future change to the
  write path.

## [0.3.0] - 2026-07-18

### Added

- **The artifact workflow surface the sdd tooling depends on** (#43, PR #48),
  all pinned against the v2.3.1 oracle with side-by-side captures:
  - `spectra status [--change] [--schema] [--json]` — artifact DAG status
    (`proposal → {design, specs} → tasks`, derived purely from file
    existence). See `docs/reverse-engineering/artifact-workflow.md`.
  - `spectra new artifact <TYPE> [CAPABILITY] [--stdin] [--force] [--json]`
    — creates one artifact from stdin or its built-in template, with
    per-type content validation and oracle-verbatim error strings.
  - `spectra instructions [ARTIFACT] [--change] [--json]` — authoring
    instruction + template per artifact; apply mode (tasks progress +
    preflight: missing/drifted file refs, staleness) once all artifacts are
    done.
  - `spectra analyze [CHANGE] [--json]` — 4-dimension, 10-finding artifact
    consistency report; always exits `0`. See
    `docs/reverse-engineering/analyze.md`.

### Changed

- **BREAKING: `spectra new change` no longer scaffolds `proposal.md` /
  `design.md` / `tasks.md`.** Matching the oracle, it creates only the
  change directory and `.openspec.yaml` (now with `schema`, `created`,
  `created_by`); artifact files are created by `spectra new artifact` as
  the workflow advances. The old scaffold made `status` report everything
  done up front and forced `--force` on every `new artifact`.

### Fixed (PR #48 mob review)

- `.openspec.yaml` is serialized through `serde_yaml`, so a git identity
  containing YAML-special characters (`:`, ` #`, …) round-trips instead of
  producing an unparseable file that silently degraded metadata to defaults.
- `spectra new artifact` writes are race-safe: content goes to a
  uniquely-named temp file, then installs atomically — no-clobber
  `hard_link` without `--force` (a concurrent creator gets the
  oracle-aligned "already exists" error instead of silently overwriting),
  temp-file + atomic `rename` with `--force`. A failed write can no longer
  leave a partial artifact that `status` misreads as done.
- The `specs` done-check now follows directory symlinks (matching the
  oracle's `specs/**/*.md` glob, probed 2026-07-18), is symlink-cycle-safe,
  and — order-independently — propagates I/O errors (e.g. permission
  denied) instead of silently reporting "not done".
- Docs and golden fixtures no longer embed a private email address or
  machine-specific home-directory paths.

### Divergences from the v2.3.1 oracle (deliberate, documented)

- `spectra instructions --skill` always answers `Unknown skill` — the
  oracle prints proprietary embedded skill bodies OpenSpectra does not ship.
- `instructions` apply-mode `contextFiles` key order and `analyze` spec-file
  / params ordering are fixed (schema/path order) where the oracle is
  hash-map/readdir nondeterministic between its own runs.
- Multiple-active-changes error wording/ordering (issue #50, ruling
  pending) and fresh-design-scaffold drift anchors (issue #51) are known,
  tracked divergences — see `docs/reverse-engineering/artifact-workflow.md`.

## [0.2.1] - 2026-07-10

### Fixed

- **`spectra archive` now traverses nested-capability specs like `spectra
  validate` does.** Previously `archive` walked only the immediate children of
  a change's `specs/`, so a nested-capability delta
  (`specs/<Epic>/<Feature>/spec.md`) that `validate` accepts was **silently
  ignored** — the change was archived with the requirement never merged into
  the canonical spec and no error reported. Both commands now share one
  recursive collector (`fsutil::collect_delta_specs`), so their traversal and
  its symlink-cycle safety can't drift apart. As part of the shared walk, a
  `spec.md` placed directly under `specs/` (no capability directory) and a
  non-UTF-8 capability directory name are now hard errors, and a symlinked
  capability directory is skipped with a stderr warning rather than silently
  dropped. (#39)

## [0.2.0] - 2026-07-10

### Added

- `spectra validate [CHANGE] [--changes] [--strict] [--json]` — an OpenSpec
  structural gate. Unlike the OSS `@fission-ai/openspec` validator, it
  traverses nested-capability layouts (`specs/<Epic>/<Feature>/spec.md`)
  instead of reporting them as "no deltas found". A change needs at least one
  requirement delta; with `--strict`, each ADDED/MODIFIED requirement also
  needs a normative `SHALL`/`MUST` and a `#### Scenario:` block. It is a
  pass/fail gate: exit `0` when every change is valid, `1` otherwise (gate on
  the JSON `summary.totals.failed`). The delta parser is fenced-code-block
  aware and its directory walk is symlink-cycle safe.

### Changed

- **`spectra drift` now always exits `0` on a successful run**, regardless of
  severity (matching the reference binary and the documented contract). The
  previous `0`/`1`/`2` severity-to-exit-code mapping (shipped in 0.1.0)
  reddened downstream CI on the `spectra` process itself before callers could
  gate on the JSON `severity` field. Gate on the `severity` field, not the
  exit code. (#37)

## [0.1.0] - 2026-07-03

### Added

- Drift detection for FilePath, Function, CliFlag, and Symbol anchors with a
  category-weighted structure score.
- `spectra init`, including `--adopt` support for existing OpenSpec-style
  layouts.
- Change and spec workflows: `list`, `show`, `park`, `unpark`, `new change`,
  `task done`, and `archive`.
- JSON output for automation and CI integrations.
- Exit codes by drift severity: `0` for light, `1` for medium, `2` for heavy,
  and `3` for command errors.
- OpenSpec ecosystem compatibility for the `.spectra.yaml`, changes, specs,
  tasks, and archive layout.
- Distribution: prebuilt static Linux (`x86_64`/`aarch64` musl) and macOS
  (`x86_64`/`aarch64`) release tarballs with SHA-256 checksums, a
  `ghcr.io/howie/openspectra` Docker image (linux/amd64), and crates.io
  publishing (`cargo install spectra-cli`).

[Unreleased]: https://github.com/heyu-ai/openspectra/compare/v0.15.0...HEAD
[0.15.0]: https://github.com/heyu-ai/openspectra/compare/v0.14.6...v0.15.0
[0.14.6]: https://github.com/heyu-ai/openspectra/compare/v0.14.5...v0.14.6
[0.14.5]: https://github.com/heyu-ai/openspectra/compare/v0.14.4...v0.14.5
[0.14.4]: https://github.com/heyu-ai/openspectra/compare/v0.14.3...v0.14.4
[0.14.3]: https://github.com/heyu-ai/openspectra/compare/v0.14.2...v0.14.3
[0.14.2]: https://github.com/heyu-ai/openspectra/compare/v0.14.1...v0.14.2
[0.14.1]: https://github.com/heyu-ai/openspectra/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/heyu-ai/openspectra/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/heyu-ai/openspectra/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/heyu-ai/openspectra/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/heyu-ai/openspectra/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/heyu-ai/openspectra/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/heyu-ai/openspectra/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/heyu-ai/openspectra/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/heyu-ai/openspectra/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/heyu-ai/openspectra/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/heyu-ai/openspectra/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/heyu-ai/openspectra/releases/tag/v0.4.0
[0.3.0]: https://github.com/heyu-ai/openspectra/releases/tag/v0.3.0
[0.2.1]: https://github.com/heyu-ai/openspectra/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/heyu-ai/openspectra/releases/tag/v0.2.0
[0.1.0]: https://github.com/heyu-ai/openspectra/releases/tag/v0.1.0
