//! Built-in workflow schema definitions and artifact status derivation.

use anyhow::Context;
use regex::Regex;
use std::sync::LazyLock;

static SCHEMA_NAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z][a-z0-9]*(-[a-z0-9]+)*$").unwrap());

#[derive(Debug, Clone, Copy)]
pub struct ArtifactDefinition {
    pub id: &'static str,
    pub output_path: &'static str,
    pub description: &'static str,
    pub deps: &'static [&'static str],
    pub instruction: &'static str,
    pub template: &'static str,
}

pub const PROPOSAL_DESCRIPTION: &str = r#"Initial proposal document outlining the change"#;

pub const PROPOSAL_INSTRUCTION: &str = r#"Create the proposal document that establishes WHY this change is needed.

Sections:
- **Why**: 1-2 sentences on the problem or opportunity. What problem does this solve? Why now?
- **What Changes**: Bullet list of changes. Be specific about new capabilities, modifications, or removals. Mark breaking changes with **BREAKING**.
- **Non-Goals** (optional): Scope exclusions and rejected approaches. If design.md will be created, Non-Goals belong there (in Goals/Non-Goals section) — leave this section empty or omit it. If design.md will be skipped, write Non-Goals here so rejected approaches and scope exclusions are recorded in a persistent artifact.
- **Capabilities**: Identify which specs will be created or modified:
  - **New Capabilities**: List capabilities being introduced. Each becomes a new `specs/<name>/spec.md`. Use kebab-case names (e.g., `user-auth`, `data-export`).
  - **Modified Capabilities**: List existing capabilities whose REQUIREMENTS are changing. Only include if spec-level behavior changes (not just implementation details). Each needs a delta spec file. Check `{{SPEC_DIR}}specs/` for existing spec names. Leave empty if no requirement changes.
- **Impact**: Affected code, APIs, dependencies, or systems.

IMPORTANT: The Capabilities section is critical. It creates the contract between
proposal and specs phases. Research existing specs before filling this in.
Each capability listed here will need a corresponding spec file.
The exact capability name becomes the `specs/<name>/` directory name —
the analyzer flags any capability without a matching spec file as Critical.

Keep it concise (1-2 pages). Focus on the "why" not the "how" -
implementation details belong in design.md.

This is the foundation - specs, design, and tasks all build on this.
"#;

pub const PROPOSAL_TEMPLATE: &str = r#"## Why

<!-- Explain the motivation for this change. What problem does this solve? Why now? -->

## What Changes

<!-- Describe what will change. Be specific about new capabilities, modifications, or removals. -->

## Non-Goals (optional)

<!-- Scope exclusions and rejected approaches. Required when design.md is skipped; optional otherwise. -->

## Capabilities

### New Capabilities

<!-- Capabilities being introduced. Replace <name> with kebab-case identifier (e.g., user-auth, data-export, api-rate-limiting). Each creates specs/<name>/spec.md -->

- `<name>`: <brief description of what this capability covers>

### Modified Capabilities

<!-- Existing capabilities whose REQUIREMENTS are changing (not just implementation).
     Only list here if spec-level behavior changes. Each needs a delta spec file.
     Use existing spec names from {{SPEC_DIR}}specs/. Leave empty if no requirement changes. -->

- `<existing-name>`: <what requirement is changing>

## Impact

<!-- Affected code, APIs, dependencies, systems -->
"#;

pub const DESIGN_DESCRIPTION: &str = r#"Technical design document with implementation details"#;

pub const DESIGN_INSTRUCTION: &str = r#"Create the design document that explains HOW to implement the change.

When to include design.md (create only if any apply):
- Cross-cutting change (multiple services/modules) or new architectural pattern
- New external dependency or significant data model changes
- Security, performance, or migration complexity
- Ambiguity that benefits from technical decisions before coding

Sections:
- **Context**: Background, current state, constraints, stakeholders
- **Design Source**: Include ONLY when the change originates from a visual design source (a Claude Design handoff, `.dc.html`, bundle, or design screenshot). Record the source (which `.dc.html` and when obtained), the local cache path under `.spectra/design-cache/` holding the original `.dc.html`, and a table of key visual values (exact px / hex / radius / spacing / icon names) read from it so apply can reproduce pixel-by-pixel. Omit entirely for changes with no visual design source.
- **Goals / Non-Goals**: What this design achieves and explicitly excludes. When the change is driven by a visual design, a Non-Goal MUST NOT be used to keep an element absent from the design; an element the design does not contain is to be removed, and any dependency this triggers is handled in this change or explicitly deferred to a documented follow-up change — never preserved by listing it as a Non-Goal.
- **Decisions**: Key technical choices with rationale (why X over Y?). Include alternatives considered for each decision.
- **Implementation Contract**: For any change that creates or modifies behavior beyond a trivial artifact-only edit, this section is REQUIRED. The contract describes the durable handoff to apply: name the observable behavior, interface or data shape, command output, error or failure mode, acceptance criteria, and explicit scope boundaries (what is in scope, what is out). The contract MUST NOT rely on source line numbers, and MUST NOT use file-path-only references as the sole way to identify required work — file paths are supporting context for behavior, never a substitute for it. Skip this section only when the change is purely artifact / documentation cleanup with no runtime, build, or tooling effect.
- **Risks / Trade-offs**: Known limitations, things that could go wrong. Format: [Risk] → Mitigation
- **Migration Plan**: Steps to deploy, rollback strategy (if applicable)
- **Open Questions**: Outstanding decisions or unknowns to resolve

Focus on architecture and approach, not line-by-line implementation.
Reference the proposal for motivation and specs for requirements.

Good design docs explain the "why" behind technical decisions.

Note: The analyzer cross-checks `###` decision headings against tasks.md.
Use descriptive heading text that will naturally appear in task descriptions.
"#;

pub const DESIGN_TEMPLATE: &str = r#"## Context

<!-- Background and current state -->

## Design Source

<!--
Include this section ONLY when the change originates from a visual design source
(a Claude Design handoff, .dc.html, bundle, or design screenshot). Omit it
entirely for changes with no visual design source — same conditional rule as the
Implementation Contract section below.

Record:
- Source: which .dc.html / handoff, and when it was obtained
- Cache: the local path under .spectra/design-cache/<change-name>/ that holds
  the original .dc.html (gitignored, never committed)
- Key values: a table of the exact px / hex / radius / spacing / icon names read
  from the .dc.html, so apply can reproduce the design pixel-by-pixel
-->

## Goals / Non-Goals

**Goals:**

<!-- What this design aims to achieve -->

**Non-Goals:**

<!-- What is explicitly out of scope -->

## Decisions

<!-- Key design decisions and rationale.

Each decision is a `###` heading; `spectra decisions` lists them across changes,
so the heading text is what a reader sees when scanning for a past decision.

When a decision replaces an earlier one, declare it directly under the heading:

    **Supersedes**: <change-name> / <decision heading>

Use the change name without its archive date prefix. The field is optional, and
supersession is never inferred — two decisions on the same subject stay
unrelated unless one of them says otherwise.
-->

## Implementation Contract

<!--
Required for changes that create or modify behavior. Skip only for pure
artifact / documentation cleanup with no runtime or tooling effect.

Cover the durable handoff to apply:
- Behavior: what an end user, caller, or operator observes once this change ships
- Interface / data shape: command names, function signatures, JSON shapes,
  IPC contracts, file formats — name them, do not reference line numbers
- Failure modes: error shapes, fallback behavior, what is intentionally
  silent vs. surfaced
- Acceptance criteria: how an implementer or reviewer can confirm the
  contract is satisfied (tests, CLI invocations, analyzer checks, manual
  verification)
- Scope boundaries: what is explicitly in scope and what is out — keeps
  apply from drifting into adjacent work

File paths are supporting context for locating the work; they are never
the contract itself.
-->

## Risks / Trade-offs

<!-- Known risks and trade-offs -->
"#;

pub const SPECS_DESCRIPTION: &str = r#"Detailed specifications for the change"#;

pub const SPECS_INSTRUCTION: &str = r#"Create specification files that define WHAT the system should do.

Create one spec file per capability listed in the proposal's Capabilities section.
- New capabilities: use the exact kebab-case name from the proposal (specs/<capability>/spec.md).
- Modified capabilities: use the existing spec folder name from {{SPEC_DIR}}specs/<capability>/ when creating the delta spec at specs/<capability>/spec.md.

Delta operations (use ## headers):
- **ADDED Requirements**: New capabilities
- **MODIFIED Requirements**: Changed behavior - MUST include full updated content
- **REMOVED Requirements**: Deprecated features - MUST include **Reason** and **Migration**
- **RENAMED Requirements**: Name changes only - use FROM:/TO: format

Purpose section (new capabilities only):
- A NEW capability's delta spec MUST begin with a top-level `## Purpose` section:
  1-3 English sentences describing what the capability is and why it exists.
  The text must not contain placeholder words such as TBD or TODO. Archive
  copies it into the newly created spec.
- Delta specs targeting EXISTING capabilities do not include a Purpose section.

Format requirements:
- Each requirement: `### Requirement: <name>` followed by description
- Use SHALL/MUST for normative requirements. Forbidden words (analyzer flags these): should, may, might, consider, possibly, TBD, TODO, ???, TKTK — replace with SHALL/SHALL NOT/MUST/MUST NOT.
- Each scenario: `#### Scenario: <name>` with WHEN/THEN format
- **CRITICAL**: Scenarios MUST use exactly 4 hashtags (`####`). Using 3 hashtags or bullets will fail silently.
- Every requirement MUST have at least one scenario.

MODIFIED requirements workflow:
1. Locate the existing requirement in {{SPEC_DIR}}specs/<capability>/spec.md
2. Copy the ENTIRE requirement block (from `### Requirement:` through all scenarios)
3. Paste under `## MODIFIED Requirements` and edit to reflect new behavior
4. Ensure header text matches exactly (whitespace-insensitive)

Common pitfall: Using MODIFIED with partial content loses detail at archive time.
If adding new concerns without changing existing behavior, use ADDED instead.

Example:
```
## ADDED Requirements

### Requirement: User can export data
The system SHALL allow users to export their data in CSV format.

#### Scenario: Successful export
- **WHEN** user clicks "Export" button
- **THEN** system downloads a CSV file with all user data

## REMOVED Requirements

### Requirement: Legacy export
**Reason**: Replaced by new export system
**Migration**: Use new export endpoint at /api/v2/export
```

Specs should be testable - each scenario is a potential test case.

Scenario subject rule:
A scenario describes an observable behavior contract. It does not describe a
visual property confined to the single surface being specified — corner radius,
padding, centering, dimensions, and spacing that affect only that surface belong
in the implementation rather than in a scenario.
The rendered class contract of a component reused across the application remains
a valid scenario subject, because that contract crosses its use sites.

Concrete examples (SBE — Specification by Example):

Scenarios can include `##### Example: <name>` blocks (5 hashtags) with concrete
GIVEN/WHEN/THEN data that illustrates the scenario with real values:

    #### Scenario: sort by relevance
    - **WHEN** user searches
    - **THEN** results appear sorted by score

    ##### Example: three items sorted
    - **GIVEN** items: A(score=0.9), B(score=0.3), C(score=0.7)
    - **WHEN** user searches for "test"
    - **THEN** results appear in order: A, C, B

For multiple test cases, use a table inside the example block:

    ##### Example: boundary cases
    | Input | Expected | Notes |
    |-------|----------|-------|
    | "" | error: empty query | empty string |
    | "a" | minimum 2 chars warning | too short |
    | "valid query" | results returned | normal case |

When to add examples:
- The scenario involves computed output (sorting, filtering, scoring, ranking)
- The scenario involves state transitions or data transformation
- The boundary behavior is non-obvious
- A table can replace 3+ separate scenarios

When to skip examples:
- Simple UI navigation flows (click button, see page)
- Straightforward CRUD with no computed logic
- The WHEN/THEN already contains concrete values

Examples are optional — the analyzer will suggest adding them for abstract scenarios
but will not block specs without examples.

Spec files MUST always be written in English regardless of project locale settings,
because they use normative language (SHALL/MUST/WHEN/THEN).
"#;

pub const SPECS_TEMPLATE: &str = r#"## ADDED Requirements

### Requirement: <!-- requirement name -->

<!-- requirement text -->

#### Scenario: <!-- scenario name -->

- **WHEN** <!-- condition -->
- **THEN** <!-- expected outcome -->

<!-- Optional: add concrete examples when the scenario involves data transformation,
     ordering, filtering, scoring, or state transitions. Skip for simple UI flows. -->

##### Example: <!-- example name (optional) -->

- **GIVEN** <!-- concrete test data with real values -->
- **WHEN** <!-- specific input -->
- **THEN** <!-- specific expected output -->

<!-- For multiple test cases, use a table instead:

##### Example: <!-- example name -->

| Input | Expected Output | Notes |
| ----- | --------------- | ----- |
| ...   | ...             | ...   |

-->
"#;

pub const TASKS_DESCRIPTION: &str = r#"Implementation checklist with trackable tasks"#;

pub const TASKS_INSTRUCTION: &str = r#"Create the task list that breaks down the implementation work.

**IMPORTANT: Follow the template below exactly.** The apply phase parses
checkbox format to track progress. Tasks not using `- [ ]` won't be tracked.

Guidelines:
- Group related tasks under ## numbered headings
- Each task MUST be a checkbox: `- [ ] X.Y Task description`
- Use the instructions JSON `locale` for human-readable task group headings
  and task descriptions.
- Preserve machine-readable syntax and technical tokens exactly: markdown
  headings, checkbox markers, task numbers, `[P]` markers, file paths,
  symbol names, commands, API names, and code identifiers MUST NOT be
  translated or localized.
- Tasks should be small enough to complete in one session
- Order tasks by dependency (what must be done first?)
- **Behavior + verification (REQUIRED for every non-trivial task):**
  - Each task MUST state the behavior or contract being delivered — what is
    observably true when the task is complete (user-visible behavior, generated
    artifact contract, CLI/IPC output, or tool behavior). "Edit file X" is
    NOT a behavior; it is supporting context for locating the work.
  - Each task MUST also state how completion is verified — a test name, a
    CLI invocation, an analyzer check, a manual assertion, or a content
    review on a generated artifact. A task without a verification target
    is not a valid task.
  - File paths MAY appear in a task description, but only as locator
    context. The task SHALL still state the behavior or contract on top
    of any file path it mentions.
  - File-edit-only tasks (e.g. "Update file X to handle Y") are invalid
    unless they also describe the resulting behavior and how it is
    verified.
- Cross-referencing (analyzer checks these):
  - Every `### Requirement:` name from specs MUST appear as a case-insensitive substring in at least one task description
  - If design.md exists, every `###` heading from design.md should be referenced in at least one task description

Example:
```
## 1. Setup

- [ ] 1.1 Create new module structure
- [ ] 1.2 Add dependencies to package.json

## 2. Core Implementation

- [ ] 2.1 Implement data export function
- [ ] 2.2 Add CSV formatting utilities
```

Reference specs for what needs to be built. If design.md exists, reference it for how to build it.
Each task should be verifiable - you know when it's done.
"#;

pub const TASKS_TEMPLATE: &str = r#"<!--
Each task description MUST state:
- the behavior or contract being delivered (what is observably true when the
  task is complete), and
- the verification target that proves completion (test, CLI invocation,
  analyzer check, manual assertion, or content review).

File paths are supporting context for locating the work, never the task
itself. "Edit file X" is not a valid task — it is missing both behavior and
verification.
-->

## 1. <!-- Task Group Name -->

- [ ] 1.1 <!-- Behavior/contract delivered + verification target -->
- [ ] 1.2 <!-- Behavior/contract delivered + verification target -->

## 2. <!-- Task Group Name -->

- [ ] 2.1 <!-- Behavior/contract delivered + verification target -->
- [ ] 2.2 <!-- Behavior/contract delivered + verification target -->
"#;

pub const ARTIFACTS: [ArtifactDefinition; 4] = [
    ArtifactDefinition {
        id: "proposal",
        output_path: "proposal.md",
        description: PROPOSAL_DESCRIPTION,
        deps: &[],
        instruction: PROPOSAL_INSTRUCTION,
        template: PROPOSAL_TEMPLATE,
    },
    ArtifactDefinition {
        id: "design",
        output_path: "design.md",
        description: DESIGN_DESCRIPTION,
        deps: &["proposal"],
        instruction: DESIGN_INSTRUCTION,
        template: DESIGN_TEMPLATE,
    },
    ArtifactDefinition {
        id: "specs",
        output_path: "specs/**/*.md",
        description: SPECS_DESCRIPTION,
        deps: &["proposal"],
        instruction: SPECS_INSTRUCTION,
        template: SPECS_TEMPLATE,
    },
    ArtifactDefinition {
        id: "tasks",
        output_path: "tasks.md",
        description: TASKS_DESCRIPTION,
        deps: &["specs"],
        instruction: TASKS_INSTRUCTION,
        template: TASKS_TEMPLATE,
    },
];

pub fn artifacts() -> &'static [ArtifactDefinition] {
    &ARTIFACTS
}

pub const SCHEMA_NAME: &str = "spec-driven";
pub const APPLY_REQUIRES: &[&str] = &["tasks"];

/// Source label the oracle reports for the built-in schema in
/// `spectra schemas`. `spec-driven` ships inside the binary ("package"), as
/// opposed to project-level schema files ("project"). Pinned against the
/// oracle — see docs/reverse-engineering/schemas.md.
pub const SCHEMA_SOURCE: &str = "package";

/// One-line schema description shown by `spectra schemas`. Pinned byte-for-byte
/// against the oracle. The `→`-separated list is the recommended *authoring*
/// order (proposal → specs → design → tasks), which deliberately differs from
/// `ARTIFACTS`' dependency-definition order (proposal, design, specs, tasks).
pub const SCHEMA_DESCRIPTION: &str =
    "Default OpenSpec workflow - proposal → specs → tasks (design optional)";

/// Artifact ids in the workflow order the oracle lists for `spectra schemas`
/// (proposal → specs → design → tasks). Kept as its own constant — not derived
/// from `ARTIFACTS` — because the listing mirrors the authoring sequence
/// encoded in `SCHEMA_DESCRIPTION`, not the artifact-definition order. A unit
/// test asserts this stays a permutation of the `ARTIFACTS` id set so a future
/// artifact addition can't silently desync the two.
pub const SCHEMA_ARTIFACT_ORDER: &[&str] = &["proposal", "specs", "design", "tasks"];

/// A workflow schema as reported by `spectra schemas`. Field declaration order
/// matches the oracle's `--json` output (alphabetical: artifacts, description,
/// name, source), so `serde` serializes it byte-for-byte against the golden
/// without needing `serde_json::Value`'s BTreeMap sorting.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SchemaListing {
    pub artifacts: Vec<String>,
    pub description: Option<String>,
    pub name: String,
    pub source: String,
}

/// Return whether `name` belongs to this module's private replacement
/// protocol. These directories must never become user-visible schemas, even
/// when a failed cleanup leaves one behind.
fn is_transient_schema_dir(name: &str) -> bool {
    let Some(rest) = name.strip_prefix('.') else {
        return false;
    };
    [".stage-", ".backup-"].iter().any(|marker| {
        rest.rsplit_once(marker).is_some_and(|(target, suffix)| {
            !target.is_empty()
                && !suffix.is_empty()
                && suffix
                    .split('-')
                    .all(|component| !component.is_empty() && component.parse::<u64>().is_ok())
        })
    })
}

/// 列出 `dir` 底下含 `schema.yaml` 的 schema 目錄名稱（依名稱排序）。
///
/// `schema_yaml_present` 決定什麼算「有 `schema.yaml`」：validate 系列用
/// `Path::is_file`；`schemas` 列表用 `Path::exists`，因為 oracle 3.0.0 連
/// `schema.yaml` 是目錄的 schema 都列出（#226）。
fn schema_directory_names(
    dir: &std::path::Path,
    schema_yaml_present: fn(&std::path::Path) -> bool,
) -> anyhow::Result<Vec<String>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut names = Vec::new();
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if is_transient_schema_dir(&name) || !entry.path().is_dir() {
            continue;
        }
        if schema_yaml_present(&entry.path().join("schema.yaml")) {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// Enumerate project schema directory names without parsing their contents.
///
/// Validation callers need malformed schemas too, so discovery is deliberately
/// based only on the presence of `schema.yaml`.
pub fn project_schema_names(cfg: &crate::Config) -> anyhow::Result<Vec<String>> {
    schema_directory_names(
        &cfg.root.join(&cfg.spec_dir).join("schemas"),
        std::path::Path::is_file,
    )
}

/// `schemas` 列表的 `artifacts`：oracle 3.0.0 不驗證 schema，只把 `schema.yaml`
/// 讀成一般 YAML 值，取頂層 `artifacts` 序列中每個 mapping 的字串 `id`（依檔案順序，
/// 重複照列）。非字串的 `id`、不是 mapping 的項目、沒有 `id` 的項目都略過；讀檔或
/// 解析失敗（目錄、非 UTF-8、語法錯、多份文件、BOM）、頂層不是 mapping、`artifacts`
/// 不是序列時一律是 `[]`。見 `docs/reverse-engineering/schemas.md`「Schemas that
/// fail to load」（#226）。
fn listed_artifact_ids(schema_dir: &std::path::Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(schema_dir.join("schema.yaml")) else {
        return Vec::new();
    };
    let Ok(value) = serde_yaml::from_str::<serde_yaml::Value>(&text) else {
        return Vec::new();
    };
    value
        .get("artifacts")
        .and_then(serde_yaml::Value::as_sequence)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.get("id")?.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// `spectra schemas` 所列出的 schema。沒有專案設定時，僅回傳內建 schema。
///
/// 專案裡與內建同名（`spec-driven`／`no-spec`）的 schema 會嚴格載入：載入失敗時
/// 整個列表失敗、回傳 `load` 的錯誤（依內建順序，先檢查 `spec-driven`）；合法時
/// 在內建的位置原地取代，`source` 仍是 `package`，`name` 與 `description` 取自
/// 檔案。與 oracle 3.0.0 相同（#226，owner 裁決 2026-09-29）。
pub fn schemas(cfg: Option<&crate::Config>) -> anyhow::Result<Vec<SchemaListing>> {
    const BUILTIN_NAMES: [&str; 2] = [SCHEMA_NAME, NO_SPEC_SCHEMA_NAME];

    fn from_dir(dir: &std::path::Path, source: SchemaSource) -> Vec<SchemaListing> {
        let mut listings = Vec::new();
        for name in schema_directory_names(dir, std::path::Path::exists).unwrap_or_default() {
            let schema_dir = dir.join(&name);
            if BUILTIN_NAMES.contains(&name.as_str()) {
                // 專案層的同名 schema 由下方的內建迴圈處理。使用者層的同名 schema
                // 未對 oracle 探測，維持原行為：能完整載入才列出並取代內建項目。
                if source == SchemaSource::Project
                    || ResolvedSchema::load(&schema_dir, &name).is_err()
                {
                    continue;
                }
            }
            listings.push(SchemaListing {
                artifacts: listed_artifact_ids(&schema_dir),
                description: None,
                name,
                source: source.to_string(),
            });
        }
        listings
    }

    let mut listings = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut overrides = std::collections::HashMap::new();
    if let Some(cfg) = cfg {
        let project_dir = cfg.root.join(&cfg.spec_dir).join("schemas");
        for name in BUILTIN_NAMES {
            let schema_dir = project_dir.join(name);
            if !schema_dir.join("schema.yaml").exists() {
                continue;
            }
            let schema = ResolvedSchema::load(&schema_dir, name)?;
            seen.insert(name.to_string());
            overrides.insert(
                name,
                SchemaListing {
                    artifacts: listed_artifact_ids(&schema_dir),
                    description: listed_description(&schema_dir),
                    name: schema.name,
                    source: SCHEMA_SOURCE.to_string(),
                },
            );
        }
        for listing in from_dir(&project_dir, SchemaSource::Project) {
            seen.insert(listing.name.clone());
            listings.push(listing);
        }
    }
    if let Some(user_dir) = user_schemas_dir() {
        for listing in from_dir(&user_dir, SchemaSource::User) {
            if seen.insert(listing.name.clone()) {
                listings.push(listing);
            }
        }
    }
    // 內建 schema 排在最前面、依 spec-driven、no-spec 的順序（oracle 3.0.0）；
    // 專案層的合法同名 schema 在原位取代；使用者層的同名 schema 則列在後面、
    // 不重複列出內建項目。
    let mut builtins = Vec::new();
    for name in BUILTIN_NAMES {
        if let Some(listing) = overrides.remove(name) {
            builtins.push(listing);
        } else if seen.insert(name.to_string()) {
            let schema = ResolvedSchema::builtin_named(name).expect("known built-in");
            builtins.push(SchemaListing {
                artifacts: schema.artifact_order,
                description: Some(schema.description),
                name: schema.name,
                source: SCHEMA_SOURCE.to_string(),
            });
        }
    }
    builtins.extend(listings);
    Ok(builtins)
}

/// 合法的同名 schema 取代內建項目時的 `description`：檔案裡的字串原樣保留
/// （`''` 仍是 `Some("")`），沒有或是 `null` 時為 `None`（oracle 3.0.0）。
fn listed_description(schema_dir: &std::path::Path) -> Option<String> {
    let text = std::fs::read_to_string(schema_dir.join("schema.yaml")).ok()?;
    let value = serde_yaml::from_str::<serde_yaml::Value>(&text).ok()?;
    value.get("description")?.as_str().map(str::to_owned)
}

/// Where a [`ResolvedSchema`] came from: the built-in `spec-driven` workflow
/// shipped inside the binary ("package"), or a `<spec_dir>/schemas/<name>/`
/// directory loaded from a project ("project"). Mirrors [`SCHEMA_SOURCE`]'s
/// two oracle-observed values, but as an enum rather than a string constant
/// since [`ResolvedSchema`] must represent either case at runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaSource {
    Package,
    Project,
    User,
    /// `schemas/<name>/` inside a linked preset collection (see [`crate::presets`]).
    Preset,
}

impl std::fmt::Display for SchemaSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Package => f.write_str("package"),
            Self::Project => f.write_str("project"),
            Self::User => f.write_str("user"),
            Self::Preset => f.write_str("preset"),
        }
    }
}

/// Owned counterpart to [`ArtifactDefinition`]: identical shape, but with
/// `String` fields so it can hold data loaded at runtime from a project's
/// `schema.yaml` (issue #126), not just the compiled-in `&'static str`
/// constants.
#[derive(Debug, Clone)]
pub struct ResolvedArtifact {
    pub id: String,
    pub output_path: String,
    pub description: String,
    pub deps: Vec<String>,
    /// schema.yaml 可省略（oracle 3.0.0 接受，`instructions --json` 輸出 `null`）。
    pub instruction: Option<String>,
    pub template: String,
    pub template_name: String,
}

/// A fully resolved workflow schema: either the built-in `spec-driven`
/// workflow (via [`ResolvedSchema::builtin`]) or a project's custom schema
/// loaded from `<spec_dir>/schemas/<name>/schema.yaml` (via
/// [`ResolvedSchema::load`]). Every consumer that used to reach for the
/// static `ARTIFACTS`/`SCHEMA_NAME`/etc. constants now takes a
/// `&ResolvedSchema` instead, so it can run against either source uniformly.
#[derive(Debug, Clone)]
pub struct ResolvedSchema {
    pub name: String,
    pub source: SchemaSource,
    pub description: String,
    pub artifacts: Vec<ResolvedArtifact>,
    pub artifact_order: Vec<String>,
    pub apply_requires: Vec<String>,
    /// `apply.instruction`；schema.yaml 可省略（oracle 3.0.0 接受並在 JSON 省略該 key，W7g 探測 q03／#225）。
    pub apply_instruction: Option<String>,
    /// `apply.tracks`：apply 模式讀 task 的檔案（相對 change 目錄）。沒有時 apply 不計 task、
    /// 只要 required artifact 齊全就是 `ready`（oracle 3.0.0，探測 p37／p38）。
    pub apply_tracks: Option<String>,
}

/// 兩個內建 schema 的 `apply.tracks`（oracle 3.0.0 的 `schema fork` 寫出 `tracks: tasks.md`；
/// `no-spec` 的 0／部分／全部完成 task 對應 blocked／ready／all_done，探測 p38b）。
const BUILTIN_APPLY_TRACKS: &str = "tasks.md";

impl ResolvedSchema {
    /// Wrap the compiled-in `spec-driven` workflow as a [`ResolvedSchema`].
    pub fn builtin() -> Self {
        Self {
            name: SCHEMA_NAME.to_string(),
            source: SchemaSource::Package,
            description: SCHEMA_DESCRIPTION.to_string(),
            artifacts: ARTIFACTS
                .iter()
                .map(|a| ResolvedArtifact {
                    id: a.id.to_string(),
                    output_path: a.output_path.to_string(),
                    description: a.description.to_string(),
                    deps: a.deps.iter().map(|d| d.to_string()).collect(),
                    instruction: Some(a.instruction.to_string()),
                    template: a.template.to_string(),
                    template_name: match a.id {
                        "specs" => "spec.md".to_string(),
                        _ => a.output_path.to_string(),
                    },
                })
                .collect(),
            artifact_order: SCHEMA_ARTIFACT_ORDER
                .iter()
                .map(|s| s.to_string())
                .collect(),
            apply_requires: APPLY_REQUIRES.iter().map(|s| s.to_string()).collect(),
            apply_instruction: Some(crate::instructions::APPLY_INSTRUCTION.to_string()),
            apply_tracks: Some(BUILTIN_APPLY_TRACKS.to_string()),
        }
    }
}

/// oracle 3.0.0 的第二個內建 schema。文字由 `scripts/capture-schemas.py` 擷取，
/// 不要手改 asset。
pub const NO_SPEC_SCHEMA_NAME: &str = "no-spec";
const NO_SPEC_JSON: &str = include_str!("../assets/schemas/no-spec-3.0.0.json");

/// `capture-schemas.py` 產生的 asset 形狀。
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapturedSchema {
    name: String,
    description: String,
    artifact_order: Vec<String>,
    apply_requires: Vec<String>,
    apply_instruction: String,
    artifacts: Vec<CapturedArtifact>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapturedArtifact {
    id: String,
    output_path: String,
    description: String,
    deps: Vec<String>,
    instruction: String,
    template: String,
}

impl CapturedSchema {
    fn into_resolved(self) -> ResolvedSchema {
        ResolvedSchema {
            name: self.name,
            source: SchemaSource::Package,
            description: self.description,
            artifacts: self
                .artifacts
                .into_iter()
                .map(|a| ResolvedArtifact {
                    template_name: a.output_path.clone(),
                    id: a.id,
                    output_path: a.output_path,
                    description: a.description,
                    deps: a.deps,
                    instruction: Some(a.instruction),
                    template: a.template,
                })
                .collect(),
            artifact_order: self.artifact_order,
            apply_requires: self.apply_requires,
            apply_instruction: Some(self.apply_instruction),
            apply_tracks: Some(BUILTIN_APPLY_TRACKS.to_string()),
        }
    }
}

static NO_SPEC: LazyLock<ResolvedSchema> = LazyLock::new(|| {
    serde_json::from_str::<CapturedSchema>(NO_SPEC_JSON)
        .expect("no-spec asset is generated by capture-schemas.py and must parse")
        .into_resolved()
});

impl ResolvedSchema {
    /// 名稱對應的內建（package）schema；`spec-driven` 與 `no-spec` 以外回 `None`。
    pub fn builtin_named(name: &str) -> Option<Self> {
        match name {
            SCHEMA_NAME => Some(Self::builtin()),
            NO_SPEC_SCHEMA_NAME => Some(NO_SPEC.clone()),
            _ => None,
        }
    }
}

fn reject_path_traversal(path: &str, field: &str) -> anyhow::Result<()> {
    if let Some(problem) = path_escape_problem(path) {
        anyhow::bail!("schema {field} '{path}' {problem}");
    }
    Ok(())
}

/// 路徑會離開它所屬的目錄時回傳原因（絕對路徑或含 `..`）。
fn path_escape_problem(path: &str) -> Option<&'static str> {
    let p = std::path::Path::new(path);
    if p.is_absolute() {
        return Some("must be a relative path");
    }
    p.components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
        .then_some("must not contain '..'")
}
fn artifact_dependency_cycle(artifacts: &[ResolvedArtifact]) -> Option<Vec<String>> {
    fn visit(
        index: usize,
        artifacts: &[ResolvedArtifact],
        indices: &std::collections::HashMap<&str, usize>,
        states: &mut [u8],
        stack: &mut Vec<usize>,
    ) -> Option<Vec<String>> {
        states[index] = 1;
        stack.push(index);
        for dependency in &artifacts[index].deps {
            let dependency_index = indices[dependency.as_str()];
            match states[dependency_index] {
                0 => {
                    if let Some(cycle) = visit(dependency_index, artifacts, indices, states, stack)
                    {
                        return Some(cycle);
                    }
                }
                1 => {
                    let start = stack
                        .iter()
                        .position(|candidate| *candidate == dependency_index)
                        .expect("a visiting dependency is present in the DFS stack");
                    let mut cycle = stack[start..]
                        .iter()
                        .map(|cycle_index| artifacts[*cycle_index].id.clone())
                        .collect::<Vec<_>>();
                    cycle.push(artifacts[dependency_index].id.clone());
                    return Some(cycle);
                }
                _ => {}
            }
        }
        stack.pop();
        states[index] = 2;
        None
    }

    let indices = artifacts
        .iter()
        .enumerate()
        .map(|(index, artifact)| (artifact.id.as_str(), index))
        .collect::<std::collections::HashMap<_, _>>();
    let mut states = vec![0; artifacts.len()];
    let mut stack = Vec::new();
    for index in 0..artifacts.len() {
        if states[index] == 0 {
            if let Some(cycle) = visit(index, artifacts, &indices, &mut states, &mut stack) {
                return Some(cycle);
            }
        }
    }
    None
}

impl ResolvedSchema {
    /// Load a custom schema from `<schema_dir>/schema.yaml`, reading each
    /// artifact's `template:` filename from `<schema_dir>/templates/`.
    ///
    /// `dir_name` is accepted for parity with the load-site convention (the
    /// directory name used to locate `schema_dir`) but is not itself read —
    /// the schema's display `name` comes from the YAML's own `name:` field,
    /// which need not match the directory name.
    ///
    /// 錯誤訊息與檢查順序對齊 oracle 3.0.0（`docs/reverse-engineering/schema.md`）：
    /// 讀檔或反序列化失敗 → `Schema parse error: …`（serde_yaml 原文）；之後依序
    /// 重複 id、未知 `requires`、未知 `apply.requires`、循環依賴 → `Invalid schema: …`，
    /// 只回報第一個問題。oracle 沒有的路徑檢查（template／generates 離開所屬目錄）
    /// 排在最後，所以 oracle 會拒絕的 schema 一律得到與 oracle 相同的訊息。
    pub fn load(schema_dir: &std::path::Path, _dir_name: &str) -> anyhow::Result<Self> {
        let yaml_path = schema_dir.join("schema.yaml");
        let yaml_text = std::fs::read_to_string(&yaml_path).map_err(|error| {
            anyhow::anyhow!(
                "Schema parse error: Failed to read {}: {error}",
                yaml_path.display()
            )
        })?;
        let raw: SchemaYaml = serde_yaml::from_str(&yaml_text)
            .map_err(|error| anyhow::anyhow!("Schema parse error: {error}"))?;

        let mut seen_artifact_ids = std::collections::HashSet::new();
        if !raw
            .artifacts
            .iter()
            .all(|artifact| seen_artifact_ids.insert(artifact.id.as_str()))
        {
            anyhow::bail!("Invalid schema: Duplicate artifact IDs");
        }
        for artifact in &raw.artifacts {
            if let Some(dep) = artifact
                .requires
                .iter()
                .find(|dep| !seen_artifact_ids.contains(dep.as_str()))
            {
                anyhow::bail!(
                    "Invalid schema: Artifact '{}' requires unknown artifact '{dep}'",
                    artifact.id
                );
            }
        }
        if let Some(apply) = &raw.apply {
            if let Some(req) = apply
                .requires
                .iter()
                .find(|req| !seen_artifact_ids.contains(req.as_str()))
            {
                anyhow::bail!("Invalid schema: Apply phase requires unknown artifact '{req}'");
            }
        }

        let mut artifacts = raw
            .artifacts
            .into_iter()
            .map(|a| ResolvedArtifact {
                id: a.id,
                output_path: a.generates,
                description: a.description,
                deps: a.requires,
                instruction: a.instruction,
                template: String::new(),
                template_name: a.template,
            })
            .collect::<Vec<_>>();
        if artifact_dependency_cycle(&artifacts).is_some() {
            anyhow::bail!("Invalid schema: Schema contains circular dependencies");
        }

        // 刻意分歧（owner 裁決 D11-1、D11-7）：oracle 接受並讀寫 schema 目錄外的
        // template，generates 也原樣帶進 change 目錄外；兩者都以安全為由拒絕。
        for artifact in &artifacts {
            for (field, path) in [
                ("template", &artifact.template_name),
                ("generates", &artifact.output_path),
            ] {
                if let Some(problem) = path_escape_problem(path) {
                    anyhow::bail!(
                        "Invalid schema: Artifact '{}' {field} '{path}' {problem}",
                        artifact.id
                    );
                }
            }
        }

        let templates_dir = schema_dir.join("templates");
        for artifact in &mut artifacts {
            let template_path = templates_dir.join(&artifact.template_name);
            if template_path.is_file() {
                artifact.template = std::fs::read_to_string(&template_path)
                    .with_context(|| format!("reading template {}", template_path.display()))?;
            }
        }

        let artifact_order = artifacts.iter().map(|a| a.id.clone()).collect();
        // oracle 3.0.0：沒有 `apply` 時 apply 階段要求全部 artifact（探測 q01：
        // `instructions apply` 列出 a、b 兩個 missing artifact），且沒有 tracks／instruction。
        let (apply_requires, apply_tracks, apply_instruction) = match raw.apply {
            Some(apply) => (apply.requires, apply.tracks, apply.instruction),
            None => (artifacts.iter().map(|a| a.id.clone()).collect(), None, None),
        };

        Ok(Self {
            name: raw.name,
            source: SchemaSource::Project,
            description: raw.description.unwrap_or_default(),
            artifacts,
            artifact_order,
            apply_requires,
            apply_instruction,
            apply_tracks,
        })
    }
}

/// `<spec_dir>/schemas/<name>/schema.yaml` 的序列化與反序列化結構，與 oracle 3.0.0
/// 的模型相同（SPEC §2.8）：`version` 必填（只檢查型別），`description`、artifact 的
/// `instruction`、整個 `apply` 可省略，未知欄位忽略。欄位宣告順序就是 serde 回報
/// 「第一個缺少的欄位」的順序，也是內建 schema fork 時寫出的順序。
#[derive(serde::Deserialize, serde::Serialize)]
struct SchemaYaml {
    name: String,
    version: u32,
    #[serde(default)]
    description: Option<String>,
    artifacts: Vec<SchemaYamlArtifact>,
    #[serde(default)]
    apply: Option<SchemaYamlApply>,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct SchemaYamlArtifact {
    id: String,
    generates: String,
    description: String,
    template: String,
    #[serde(default)]
    instruction: Option<String>,
    #[serde(default)]
    requires: Vec<String>,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct SchemaYamlApply {
    requires: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tracks: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    instruction: Option<String>,
}

/// Resolve which schema a command should run under, loading a custom schema
/// from disk instead of rejecting it (replacing [`require_supported`]'s
/// reject-everything-but-built-in behavior for callers that can act on a
/// [`ResolvedSchema`]).
///
/// Resolution order matches `require_supported` exactly: `--schema` >
/// the change's own `.openspec.yaml` `schema:` > `<spec_dir>/config.yaml`'s
/// `schema:` > the built-in. See `require_supported`'s doc comment for the
/// full probed rationale behind that order.
pub fn user_schemas_dir() -> Option<std::path::PathBuf> {
    resolve_user_schemas_dir(
        cfg!(target_os = "macos"),
        std::env::var_os("HOME").as_deref(),
        std::env::var_os("XDG_DATA_HOME").as_deref(),
    )
}

/// The per-user data folder OpenSpec keeps its state in (`.../openspec`): the
/// parent of [`user_schemas_dir`], so both follow the same platform rules.
/// Downloaded preset collections live under `<this>/presets`.
pub fn global_data_dir() -> Option<std::path::PathBuf> {
    user_schemas_dir()?
        .parent()
        .map(std::path::Path::to_path_buf)
}

/// Pure resolver behind [`user_schemas_dir`], matching [`crate::global_config`]'s
/// platform rules (#232, probed against oracle 3.0.0): on macOS the oracle
/// always uses `$HOME/Library/Application Support/openspec/schemas` and ignores
/// `XDG_DATA_HOME`; elsewhere an absolute `XDG_DATA_HOME` wins over the
/// `$HOME/.local/share` fallback.
fn resolve_user_schemas_dir(
    macos_layout: bool,
    home: Option<&std::ffi::OsStr>,
    xdg_data_home: Option<&std::ffi::OsStr>,
) -> Option<std::path::PathBuf> {
    let home = home.filter(|h| !h.is_empty());
    let data_dir = if macos_layout {
        std::path::Path::new(home?).join("Library/Application Support")
    } else {
        match xdg_data_home
            .filter(|x| !x.is_empty())
            .map(std::path::Path::new)
            .filter(|x| x.is_absolute())
        {
            Some(xdg) => xdg.to_path_buf(),
            None => std::path::Path::new(home?).join(".local/share"),
        }
    };
    Some(data_dir.join("openspec/schemas"))
}

/// `schema which` 的結果（oracle 3.0.0）：依優先序列出這個 schema 存在的所有位置，
/// `resolved` 是第一個來源，沒有任何來源時為 `None`。
#[derive(Debug, Clone, serde::Serialize)]
pub struct SchemaWhich {
    pub name: String,
    pub resolved: Option<String>,
    pub sources: Vec<SchemaWhichSource>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SchemaWhichSource {
    pub path: String,
    pub source: String,
}

/// 專案 → 使用者 → 內建，只要 `schema.yaml` 存在就算（不驗證內容）。內建來源只有
/// `spec-driven` 會出現：oracle 對 `no-spec` 回 `resolved: null`（已 probe 的怪癖）。
pub fn which_sources(cfg: Option<&crate::Config>, name: &str) -> SchemaWhich {
    let mut sources = Vec::new();
    if let Some(cfg) = cfg {
        let path = cfg
            .root
            .join(&cfg.spec_dir)
            .join("schemas")
            .join(name)
            .join("schema.yaml");
        if path.is_file() {
            sources.push(SchemaWhichSource {
                path: path.display().to_string(),
                source: "project".to_string(),
            });
        }
    }
    if let Some(path) = user_schemas_dir().map(|dir| dir.join(name).join("schema.yaml")) {
        if path.is_file() {
            sources.push(SchemaWhichSource {
                path: path.display().to_string(),
                source: "user".to_string(),
            });
        }
    }
    if name == SCHEMA_NAME {
        sources.push(SchemaWhichSource {
            path: "(embedded in binary)".to_string(),
            source: "built-in".to_string(),
        });
    }
    SchemaWhich {
        name: name.to_string(),
        resolved: sources.first().map(|s| s.source.clone()),
        sources,
    }
}

/// 名稱對應的專案或使用者層 schema 目錄與來源（專案優先）；兩處都沒有時為 `None`。
///
/// oracle 3.0.0：目錄裡只要有名為 `schema.yaml` 的項目就算找到，即使它是目錄——
/// 之後讀檔才失敗（`Schema parse error: Failed to read …: Is a directory`，探測 p05）。
fn custom_schema_dir(
    cfg: &crate::Config,
    name: &str,
) -> Option<(std::path::PathBuf, SchemaSource)> {
    let project_dir = cfg.root.join(&cfg.spec_dir).join("schemas").join(name);
    if project_dir.join("schema.yaml").exists() {
        return Some((project_dir, SchemaSource::Project));
    }
    let user_dir = user_schemas_dir()?.join(name);
    user_dir
        .join("schema.yaml")
        .exists()
        .then_some((user_dir, SchemaSource::User))
}

pub fn resolve_schema(
    cfg: &crate::Config,
    explicit: Option<&str>,
    change: Option<&crate::change::Change>,
) -> anyhow::Result<ResolvedSchema> {
    // A change that records a preset runs that preset's schema (probed against
    // OpenSpec 2.4.0: it beats a same-named project schema). Only `--schema`
    // outranks it.
    if let (None, Some(change)) = (explicit, change) {
        if let Some(preset) = crate::presets::preset_for_change(cfg, change)? {
            return preset.load_schema();
        }
    }
    let name = explicit
        .map(str::to_string)
        .or_else(|| change.and_then(|change| change.metadata.schema.clone()))
        .or_else(|| configured_schema_name(cfg))
        .unwrap_or_else(|| SCHEMA_NAME.to_string());
    if is_transient_schema_dir(&name) {
        return Err(anyhow::anyhow!(
            "Schema not found: Schema '{name}' not found in project, user, or built-in locations"
        ));
    }

    if let Some((dir, source)) = custom_schema_dir(cfg, &name) {
        let mut schema = ResolvedSchema::load(&dir, &name)?;
        schema.source = source;
        return Ok(schema);
    }
    if let Some(schema) = ResolvedSchema::builtin_named(&name) {
        return Ok(schema);
    }
    Err(anyhow::anyhow!(
        "Schema not found: Schema '{name}' not found in project, user, or built-in locations"
    ))
}

/// `schema validate` 成功時的結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaValidation {
    /// 名稱參數（目錄名），不是 YAML 的 `name:`（oracle 3.0.0，探測 p04 name-mismatch）。
    pub name: String,
    pub artifact_count: usize,
    /// 缺檔或空檔的 template（刻意分歧 D11-2：oracle 無聲接受，這裡照樣接受但警告）。
    pub warnings: Vec<String>,
}

/// 驗證一個 schema，解析方式與其他指令相同（專案 → 使用者 → 內建）。失敗時的錯誤
/// 訊息就是 oracle 的 `<ERR>`：`Schema not found: …`、`Schema parse error: …` 或
/// `Invalid schema: …`，只回報第一個問題。
pub fn validate_schema(cfg: &crate::Config, name: &str) -> anyhow::Result<SchemaValidation> {
    let schema = resolve_schema(cfg, Some(name), None)?;
    let warnings = match custom_schema_dir(cfg, name) {
        Some((dir, _)) => template_warnings(&dir, &schema),
        None => Vec::new(),
    };
    Ok(SchemaValidation {
        name: name.to_string(),
        artifact_count: schema.artifacts.len(),
        warnings,
    })
}

/// 每個 template 檔不存在或為 0 byte 時的警告，依 artifact 順序；同一個檔案只報一次。
fn template_warnings(schema_dir: &std::path::Path, schema: &ResolvedSchema) -> Vec<String> {
    let templates_dir = schema_dir.join("templates");
    let mut seen = std::collections::HashSet::new();
    schema
        .artifacts
        .iter()
        .filter(|artifact| seen.insert(artifact.template_name.as_str()))
        .filter_map(|artifact| {
            let path = templates_dir.join(&artifact.template_name);
            let state = match std::fs::metadata(&path) {
                Ok(metadata) if metadata.is_file() && metadata.len() == 0 => "empty",
                Ok(metadata) if metadata.is_file() => return None,
                _ => "missing",
            };
            Some(format!(
                "Template '{}' for artifact '{}' is {state}",
                artifact.template_name, artifact.id
            ))
        })
        .collect()
}

pub fn init_schema(
    cfg: &crate::Config,
    name: &str,
    description: Option<&str>,
    artifacts: &[String],
    set_default: bool,
    force: bool,
) -> anyhow::Result<ForkOutcome> {
    if !SCHEMA_NAME_RE.is_match(name) {
        anyhow::bail!("schema name '{name}' must be kebab-case");
    }

    let schema = resolve_schema(cfg, Some(SCHEMA_NAME), None)?;
    let requested = artifacts
        .iter()
        .cloned()
        .collect::<std::collections::HashSet<_>>();
    if !requested.is_empty() {
        let known = schema
            .artifacts
            .iter()
            .map(|artifact| artifact.id.as_str())
            .collect::<std::collections::HashSet<_>>();
        if let Some(unknown) = requested
            .iter()
            .filter(|artifact| !known.contains(artifact.as_str()))
            .min()
        {
            anyhow::bail!("unknown artifact ID '{unknown}'");
        }
    }

    let schemas_dir = cfg.root.join(&cfg.spec_dir).join("schemas");
    let target_dir = schemas_dir.join(name);
    ensure_replace_allowed(&target_dir, name, force)?;
    std::fs::create_dir_all(&schemas_dir)?;
    let (stage, backup) = transaction_paths(&schemas_dir, name);

    let preparation = (|| {
        prepare_fork_stage(cfg, SCHEMA_NAME, name, &schema, &stage)?;
        if description.is_some() || !requested.is_empty() {
            let path = stage.join("schema.yaml");
            let mut raw: SchemaYaml = serde_yaml::from_str(&std::fs::read_to_string(&path)?)?;
            if let Some(description) = description {
                raw.description = Some(description.to_string());
            }
            if !requested.is_empty() {
                raw.artifacts
                    .retain(|artifact| requested.contains(&artifact.id));
                for artifact in &mut raw.artifacts {
                    artifact
                        .requires
                        .retain(|dependency| requested.contains(dependency));
                }
                if let Some(apply) = raw.apply.as_mut() {
                    apply
                        .requires
                        .retain(|required| requested.contains(required));
                    if apply.requires.is_empty() {
                        if let Some(last) = raw.artifacts.last() {
                            apply.requires.push(last.id.clone());
                        }
                    }
                }
            }
            std::fs::write(&path, serde_yaml::to_string(&raw)?)?;
            validate_prepared_schema(&stage, name)?;
        }
        prepare_config_update(cfg, name, set_default)
    })();
    let config_update = match preparation {
        Ok(update) => update,
        Err(error) => {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(error);
        }
    };

    let had_target = install_prepared_schema(&stage, &target_dir, &backup)?;
    if let Some((config_path, config_content)) = config_update {
        if let Err(error) = crate::fsutil::write_atomically(&config_path, &config_content) {
            let rollback = rollback_schema_install(&target_dir, &backup, had_target);
            return match rollback {
                Ok(()) => Err(error.into()),
                Err(rollback_error) => Err(anyhow::anyhow!(
                    "{error}; additionally failed to restore schema '{}': {rollback_error}",
                    name
                )),
            };
        }
    }
    if had_target {
        remove_backup(&backup)?;
    }

    Ok(ForkOutcome {
        source: SCHEMA_NAME.to_string(),
        target: name.to_string(),
        target_dir,
        warnings: Vec::new(),
    })
}

fn prepare_config_update(
    cfg: &crate::Config,
    name: &str,
    set_default: bool,
) -> anyhow::Result<Option<(std::path::PathBuf, String)>> {
    if !set_default {
        return Ok(None);
    }
    let config_path = cfg.root.join(&cfg.spec_dir).join("config.yaml");
    let content = match std::fs::read_to_string(&config_path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            return Err(error).with_context(|| format!("reading {}", config_path.display()))
        }
    };
    let mut value: serde_yaml::Value = if content.trim().is_empty() {
        serde_yaml::Value::Mapping(serde_yaml::Mapping::new())
    } else {
        serde_yaml::from_str(&content)?
    };
    let mapping = value
        .as_mapping_mut()
        .ok_or_else(|| anyhow::anyhow!("config.yaml must contain a YAML object"))?;
    mapping.insert(
        serde_yaml::Value::String("schema".to_string()),
        serde_yaml::Value::String(name.to_string()),
    );
    Ok(Some((config_path, serde_yaml::to_string(&value)?)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForkOutcome {
    pub source: String,
    pub target: String,
    pub target_dir: std::path::PathBuf,
    /// 來源 schema 缺檔或空檔的 template（D11-2：照樣 fork，缺檔略過，但警告）。
    pub warnings: Vec<String>,
}

/// 將既有 schema 複製成專案內可自訂的 schema。
pub fn fork(
    cfg: &crate::Config,
    source_name: &str,
    target_name: Option<&str>,
    force: bool,
) -> anyhow::Result<ForkOutcome> {
    let schema = resolve_schema(cfg, Some(source_name), None)?;
    let target = target_name
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("{source_name}-custom"));
    // 刻意分歧（D11-3）：oracle 不檢查目標名稱，`../x` 會寫到 schemas/ 外、`""` 會
    // 寫進 schemas/ 本身；這裡只接受 schemas/ 底下的一層目錄名稱。
    if target.is_empty() || target == "." {
        anyhow::bail!("schema fork target '{target}' must name a directory inside schemas/");
    }
    reject_path_traversal(&target, "fork target")?;
    if target.contains(std::path::MAIN_SEPARATOR) || target.contains('/') {
        anyhow::bail!("schema fork target '{target}' must not contain path separators");
    }
    if is_transient_schema_dir(&target) {
        anyhow::bail!("schema fork target '{target}' uses a reserved transaction name");
    }

    let schemas_dir = cfg.root.join(&cfg.spec_dir).join("schemas");
    let target_dir = schemas_dir.join(&target);
    ensure_replace_allowed(&target_dir, &target, force)?;
    std::fs::create_dir_all(&schemas_dir)?;
    let (stage, backup) = transaction_paths(&schemas_dir, &target);
    if let Err(error) = prepare_fork_stage(cfg, source_name, &target, &schema, &stage) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(error);
    }

    let had_target = install_prepared_schema(&stage, &target_dir, &backup)?;
    if had_target {
        remove_backup(&backup)?;
    }

    let warnings = match custom_schema_dir(cfg, source_name) {
        Some((dir, _)) => template_warnings(&dir, &schema),
        None => Vec::new(),
    };
    Ok(ForkOutcome {
        source: source_name.to_string(),
        target,
        target_dir,
        warnings,
    })
}

/// 刪掉 `--force` 換下來的舊目標。舊目標可能是一般檔案（oracle 3.0.0 在這種情況回
/// `File exists (os error 17)`；這裡依 D11-4 照樣替換），所以依型別選刪除方式，
/// 失敗時回報而不是留下 `.<target>.backup-*`。
fn remove_backup(backup: &std::path::Path) -> anyhow::Result<()> {
    let metadata = std::fs::symlink_metadata(backup)?;
    if metadata.is_dir() {
        std::fs::remove_dir_all(backup)
    } else {
        std::fs::remove_file(backup)
    }
    .with_context(|| format!("removing replaced schema {}", backup.display()))
}

fn ensure_replace_allowed(
    target_dir: &std::path::Path,
    target: &str,
    force: bool,
) -> anyhow::Result<()> {
    if target_dir.exists() && !force {
        anyhow::bail!(
            "Schema '{}' already exists. Use --force to overwrite.",
            target
        );
    }
    Ok(())
}

fn transaction_paths(
    schemas_dir: &std::path::Path,
    target: &str,
) -> (std::path::PathBuf, std::path::PathBuf) {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sequence = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let suffix = format!("{}-{sequence}", std::process::id());
    (
        schemas_dir.join(format!(".{target}.stage-{suffix}")),
        schemas_dir.join(format!(".{target}.backup-{suffix}")),
    )
}

fn prepare_fork_stage(
    cfg: &crate::Config,
    source_name: &str,
    target: &str,
    schema: &ResolvedSchema,
    stage: &std::path::Path,
) -> anyhow::Result<()> {
    let schemas_dir = cfg.root.join(&cfg.spec_dir).join("schemas");
    let source_dir = match schema.source {
        SchemaSource::Project => Some(schemas_dir.join(source_name)),
        SchemaSource::User => user_schemas_dir().map(|dir| dir.join(source_name)),
        SchemaSource::Package => None,
        SchemaSource::Preset => {
            anyhow::bail!("Cannot fork '{source_name}': it comes from a preset collection")
        }
    };
    if let Some(source_dir) = source_dir {
        copy_schema_tree(&source_dir, stage)?;
        rewrite_schema_name(&stage.join("schema.yaml"), target)?;
    } else {
        let templates_dir = stage.join("templates");
        std::fs::create_dir_all(&templates_dir)?;
        let raw = SchemaYaml {
            name: target.to_string(),
            version: 1,
            description: Some(schema.description.clone()),
            // oracle 3.0.0 依內建 schema 的宣告順序寫出（spec-driven：proposal、specs、
            // design、tasks，探測 p08），也就是 `artifact_order`，不是依賴定義順序。
            artifacts: ordered_artifacts(schema)
                .map(|artifact| SchemaYamlArtifact {
                    id: artifact.id.clone(),
                    generates: artifact.output_path.clone(),
                    description: artifact.description.clone(),
                    template: artifact.template_name.clone(),
                    instruction: artifact.instruction.clone(),
                    requires: artifact.deps.clone(),
                })
                .collect(),
            apply: Some(SchemaYamlApply {
                requires: schema.apply_requires.clone(),
                tracks: schema.apply_tracks.clone(),
                instruction: schema.apply_instruction.clone(),
            }),
        };
        std::fs::write(stage.join("schema.yaml"), serde_yaml::to_string(&raw)?)?;
        for artifact in ordered_artifacts(schema) {
            reject_path_traversal(&artifact.template_name, "template")?;
            let template_path = templates_dir.join(&artifact.template_name);
            if let Some(parent) = template_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(template_path, &artifact.template)?;
        }
    }
    validate_prepared_schema(stage, target)
}

fn validate_prepared_schema(stage: &std::path::Path, target: &str) -> anyhow::Result<()> {
    let loaded = ResolvedSchema::load(stage, target)?;
    if loaded.name != target {
        anyhow::bail!("forked schema identity did not update to '{target}'");
    }
    Ok(())
}

/// artifact 依 `artifact_order` 排列（每個 artifact 恰好出現一次）。
fn ordered_artifacts(schema: &ResolvedSchema) -> impl Iterator<Item = &ResolvedArtifact> {
    schema.artifact_order.iter().map(|id| {
        schema
            .artifacts
            .iter()
            .find(|artifact| &artifact.id == id)
            .expect("artifact_order lists only known artifacts")
    })
}

fn install_prepared_schema(
    stage: &std::path::Path,
    target: &std::path::Path,
    backup: &std::path::Path,
) -> anyhow::Result<bool> {
    let had_target = target.exists();
    if had_target {
        std::fs::rename(target, backup)?;
    }
    if let Err(error) = std::fs::rename(stage, target) {
        if had_target {
            if let Err(restore_error) = std::fs::rename(backup, target) {
                return Err(anyhow::anyhow!(
                    "{error}; additionally failed to restore previous schema: {restore_error}"
                ));
            }
        }
        return Err(error.into());
    }
    Ok(had_target)
}

fn rollback_schema_install(
    target: &std::path::Path,
    backup: &std::path::Path,
    had_target: bool,
) -> anyhow::Result<()> {
    std::fs::remove_dir_all(target)?;
    if had_target {
        std::fs::rename(backup, target)?;
    }
    Ok(())
}

fn copy_schema_tree(source: &std::path::Path, destination: &std::path::Path) -> anyhow::Result<()> {
    std::fs::create_dir(destination)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let metadata = std::fs::symlink_metadata(entry.path())?;
        let target = destination.join(entry.file_name());
        if metadata.file_type().is_dir() {
            copy_schema_tree(&entry.path(), &target)?;
        } else if metadata.file_type().is_file() {
            std::fs::copy(entry.path(), target)?;
        } else {
            anyhow::bail!(
                "cannot fork schema with linked or unsupported entry {}",
                entry.path().display()
            );
        }
    }
    Ok(())
}

fn yaml_inline_comment_start(value: &str) -> Option<usize> {
    let mut chars = value.char_indices().peekable();
    let mut quote = None;
    let mut previous = None;
    while let Some((index, character)) = chars.next() {
        match quote {
            Some('\'') if character == '\'' => {
                if chars.peek().is_some_and(|(_, next)| *next == '\'') {
                    chars.next();
                } else {
                    quote = None;
                }
            }
            Some('"') if character == '\\' => {
                chars.next();
            }
            Some('"') if character == '"' => quote = None,
            Some(_) => {}
            None if character == '\'' || character == '"' => quote = Some(character),
            None if character == '#' && previous.is_none_or(char::is_whitespace) => {
                return Some(index);
            }
            None => {}
        }
        previous = Some(character);
    }
    None
}

fn rewrite_schema_name(path: &std::path::Path, target: &str) -> anyhow::Result<()> {
    let content = std::fs::read_to_string(path)?;
    let mut replaced = false;
    let mut output = String::with_capacity(content.len());
    for line in content.split_inclusive('\n') {
        let (body, newline) = if let Some(body) = line.strip_suffix("\r\n") {
            (body, "\r\n")
        } else if let Some(body) = line.strip_suffix('\n') {
            (body, "\n")
        } else {
            (line, "")
        };
        let Some(rest) = (!replaced).then(|| body.strip_prefix("name:")).flatten() else {
            output.push_str(line);
            continue;
        };
        if rest
            .chars()
            .next()
            .is_some_and(|character| !character.is_whitespace())
        {
            output.push_str(line);
            continue;
        }

        let leading_len = rest.len() - rest.trim_start_matches([' ', '\t']).len();
        let scalar_end = yaml_inline_comment_start(rest).unwrap_or(rest.len());
        let suffix_start = rest[..scalar_end].trim_end_matches([' ', '\t']).len();
        let leading = &rest[..leading_len];
        let suffix = &rest[suffix_start..];
        output.push_str("name:");
        output.push_str(if leading.is_empty() { " " } else { leading });
        output.push_str(target);
        output.push_str(suffix);
        output.push_str(newline);
        replaced = true;
    }
    if !replaced {
        anyhow::bail!("schema.yaml has no top-level name field");
    }
    std::fs::write(path, output)?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ArtifactState {
    Done,
    Ready,
    Blocked,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactStatus {
    pub id: String,
    pub output_path: String,
    pub status: ArtifactState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_deps: Option<Vec<String>>,
    pub requires: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusReport {
    pub change_name: String,
    pub schema_name: String,
    /// The preset the change uses; the key is omitted when it uses none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    pub is_complete: bool,
    pub is_planning_complete: bool,
    pub apply_requires: Vec<String>,
    pub artifacts: Vec<ArtifactStatus>,
}

/// Derive one artifact's [`ArtifactStatus`] from a [`ResolvedSchema`]'s
/// [`ResolvedArtifact`], working over `String` ids so it runs the same for
/// the built-in schema and a custom one loaded from disk.
fn artifact_status_resolved(
    artifact: &ResolvedArtifact,
    done_ids: &std::collections::HashSet<String>,
) -> ArtifactStatus {
    let missing_deps: Vec<String> = artifact
        .deps
        .iter()
        .filter(|dep| !done_ids.contains(*dep))
        .cloned()
        .collect();
    let (status, missing_deps) = if done_ids.contains(&artifact.id) {
        (ArtifactState::Done, None)
    } else if missing_deps.is_empty() {
        (ArtifactState::Ready, None)
    } else {
        (ArtifactState::Blocked, Some(missing_deps))
    };

    ArtifactStatus {
        id: artifact.id.clone(),
        output_path: artifact.output_path.clone(),
        status,
        missing_deps,
        requires: artifact.deps.clone(),
    }
}

pub fn artifact_done(
    artifact: &ArtifactDefinition,
    change_dir: &std::path::Path,
) -> anyhow::Result<bool> {
    artifact_done_at(artifact.output_path, change_dir)
}

/// Same "is this artifact's output present" check as [`artifact_done`], for a
/// [`ResolvedArtifact`] (owned `String` output path) instead of the static
/// [`ArtifactDefinition`]. Both delegate to [`artifact_done_at`] so the
/// glob-vs-file logic lives in one place.
pub fn artifact_done_resolved(
    artifact: &ResolvedArtifact,
    change_dir: &std::path::Path,
) -> anyhow::Result<bool> {
    artifact_done_at(&artifact.output_path, change_dir)
}

/// Shared "is this artifact's output present" check backing both
/// [`artifact_done`] and [`artifact_done_resolved`].
fn artifact_done_at(output_path: &str, change_dir: &std::path::Path) -> anyhow::Result<bool> {
    // A globbed output path ("specs/**/*.md") marks a directory-shaped
    // artifact: done = at least one .md anywhere under the glob's root
    // directory. Derived from the data instead of matching a hardcoded id so
    // a future directory-shaped artifact doesn't have to be named "specs".
    if output_path.contains('*') {
        let root = output_path
            .split('/')
            .next()
            .expect("split always yields at least one segment");
        let mut visited = std::collections::HashSet::new();
        return contains_markdown_file(&change_dir.join(root), &mut visited);
    }
    Ok(change_dir.join(output_path).is_file())
}

/// Recursive "any .md file under this directory" scan backing the specs
/// done-check.
///
/// Semantics probed against Spectra.app 2.3.1 (see
/// docs/reverse-engineering/artifact-workflow.md): the oracle's
/// `specs/**/*.md` glob FOLLOWS directory symlinks — a change whose specs
/// live behind a symlink still counts as done — so this walk resolves
/// symlinks via `fs::metadata` (unlike `fsutil::collect_delta_specs`, whose
/// archive/validate domain deliberately skips them). `visited` holds
/// canonicalized directories to make symlink cycles terminate instead of
/// recursing forever.
///
/// Error semantics are match-wins and ORDER-INDEPENDENT: a found `.md`
/// anywhere means done, regardless of unreadable siblings (a glob that finds
/// a match found it; an unreadable directory can't hide it). Only when NO
/// match is found does a recorded traversal error propagate — an unreadable
/// specs tree must not be silently misreported as "not done" (matching the
/// `change::try_load` convention). NotFound (specs/ not created yet, or a
/// dangling symlink) is the normal "not done" case, never an error.
fn contains_markdown_file(
    dir: &std::path::Path,
    visited: &mut std::collections::HashSet<std::path::PathBuf>,
) -> anyhow::Result<bool> {
    let mut first_error = None;
    if scan_for_markdown(dir, visited, &mut first_error) {
        return Ok(true);
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(false),
    }
}

/// DFS worker for [`contains_markdown_file`]: returns whether a `.md` was
/// found; traversal errors are recorded into `first_error` (first one wins)
/// instead of aborting, so the scan visits every reachable entry before the
/// caller decides between "not done" and error.
fn scan_for_markdown(
    dir: &std::path::Path,
    visited: &mut std::collections::HashSet<std::path::PathBuf>,
    first_error: &mut Option<anyhow::Error>,
) -> bool {
    fn record(first_error: &mut Option<anyhow::Error>, error: anyhow::Error) {
        if first_error.is_none() {
            *first_error = Some(error);
        }
    }
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return false,
        Err(e) => {
            record(
                first_error,
                anyhow::Error::new(e).context(format!("reading specs directory {}", dir.display())),
            );
            return false;
        }
    };
    match std::fs::canonicalize(dir) {
        Ok(canonical) => {
            if !visited.insert(canonical) {
                return false;
            }
        }
        Err(e) => {
            record(
                first_error,
                anyhow::Error::new(e)
                    .context(format!("resolving specs directory {}", dir.display())),
            );
            return false;
        }
    }

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                record(
                    first_error,
                    anyhow::Error::new(e)
                        .context(format!("reading specs directory {}", dir.display())),
                );
                continue;
            }
        };
        let path = entry.path();
        let metadata = match std::fs::metadata(&path) {
            Ok(metadata) => metadata,
            // Dangling symlink: nothing behind it to count.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                record(
                    first_error,
                    anyhow::Error::new(e)
                        .context(format!("reading specs entry {}", path.display())),
                );
                continue;
            }
        };
        if metadata.is_file() && path.extension().is_some_and(|ext| ext == "md") {
            return true;
        }
        if metadata.is_dir() && scan_for_markdown(&path, visited, first_error) {
            return true;
        }
    }
    false
}

pub fn derive_status(
    change_name: &str,
    change_dir: &std::path::Path,
    schema: &ResolvedSchema,
) -> anyhow::Result<StatusReport> {
    derive_status_with_skipped(
        change_name,
        change_dir,
        schema,
        &std::collections::HashSet::new(),
    )
}
fn planning_artifact_ids(schema: &ResolvedSchema) -> std::collections::HashSet<String> {
    let artifacts = schema
        .artifacts
        .iter()
        .map(|artifact| (artifact.id.as_str(), artifact))
        .collect::<std::collections::HashMap<_, _>>();
    let mut closure = std::collections::HashSet::new();
    let mut pending = schema.apply_requires.clone();
    while let Some(id) = pending.pop() {
        if !closure.insert(id.clone()) {
            continue;
        }
        if let Some(artifact) = artifacts.get(id.as_str()) {
            pending.extend(artifact.deps.iter().cloned());
        }
    }
    closure
}

/// `status` 的 artifact 順序（oracle 3.0.0，探測 p33／p34）：依賴圖的 Kahn 逐輪拓撲排序，
/// 每一輪內依 id 的字母順序；不在 schema 內的依賴不算。`schemas` 列表則維持宣告順序。
/// 內建 `spec-driven`（proposal、design、specs、tasks）與 `no-spec` 的結果恰好等於宣告順序。
/// 環上（排不進去）的 artifact 依宣告順序附在最後。
fn status_order(schema: &ResolvedSchema) -> Vec<&ResolvedArtifact> {
    let ids: std::collections::HashSet<&str> =
        schema.artifacts.iter().map(|a| a.id.as_str()).collect();
    let mut placed: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut order: Vec<&ResolvedArtifact> = Vec::new();
    loop {
        let mut round: Vec<&ResolvedArtifact> = schema
            .artifacts
            .iter()
            .filter(|a| !placed.contains(a.id.as_str()))
            .filter(|a| {
                a.deps
                    .iter()
                    .all(|d| !ids.contains(d.as_str()) || placed.contains(d.as_str()))
            })
            .collect();
        if round.is_empty() {
            break;
        }
        round.sort_by(|a, b| a.id.cmp(&b.id));
        placed.extend(round.iter().map(|a| a.id.as_str()));
        order.extend(round);
    }
    order.extend(
        schema
            .artifacts
            .iter()
            .filter(|a| !placed.contains(a.id.as_str())),
    );
    order
}

fn derive_status_with_skipped(
    change_name: &str,
    change_dir: &std::path::Path,
    schema: &ResolvedSchema,
    skipped: &std::collections::HashSet<String>,
) -> anyhow::Result<StatusReport> {
    let mut done_ids = std::collections::HashSet::new();
    for artifact in &schema.artifacts {
        if artifact_done_resolved(artifact, change_dir)? {
            done_ids.insert(artifact.id.clone());
        }
    }
    let satisfied: std::collections::HashSet<_> = done_ids.union(skipped).cloned().collect();
    let artifacts = status_order(schema)
        .into_iter()
        .map(|artifact| {
            if skipped.contains(&artifact.id) {
                ArtifactStatus {
                    id: artifact.id.clone(),
                    output_path: artifact.output_path.clone(),
                    status: ArtifactState::Skipped,
                    missing_deps: None,
                    requires: artifact.deps.clone(),
                }
            } else {
                artifact_status_resolved(artifact, &satisfied)
            }
        })
        .collect();
    let complete = schema
        .artifacts
        .iter()
        .all(|artifact| satisfied.contains(&artifact.id));
    let planning_complete = planning_artifact_ids(schema)
        .iter()
        .all(|artifact| satisfied.contains(artifact));

    Ok(StatusReport {
        change_name: change_name.to_string(),
        schema_name: schema.name.clone(),
        preset: None,
        is_complete: complete,
        is_planning_complete: planning_complete,
        apply_requires: schema.apply_requires.clone(),
        artifacts,
    })
}

/// The live keys of `<spec_dir>/config.yaml`: the `schema:` selector plus the
/// two optional instruction extras, `context:` and per-artifact `rules:`
/// (surfaced by artifact `instructions --json`, #127).
///
/// `context` and `rules` parse leniently *per field*: a malformed shape (a
/// non-string `context`, a non-map `rules`, a non-list artifact entry) degrades
/// to unset for that field alone and never fails the whole parse — so it can
/// never mask the `schema:` key and change [`resolve_schema`]'s gate
/// (probed: the oracle emits `context` unchanged while dropping a malformed
/// `rules`). `schema` deliberately has no such guard: a structurally invalid
/// `schema:` value fails the whole parse, which is the `None` path
/// [`configured_schema_name`] documents.
#[derive(serde::Deserialize)]
pub(crate) struct SpecConfig {
    pub(crate) schema: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_string")]
    pub(crate) context: Option<String>,
    #[serde(default, deserialize_with = "deserialize_rules")]
    pub(crate) rules: std::collections::HashMap<String, Vec<String>>,
}

fn deserialize_optional_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde::Deserialize::deserialize(deserializer)?;
    Ok(serde_yaml::from_value(value).ok().flatten())
}

fn deserialize_rules<'de, D>(
    deserializer: D,
) -> Result<std::collections::HashMap<String, Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value: serde_yaml::Value = serde::Deserialize::deserialize(deserializer)?;
    let serde_yaml::Value::Mapping(entries) = value else {
        return Ok(std::collections::HashMap::new());
    };
    Ok(entries
        .into_iter()
        .filter_map(|(key, value)| {
            let key = serde_yaml::from_value(key).ok()?;
            let rules = serde_yaml::from_value(value).ok()?;
            Some((key, rules))
        })
        .collect())
}

pub(crate) fn read_spec_config(cfg: &crate::Config) -> Option<SpecConfig> {
    let path = cfg.root.join(&cfg.spec_dir).join("config.yaml");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            eprintln!("warning: ignoring unreadable {}: {error}", path.display());
            return None;
        }
    };
    match serde_yaml::from_str(&text) {
        Ok(config) => Some(config),
        Err(error) => {
            eprintln!("warning: ignoring unparseable {}: {error}", path.display());
            None
        }
    }
}

/// The `schema:` selector in `<spec_dir>/config.yaml` — the *project-level*
/// default, consulted only when the change records no schema of its own.
///
/// `None` when the file is absent, has no `schema` key, or its value is blank
/// (probed: a project `config.yaml` holding a bare `schema:` runs the built-in
/// workflow and exits 0, unlike the change-level key — see
/// [`resolve_schema`]). A read or parse failure is also `None` (with an
/// `eprintln` warning), since the built-in schema is the default either way.
///
/// Caveat on "unparseable": `serde_yaml` stringifies scalar types, so
/// `schema: 123` yields `Some("123")` rather than `None`. Only a structural
/// mismatch (sequence/map) or a syntax error reaches the `None` path. That is
/// harmless here — `"123"` is not the built-in name, so `resolve_schema`
/// still fails loud — but the value is a coerced scalar, not "unset".
pub fn configured_schema_name(cfg: &crate::Config) -> Option<String> {
    read_spec_config(cfg)?
        .schema
        .filter(|s| !s.trim().is_empty())
}

/// Resolve which schema a command should run under and reject anything but the
/// built-in.
///
/// Resolution order, probed against the v2.3.1 oracle — the **change's own
/// `.openspec.yaml` dominates the project config**, which is the layer an
/// earlier revision of this function missed:
///
/// 1. `--schema` when given (overrides everything, including a change whose
///    recorded schema resolves nowhere).
/// 2. the change's `.openspec.yaml` `schema:`. Probed: with the change
///    recording `spec-driven`, a project `config.yaml` naming an unknown schema
///    is **ignored** and `status` exits 0; with the two swapped, `status`
///    exits 1. Since `spectra new change` stamps this key, it is set on
///    essentially every real change.
/// 3. `<spec_dir>/config.yaml`'s `schema:`, used only when the change records
///    none (a hand-made change directory, or one predating the metadata file).
/// 4. otherwise the built-in.
///
/// Thin wrapper around [`resolve_schema`] for callers that only need the
/// gate (accept/reject) without the loaded schema data.
///
/// One edge case is deliberately not reproduced: a `schema:` key that is
/// present but **null** in the change's `.openspec.yaml`. The oracle reports
/// `Schema '' not found`; `ChangeMetadata`'s `Option<String>` cannot tell null
/// from an absent key, so OpenSpectra falls through to the project config.
/// Matching it needs `Option<Option<String>>` on a struct `archive`
/// round-trips, for an input no tool writes. A *blank string* (`schema: ""` or
/// `schema: "   "`) is **not** affected — serde yields `Some(..)` and both
/// binaries error identically (probed).
pub fn require_supported(
    cfg: &crate::Config,
    explicit: Option<&str>,
    change: Option<&crate::change::Change>,
) -> anyhow::Result<()> {
    resolve_schema(cfg, explicit, change)?;
    Ok(())
}

pub fn status(
    cfg: &crate::Config,
    explicit_change: Option<&str>,
    schema_name: Option<&str>,
) -> anyhow::Result<StatusReport> {
    // Change resolution first: the oracle reports `Change 'X' not found.`
    // ahead of any schema error, and the change's own `.openspec.yaml` is the
    // dominant schema selector (probed) — so the gate needs the loaded change.
    let change_name = crate::change::resolve(cfg, explicit_change)?;
    let change = crate::change::try_load(cfg, &change_name)?
        .ok_or_else(|| anyhow::anyhow!("Change '{change_name}' not found."))?;
    let schema = resolve_schema(cfg, schema_name, Some(&change))?;
    let skipped = if change.metadata.skip_specs == Some(true) {
        schema
            .artifacts
            .iter()
            .filter(|artifact| {
                artifact.id == "specs" || artifact.output_path.split('/').next() == Some("specs")
            })
            .map(|artifact| artifact.id.clone())
            .collect()
    } else {
        std::collections::HashSet::new()
    };
    let mut report = derive_status_with_skipped(&change.name, &change.dir, &schema, &skipped)?;
    // An explicit `--schema` bypasses the preset, so don't claim the change used it.
    if schema_name.is_none() {
        report.preset = change.metadata.preset.clone();
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// oracle 3.0.0 的 `spec-driven` 擷取（`scripts/capture-schemas.py` 產生，不要手改）。
    const SPEC_DRIVEN_CAPTURE: &str = include_str!("../assets/schemas/spec-driven-3.0.0.json");
    use crate::test_support::TempDir;

    fn project(label: &str) -> (TempDir, crate::Config) {
        let tmp = TempDir::new(label);
        let cfg = crate::Config {
            root: tmp.to_path_buf(),
            spec_dir: "openspec".to_string(),
            locale: None,
            claude_slash_commands: false,
        };
        std::fs::create_dir_all(tmp.join("openspec")).unwrap();
        (tmp, cfg)
    }

    fn write_spec_config(cfg: &crate::Config, body: &str) {
        std::fs::write(cfg.root.join(&cfg.spec_dir).join("config.yaml"), body).unwrap();
    }

    /// A change whose `.openspec.yaml` records `schema`, for the dominant
    /// resolution layer. Only `metadata.schema` is read by `resolve_schema`,
    /// so the other fields are placeholders.
    fn change_with_schema(schema: Option<&str>) -> crate::change::Change {
        crate::change::Change {
            name: "c1".to_string(),
            dir: std::path::PathBuf::from("openspec/changes/c1"),
            metadata: crate::change::ChangeMetadata {
                schema: schema.map(str::to_string),
                ..Default::default()
            },
            started_sha: None,
            parked: false,
        }
    }

    /// oracle 3.0.0 探測 p34：宣告順序 x y a c b d（y←x、a←y、b←c、d←x,a）的 status 順序
    /// 是 Kahn 逐輪＋同輪字母序 `c x b y a d`（不是宣告順序、不是優先佇列、不是最短深度 BFS）。
    #[test]
    fn status_order_is_kahn_rounds_sorted_by_id() {
        let artifact = |id: &str, deps: &[&str]| ResolvedArtifact {
            id: id.to_string(),
            output_path: format!("{id}.md"),
            description: String::new(),
            deps: deps.iter().map(|d| d.to_string()).collect(),
            instruction: None,
            template: String::new(),
            template_name: format!("{id}.md"),
        };
        let mut schema = ResolvedSchema::builtin();
        schema.artifacts = vec![
            artifact("x", &[]),
            artifact("y", &["x"]),
            artifact("a", &["y"]),
            artifact("c", &[]),
            artifact("b", &["c"]),
            artifact("d", &["x", "a"]),
        ];
        let order: Vec<&str> = status_order(&schema)
            .iter()
            .map(|a| a.id.as_str())
            .collect();
        assert_eq!(order, ["c", "x", "b", "y", "a", "d"]);

        let builtin = ResolvedSchema::builtin();
        let order: Vec<&str> = status_order(&builtin)
            .iter()
            .map(|a| a.id.as_str())
            .collect();
        assert_eq!(order, ["proposal", "design", "specs", "tasks"]);
    }

    #[test]
    fn configured_schema_name_reads_the_spec_dir_config() {
        let (_tmp, cfg) = project("schema-configured");
        assert_eq!(configured_schema_name(&cfg), None);

        write_spec_config(&cfg, "schema: mycustom\n# a comment\n");
        assert_eq!(configured_schema_name(&cfg), Some("mycustom".to_string()));
    }

    #[test]
    fn configured_schema_name_ignores_blank_and_unparseable_config() {
        let (_tmp, cfg) = project("schema-configured-blank");

        write_spec_config(&cfg, "schema: \"   \"\n");
        assert_eq!(configured_schema_name(&cfg), None);

        write_spec_config(&cfg, "schema: [not, a, string\n");
        assert_eq!(configured_schema_name(&cfg), None);
    }

    #[test]
    fn configured_schema_name_survives_malformed_instruction_fields() {
        let (_tmp, cfg) = project("schema-configured-malformed-instructions");
        write_spec_config(
            &cfg,
            "schema: mycustom\ncontext: [not, a, string]\nrules:\n  proposal: not-a-list\n",
        );

        assert_eq!(configured_schema_name(&cfg), Some("mycustom".to_string()));
        let parsed = read_spec_config(&cfg).unwrap();
        assert_eq!(parsed.context, None);
        assert!(parsed.rules.is_empty());
    }

    #[test]
    fn require_supported_accepts_the_builtin_and_an_unconfigured_project() {
        let (_tmp, cfg) = project("schema-supported-ok");
        assert!(require_supported(&cfg, None, None).is_ok());

        write_spec_config(&cfg, "schema: spec-driven\n");
        assert!(require_supported(&cfg, None, None).is_ok());
        assert!(require_supported(&cfg, Some(SCHEMA_NAME), None).is_ok());
    }

    #[test]
    fn require_supported_uses_the_oracle_wording_for_a_schema_that_resolves_nowhere() {
        let (_tmp, cfg) = project("schema-supported-missing");
        write_spec_config(&cfg, "schema: no-such-schema\n");

        assert_eq!(
            require_supported(&cfg, None, None).unwrap_err().to_string(),
            "Schema not found: Schema 'no-such-schema' not found in project, user, \
             or built-in locations"
        );
    }

    #[test]
    fn require_supported_accepts_a_present_custom_schema() {
        let (_tmp, cfg) = project("schema-supported-present");
        write_spec_config(&cfg, "schema: mycustom\n");
        let schema_dir = cfg.root.join("openspec").join("schemas").join("mycustom");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: mycustom\nversion: 1\nartifacts: []\napply:\n  requires: []\n  instruction: do it\n",
        )
        .unwrap();

        assert!(require_supported(&cfg, None, None).is_ok());
    }

    #[test]
    fn an_explicit_schema_flag_overrides_the_configured_one() {
        let (_tmp, cfg) = project("schema-flag-wins");
        write_spec_config(&cfg, "schema: no-such-schema\n");

        assert!(require_supported(&cfg, Some(SCHEMA_NAME), None).is_ok());
        assert!(require_supported(&cfg, Some("another-missing"), None).is_err());
    }

    #[test]
    fn the_changes_own_schema_outranks_the_project_config() {
        // The layer an earlier revision missed. Probed on v2.3.1: a change
        // recording `spec-driven` runs fine even when the project config names
        // an unknown schema, and `spectra new change` stamps that key -- so
        // reading only config.yaml hard-failed changes the oracle accepts.
        let (_tmp, cfg) = project("schema-change-wins");
        write_spec_config(&cfg, "schema: no-such-schema\n");

        let builtin_change = change_with_schema(Some(SCHEMA_NAME));
        assert!(
            require_supported(&cfg, None, Some(&builtin_change)).is_ok(),
            "a change recording the built-in schema must not be blocked by an \
             unrelated project config"
        );

        // ...and the reverse: the change's own bad name blocks even with a
        // healthy project config.
        write_spec_config(&cfg, "schema: spec-driven\n");
        let custom_change = change_with_schema(Some("no-such-schema"));
        assert_eq!(
            require_supported(&cfg, None, Some(&custom_change))
                .unwrap_err()
                .to_string(),
            "Schema not found: Schema 'no-such-schema' not found in project, user, \
             or built-in locations"
        );
    }

    #[test]
    fn the_project_config_applies_only_when_the_change_records_no_schema() {
        let (_tmp, cfg) = project("schema-change-absent");
        write_spec_config(&cfg, "schema: no-such-schema\n");

        let no_metadata_schema = change_with_schema(None);
        assert!(
            require_supported(&cfg, None, Some(&no_metadata_schema)).is_err(),
            "with no change-level schema the project config is the selector"
        );
    }

    #[test]
    fn an_explicit_flag_overrides_even_the_changes_own_schema() {
        let (_tmp, cfg) = project("schema-flag-beats-change");
        let custom_change = change_with_schema(Some("no-such-schema"));

        assert!(require_supported(&cfg, Some(SCHEMA_NAME), Some(&custom_change)).is_ok());
    }

    /// 內建 `spec-driven` 的 schema 層級欄位（描述、`schemas` 的 artifact 順序、`status` 的
    /// artifact 順序、applyRequires、apply 指示）等於 oracle 3.0.0 的擷取結果（W7c）；
    /// 各 artifact 的文字由 `embedded_instruction_text_matches_oracle_goldens_byte_for_byte` 比對。
    #[test]
    fn builtin_spec_driven_matches_the_oracle_capture() {
        let captured: CapturedSchema = serde_json::from_str(SPEC_DRIVEN_CAPTURE).unwrap();
        let ours = ResolvedSchema::builtin();
        assert_eq!(ours.name, captured.name);
        assert_eq!(ours.description, captured.description, "description");
        assert_eq!(
            ours.artifact_order, captured.artifact_order,
            "artifactOrder"
        );
        assert_eq!(
            ours.apply_requires, captured.apply_requires,
            "applyRequires"
        );
        assert_eq!(
            ours.apply_instruction,
            Some(captured.apply_instruction),
            "applyInstruction"
        );
        let ids: Vec<&str> = ours.artifacts.iter().map(|a| a.id.as_str()).collect();
        let captured_ids: Vec<&str> = captured.artifacts.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, captured_ids, "artifact ids in status order");
    }

    #[test]
    fn spec_driven_artifacts_have_canonical_order_paths_and_dependencies() {
        let artifacts = artifacts();

        assert_eq!(artifacts.len(), 4);
        assert_eq!(
            artifacts
                .iter()
                .map(|artifact| (artifact.id, artifact.output_path, artifact.deps))
                .collect::<Vec<_>>(),
            vec![
                ("proposal", "proposal.md", &[][..]),
                ("design", "design.md", &["proposal"][..]),
                ("specs", "specs/**/*.md", &["proposal"][..]),
                ("tasks", "tasks.md", &["specs"][..]),
            ]
        );
    }

    /// `ARTIFACTS` 的每段文字與結構欄位逐位元組等於 oracle 3.0.0 的擷取結果
    /// （`scripts/capture-schemas.py` 產生的 `spec-driven-3.0.0.json`；W7c 取代原本的
    /// 2.3.1 golden）。asset 以 `{{SPEC_DIR}}` 表示 spec 目錄，與內建文字相同，直接比對。
    #[test]
    fn embedded_instruction_text_matches_oracle_goldens_byte_for_byte() {
        let captured: CapturedSchema = serde_json::from_str(SPEC_DRIVEN_CAPTURE).unwrap();
        assert_eq!(artifacts().len(), captured.artifacts.len());
        for artifact in artifacts() {
            let golden = captured
                .artifacts
                .iter()
                .find(|c| c.id == artifact.id)
                .unwrap_or_else(|| panic!("{} missing from the capture", artifact.id));
            assert_eq!(artifact.description, golden.description, "{}", artifact.id);
            assert_eq!(artifact.instruction, golden.instruction, "{}", artifact.id);
            assert_eq!(artifact.template, golden.template, "{}", artifact.id);
            assert_eq!(artifact.output_path, golden.output_path, "{}", artifact.id);
            assert_eq!(artifact.deps, golden.deps.as_slice(), "{}", artifact.id);
        }
    }

    #[test]
    fn schemas_registry_matches_oracle_golden_shape() {
        let listings = schemas(None).unwrap();
        assert_eq!(listings.len(), 2);
        let schema = &listings[0];
        assert_eq!(schema.name, "spec-driven");
        assert_eq!(schema.source, "package");
        assert_eq!(
            schema.description,
            Some(
                "Default OpenSpec workflow - proposal → specs → tasks (design optional)"
                    .to_string()
            )
        );
        assert_eq!(
            schema.artifacts,
            vec!["proposal", "specs", "design", "tasks"]
        );
        let no_spec = &listings[1];
        assert_eq!(no_spec.name, "no-spec");
        assert_eq!(no_spec.source, "package");
        assert_eq!(
            no_spec.description,
            Some("No-spec workflow - proposal -> tasks (design optional)".to_string())
        );
        assert_eq!(no_spec.artifacts, vec!["proposal", "design", "tasks"]);
    }

    #[test]
    fn schemas_json_serializes_byte_for_byte_against_the_oracle_golden() {
        let golden_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/reverse-engineering/golden/schemas-3.0.0.json");
        let golden = std::fs::read_to_string(&golden_path).unwrap();

        let rendered = serde_json::to_string_pretty(&schemas(None).unwrap()).unwrap();

        // The golden captures the oracle's `--json` stdout, which ends in a
        // trailing newline the CLI adds via `println!`; the serializer itself
        // emits no trailing newline, so compare against the trimmed golden.
        assert_eq!(rendered, golden.trim_end());
    }

    #[test]
    fn schemas_lists_valid_project_schemas_by_directory_name() {
        let (_tmp, cfg) = project("schemas-project");
        let schema_dir = cfg.root.join("openspec/schemas/mycustom");
        std::fs::create_dir_all(schema_dir.join("templates")).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: Display Name\nversion: 1\ndescription: This is deliberately hidden\nartifacts:\n- id: proposal\n  generates: proposal.md\n  description: A proposal\n  template: proposal.md\n  instruction: Write it.\n  requires: []\napply:\n  requires: [proposal]\n  instruction: Do it.\n",
        )
        .unwrap();
        std::fs::write(schema_dir.join("templates/proposal.md"), "# Template\n").unwrap();

        let listings = schemas(Some(&cfg)).unwrap();

        // 兩個內建 schema 在前，專案 schema 在後（oracle 3.0.0 順序）。
        assert_eq!(listings.len(), 3);
        assert_eq!(
            listings[2],
            SchemaListing {
                artifacts: vec!["proposal".to_string()],
                description: None,
                name: "mycustom".to_string(),
                source: "project".to_string(),
            }
        );
    }

    #[test]
    fn project_schema_description_serializes_as_json_null() {
        let (_tmp, cfg) = project("schemas-json-null");
        let schema_dir = cfg.root.join("openspec/schemas/mycustom");
        std::fs::create_dir_all(schema_dir.join("templates")).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: Display Name\nversion: 1\ndescription: This should be hidden\nartifacts:\n- id: proposal\n  generates: proposal.md\n  description: A proposal\n  template: proposal.md\n  instruction: Write it.\n  requires: []\napply:\n  requires: [proposal]\n  instruction: Do it.\n",
        )
        .unwrap();

        let listings = schemas(Some(&cfg)).unwrap();
        let json = serde_json::to_value(&listings).unwrap();
        let project_entry = &json.as_array().unwrap()[2];
        assert_eq!(project_entry["description"], serde_json::Value::Null);
        assert_eq!(project_entry["name"], "mycustom");
        assert_eq!(project_entry["source"], "project");
    }

    #[test]
    fn schemas_lists_invalid_project_schemas_instead_of_skipping_them() {
        // #226：oracle 3.0.0 只要 `schema.yaml` 存在就列出，載入失敗也一樣。
        let (_tmp, cfg) = project("schemas-invalid-project");
        let schema_dir = cfg.root.join("openspec/schemas/broken");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(schema_dir.join("schema.yaml"), "not: a valid schema").unwrap();

        assert_eq!(
            schemas(Some(&cfg)).unwrap()[2..],
            [SchemaListing {
                artifacts: vec![],
                description: None,
                name: "broken".to_string(),
                source: "project".to_string(),
            }]
        );
    }

    #[test]
    fn project_schema_names_include_malformed_schemas_and_hide_transaction_dirs() {
        let (_tmp, cfg) = project("project-schema-names");
        let schemas_dir = cfg.root.join("openspec/schemas");
        for name in ["broken", ".team.stage-123-0", ".team.backup-123-0"] {
            let dir = schemas_dir.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("schema.yaml"), "not: a schema\n").unwrap();
        }

        assert_eq!(project_schema_names(&cfg).unwrap(), vec!["broken"]);
        let listed: Vec<_> = schemas(Some(&cfg))
            .unwrap()
            .into_iter()
            .skip(2)
            .map(|listing| listing.name)
            .collect();
        assert_eq!(listed, vec!["broken"], "transaction dirs stay hidden");
        assert!(resolve_schema(&cfg, Some(".team.stage-123-0"), None).is_err());
    }

    #[test]
    fn schema_artifact_order_is_a_permutation_of_the_artifact_definition_ids() {
        // The listing order is maintained by hand (authoring order, not
        // dependency order); this guards against a future ARTIFACTS change
        // that adds/removes an artifact without updating SCHEMA_ARTIFACT_ORDER.
        let mut listed: Vec<&str> = SCHEMA_ARTIFACT_ORDER.to_vec();
        let mut defined: Vec<&str> = ARTIFACTS.iter().map(|artifact| artifact.id).collect();
        listed.sort_unstable();
        defined.sort_unstable();
        assert_eq!(listed, defined);
    }

    #[test]
    fn schema_description_ends_with_the_artifact_order_flow() {
        // The permutation test above ties SCHEMA_ARTIFACT_ORDER to ARTIFACTS,
        // but the human-readable SCHEMA_DESCRIPTION also spells out that flow.
        // Since oracle 3.0.0 it names the required artifacts in order and marks
        // design as optional (`... - proposal → specs → tasks (design
        // optional)`). Pin that shape so a future artifact change cannot leave
        // the description (and text golden) silently stale.
        let flow = SCHEMA_ARTIFACT_ORDER
            .iter()
            .filter(|id| **id != "design")
            .copied()
            .collect::<Vec<_>>()
            .join(" → ");
        let expected = format!("{flow} (design optional)");
        assert!(
            SCHEMA_DESCRIPTION.ends_with(&expected),
            "SCHEMA_DESCRIPTION {SCHEMA_DESCRIPTION:?} must end with {expected:?}"
        );
    }

    #[test]
    fn no_spec_builtin_matches_the_captured_oracle_schema() {
        let schema = ResolvedSchema::builtin_named(NO_SPEC_SCHEMA_NAME).unwrap();
        assert_eq!(schema.source, SchemaSource::Package);
        let shape: Vec<(&str, &str, Vec<&str>)> = schema
            .artifacts
            .iter()
            .map(|a| {
                (
                    a.id.as_str(),
                    a.output_path.as_str(),
                    a.deps.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        assert_eq!(
            shape,
            vec![
                ("proposal", "proposal.md", vec![]),
                ("design", "design.md", vec!["proposal"]),
                ("tasks", "tasks.md", vec!["proposal"]),
            ]
        );
        assert_eq!(schema.apply_requires, vec!["tasks"]);
        assert_eq!(
            schema.apply_instruction.as_deref(),
            Some(crate::instructions::APPLY_INSTRUCTION),
            "probed: no-spec apply differs from spec-driven only in schemaName"
        );
        assert!(schema.artifacts[0]
            .instruction
            .as_deref()
            .unwrap()
            .starts_with(
                "Create the proposal document that establishes WHY this no-spec change is needed."
            ));
        assert!(ResolvedSchema::builtin_named("bogus").is_none());
    }

    #[test]
    fn empty_change_has_only_proposal_ready() {
        let change_dir = TempDir::new("empty");

        let report =
            derive_status("demo-feature", &change_dir, &ResolvedSchema::builtin()).unwrap();

        assert!(!report.is_complete);
        assert_eq!(report.apply_requires, vec!["tasks".to_string()]);
        assert_eq!(report.artifacts[0].status, ArtifactState::Ready);
        assert_eq!(report.artifacts[0].missing_deps, None);
        assert_eq!(report.artifacts[1].status, ArtifactState::Blocked);
        assert_eq!(
            report.artifacts[1].missing_deps,
            Some(vec!["proposal".to_string()])
        );
        assert_eq!(report.artifacts[2].status, ArtifactState::Blocked);
        assert_eq!(
            report.artifacts[2].missing_deps,
            Some(vec!["proposal".to_string()])
        );
        assert_eq!(report.artifacts[3].status, ArtifactState::Blocked);
        assert_eq!(
            report.artifacts[3].missing_deps,
            Some(vec!["specs".to_string()])
        );
    }

    #[test]
    fn proposal_file_makes_its_direct_dependents_ready() {
        let change_dir = TempDir::new("partial");
        std::fs::write(change_dir.join("proposal.md"), "# Proposal\n").unwrap();

        let report =
            derive_status("demo-feature", &change_dir, &ResolvedSchema::builtin()).unwrap();

        assert_eq!(report.artifacts[0].status, ArtifactState::Done);
        assert_eq!(report.artifacts[1].status, ArtifactState::Ready);
        assert_eq!(report.artifacts[2].status, ArtifactState::Ready);
        assert_eq!(report.artifacts[3].status, ArtifactState::Blocked);
        assert_eq!(
            report.artifacts[3].missing_deps,
            Some(vec!["specs".to_string()])
        );
    }

    #[test]
    fn all_artifact_files_make_the_change_complete() {
        let change_dir = TempDir::new("complete");
        std::fs::write(change_dir.join("proposal.md"), "# Proposal\n").unwrap();
        std::fs::write(change_dir.join("design.md"), "# Design\n").unwrap();
        std::fs::write(change_dir.join("tasks.md"), "# Tasks\n").unwrap();
        let nested_specs = change_dir.join("specs").join("billing").join("invoices");
        std::fs::create_dir_all(&nested_specs).unwrap();
        std::fs::write(nested_specs.join("spec.md"), "# Spec\n").unwrap();

        let report =
            derive_status("demo-feature", &change_dir, &ResolvedSchema::builtin()).unwrap();

        assert!(report.is_complete);
        assert!(report
            .artifacts
            .iter()
            .all(|artifact| artifact.status == ArtifactState::Done));
        assert!(report
            .artifacts
            .iter()
            .all(|artifact| artifact.missing_deps.is_none()));
    }

    #[test]
    fn deleting_specs_does_not_cascade_to_a_done_tasks_artifact() {
        let change_dir = TempDir::new("delete-specs");
        std::fs::write(change_dir.join("proposal.md"), "# Proposal\n").unwrap();
        std::fs::write(change_dir.join("design.md"), "# Design\n").unwrap();
        std::fs::write(change_dir.join("tasks.md"), "# Tasks\n").unwrap();
        let specs = change_dir.join("specs").join("billing");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::write(specs.join("spec.md"), "# Spec\n").unwrap();
        std::fs::remove_dir_all(change_dir.join("specs")).unwrap();

        let report =
            derive_status("demo-feature", &change_dir, &ResolvedSchema::builtin()).unwrap();

        assert!(!report.is_complete);
        assert_eq!(report.artifacts[2].status, ArtifactState::Ready);
        assert_eq!(report.artifacts[3].status, ArtifactState::Done);
    }

    #[test]
    fn optional_artifacts_do_not_block_planning_completion() {
        let change_dir = TempDir::new("optional-planning-artifact");
        std::fs::write(change_dir.join("proposal.md"), "# Proposal\n").unwrap();
        std::fs::write(change_dir.join("tasks.md"), "# Tasks\n").unwrap();
        let artifact = |id: &str, output_path: &str, deps: &[&str]| ResolvedArtifact {
            id: id.to_string(),
            output_path: output_path.to_string(),
            description: String::new(),
            deps: deps
                .iter()
                .map(|dependency| (*dependency).to_string())
                .collect(),
            instruction: None,
            template: String::new(),
            template_name: output_path.to_string(),
        };
        let schema = ResolvedSchema {
            name: "optional-flow".to_string(),
            source: SchemaSource::Project,
            description: String::new(),
            artifacts: vec![
                artifact("proposal", "proposal.md", &[]),
                artifact("optional-design", "design.md", &["proposal"]),
                artifact("tasks", "tasks.md", &["proposal"]),
            ],
            artifact_order: vec![
                "proposal".to_string(),
                "optional-design".to_string(),
                "tasks".to_string(),
            ],
            apply_requires: vec!["tasks".to_string()],
            apply_instruction: Some(String::new()),
            apply_tracks: Some("tasks.md".to_string()),
        };

        let report = derive_status("demo", &change_dir, &schema).unwrap();

        assert!(!report.is_complete);
        assert!(report.is_planning_complete);
        assert_eq!(report.artifacts[1].status, ArtifactState::Ready);
    }

    #[test]
    fn skip_specs_uses_the_declared_glob_artifact_id() {
        let (_tmp, cfg) = project("custom-skip-specs");
        let schema_dir = cfg.root.join("openspec/schemas/custom");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: custom\nversion: 1\nartifacts:\n- id: delta-specifications\n  generates: specs/**/*.md\n  description: specs\n  template: spec.md\n  instruction: write specs\n  requires: []\napply:\n  requires: [delta-specifications]\n  instruction: apply\n",
        )
        .unwrap();
        let change_dir = cfg.root.join("openspec/changes/demo");
        std::fs::create_dir_all(&change_dir).unwrap();
        std::fs::write(
            change_dir.join(".openspec.yaml"),
            "schema: custom\nskip_specs: true\n",
        )
        .unwrap();

        let report = status(&cfg, Some("demo"), None).unwrap();

        assert!(report.is_complete);
        assert!(report.is_planning_complete);
        assert_eq!(report.artifacts[0].id, "delta-specifications");
        assert_eq!(report.artifacts[0].status, ArtifactState::Skipped);
    }

    #[test]
    fn skip_specs_preserves_the_conventional_artifact_id_with_a_custom_glob() {
        let (_tmp, cfg) = project("conventional-skip-specs");
        let schema_dir = cfg.root.join("openspec/schemas/custom");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: custom\nversion: 1\nartifacts:\n- id: specs\n  generates: requirements/**/*.md\n  description: specs\n  template: spec.md\n  instruction: write specs\n  requires: []\napply:\n  requires: [specs]\n  instruction: apply\n",
        )
        .unwrap();
        let change_dir = cfg.root.join("openspec/changes/demo");
        std::fs::create_dir_all(&change_dir).unwrap();
        std::fs::write(
            change_dir.join(".openspec.yaml"),
            "schema: custom\nskip_specs: true\n",
        )
        .unwrap();

        let report = status(&cfg, Some("demo"), None).unwrap();

        assert!(report.is_complete);
        assert!(report.is_planning_complete);
        assert_eq!(report.artifacts[0].id, "specs");
        assert_eq!(report.artifacts[0].status, ArtifactState::Skipped);
    }
    #[test]
    fn non_markdown_files_under_specs_do_not_count_as_done() {
        let change_dir = TempDir::new("specs-non-md");
        std::fs::write(change_dir.join("proposal.md"), "# Proposal\n").unwrap();
        let sub = change_dir.join("specs").join("notes");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("notes.txt"), "scratch\n").unwrap();

        let report =
            derive_status("demo-feature", &change_dir, &ResolvedSchema::builtin()).unwrap();

        assert_eq!(report.artifacts[2].status, ArtifactState::Ready);
    }

    #[test]
    #[cfg(unix)]
    fn specs_behind_a_directory_symlink_count_as_done() {
        // Probed against Spectra.app 2.3.1 (2026-07-18): the oracle's
        // specs/**/*.md glob follows directory symlinks -- status reports
        // specs "done" when specs/<cap> is a symlink to a directory that
        // contains a spec.md (see docs/reverse-engineering/artifact-workflow.md).
        let change_dir = TempDir::new("symlink-specs");
        let outside = TempDir::new("symlink-specs-target");
        std::fs::write(outside.join("spec.md"), "# Spec\n").unwrap();
        let specs = change_dir.join("specs");
        std::fs::create_dir_all(&specs).unwrap();
        std::os::unix::fs::symlink(&*outside, specs.join("cap1")).unwrap();

        let report =
            derive_status("demo-feature", &change_dir, &ResolvedSchema::builtin()).unwrap();

        assert_eq!(report.artifacts[2].status, ArtifactState::Done);
    }

    #[test]
    #[cfg(unix)]
    fn symlink_cycle_in_specs_terminates_without_matches() {
        let change_dir = TempDir::new("symlink-cycle");
        std::fs::write(change_dir.join("proposal.md"), "# Proposal\n").unwrap();
        let specs = change_dir.join("specs");
        std::fs::create_dir_all(specs.join("sub")).unwrap();
        std::os::unix::fs::symlink(&specs, specs.join("sub").join("loop")).unwrap();

        let report =
            derive_status("demo-feature", &change_dir, &ResolvedSchema::builtin()).unwrap();

        assert_eq!(report.artifacts[2].status, ArtifactState::Ready);
    }

    #[test]
    #[cfg(unix)]
    fn found_markdown_wins_over_an_unreadable_sibling_directory() {
        // Match-wins determinism: with a valid spec.md AND an unreadable
        // sibling dir in the same specs tree, the result is "done" regardless
        // of filesystem iteration order (the scan records the error but keeps
        // walking; a found match discards it).
        use std::os::unix::fs::PermissionsExt;
        let change_dir = TempDir::new("specs-mixed");
        std::fs::write(change_dir.join("proposal.md"), "# Proposal\n").unwrap();
        let specs = change_dir.join("specs");
        std::fs::create_dir_all(specs.join("locked")).unwrap();
        std::fs::create_dir_all(specs.join("open")).unwrap();
        std::fs::write(specs.join("open").join("spec.md"), "# Spec\n").unwrap();
        std::fs::set_permissions(specs.join("locked"), std::fs::Permissions::from_mode(0o000))
            .unwrap();

        let result = derive_status("demo-feature", &change_dir, &ResolvedSchema::builtin());

        std::fs::set_permissions(specs.join("locked"), std::fs::Permissions::from_mode(0o755))
            .unwrap();
        let report = result.unwrap();
        assert_eq!(report.artifacts[2].status, ArtifactState::Done);
    }

    #[test]
    #[cfg(unix)]
    fn unreadable_specs_directory_is_an_error_not_not_done() {
        use std::os::unix::fs::PermissionsExt;
        let change_dir = TempDir::new("specs-unreadable");
        let specs = change_dir.join("specs");
        std::fs::create_dir_all(&specs).unwrap();
        std::fs::set_permissions(&specs, std::fs::Permissions::from_mode(0o000)).unwrap();

        let result = derive_status("demo-feature", &change_dir, &ResolvedSchema::builtin());

        // Restore before asserting so TempDir's Drop can clean up.
        std::fs::set_permissions(&specs, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(
            result.is_err(),
            "an unreadable specs/ must propagate, not silently read as not-done"
        );
    }

    #[test]
    fn missing_dependencies_preserve_schema_order() {
        let multi_dep_artifact = ResolvedArtifact {
            id: "example".to_string(),
            output_path: "example.md".to_string(),
            description: String::new(),
            deps: vec![
                "proposal".to_string(),
                "design".to_string(),
                "specs".to_string(),
            ],
            instruction: None,
            template: String::new(),
            template_name: "example.md".to_string(),
        };
        let done_ids = std::collections::HashSet::from(["design".to_string()]);

        let status = artifact_status_resolved(&multi_dep_artifact, &done_ids);

        assert_eq!(status.status, ArtifactState::Blocked);
        assert_eq!(
            status.missing_deps,
            Some(vec!["proposal".to_string(), "specs".to_string()])
        );
    }

    #[test]
    fn status_rejects_an_unknown_schema_with_oracle_error() {
        // Change resolution precedes the schema gate, so an unknown schema
        // needs a resolvable change to surface at all. Probed on v2.3.1: in a
        // project with no changes, `status --schema bogus` prints
        // `No active changes.` and never reaches the schema error -- an earlier
        // revision of this test asserted the opposite order.
        let root = TempDir::new("unknown-schema");
        let cfg = crate::Config {
            root: root.to_path_buf(),
            spec_dir: "openspec".to_string(),
            locale: None,
            claude_slash_commands: false,
        };
        std::fs::create_dir_all(cfg.changes_dir().join("c1")).unwrap();
        std::fs::write(cfg.changes_dir().join("c1").join("proposal.md"), "# p\n").unwrap();

        let err = status(&cfg, None, Some("bogus")).unwrap_err();

        assert_eq!(
            err.to_string(),
            "Schema not found: Schema 'bogus' not found in project, user, or built-in locations"
        );
    }

    #[test]
    fn status_reports_a_missing_change_before_an_unknown_schema() {
        // The order itself, pinned: probed, the oracle emits
        // `Change 'X' not found.` ahead of any schema error.
        let root = TempDir::new("order-change-first");
        let cfg = crate::Config {
            root: root.to_path_buf(),
            spec_dir: "openspec".to_string(),
            locale: None,
            claude_slash_commands: false,
        };

        let err = status(&cfg, Some("ghost"), Some("bogus")).unwrap_err();

        assert_eq!(err.to_string(), "Change 'ghost' not found.");
    }

    #[test]
    fn status_rejects_an_explicit_missing_change_with_oracle_error() {
        let root = TempDir::new("missing-change");
        let cfg = crate::Config {
            root: root.to_path_buf(),
            spec_dir: "openspec".to_string(),
            locale: None,
            claude_slash_commands: false,
        };

        let err = status(&cfg, Some("nope"), None).unwrap_err();

        assert_eq!(err.to_string(), "Change 'nope' not found.");
    }

    #[test]
    fn resolved_builtin_matches_static_constants() {
        let schema = ResolvedSchema::builtin();
        assert_eq!(schema.name, SCHEMA_NAME);
        assert_eq!(schema.artifacts.len(), ARTIFACTS.len());
        for (resolved, static_def) in schema.artifacts.iter().zip(ARTIFACTS.iter()) {
            assert_eq!(resolved.id, static_def.id);
            assert_eq!(resolved.output_path, static_def.output_path);
            assert_eq!(resolved.description, static_def.description);
            assert_eq!(
                resolved.instruction.as_deref(),
                Some(static_def.instruction)
            );
            assert_eq!(resolved.template, static_def.template);
            assert_eq!(resolved.deps, static_def.deps);
        }
        assert_eq!(schema.apply_requires, APPLY_REQUIRES);
    }

    #[test]
    fn resolved_load_parses_a_custom_schema_from_disk() {
        let tmp = TempDir::new("load-custom-schema");
        let schema_dir = tmp.join("openspec").join("schemas").join("mycustom");
        std::fs::create_dir_all(schema_dir.join("templates")).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: My Custom\nversion: 1\ndescription: A test schema\nartifacts:\n- id: proposal\n  generates: proposal.md\n  description: Custom proposal\n  template: proposal.md\n  instruction: Write it.\n  requires: []\napply:\n  requires: [proposal]\n  tracks: tasks.md\n  instruction: Do the work.\n",
        )
        .unwrap();
        std::fs::write(
            schema_dir.join("templates").join("proposal.md"),
            "## Custom Template\n",
        )
        .unwrap();

        let schema = ResolvedSchema::load(&schema_dir, "mycustom").unwrap();
        assert_eq!(schema.name, "My Custom");
        assert_eq!(schema.source, SchemaSource::Project);
        assert_eq!(schema.artifacts.len(), 1);
        assert_eq!(schema.artifacts[0].id, "proposal");
        assert_eq!(schema.artifacts[0].template, "## Custom Template\n");
        assert_eq!(schema.artifacts[0].template_name, "proposal.md");
        // `instruction:` is a plain (unquoted) YAML scalar here, so its
        // trailing newline is stripped per YAML scalar-folding rules --
        // unlike a `template:` file read straight off disk, which keeps
        // whatever trailing bytes the file itself has.
        assert_eq!(
            schema.artifacts[0].instruction.as_deref(),
            Some("Write it.")
        );
        assert_eq!(schema.apply_requires, vec!["proposal"]);
        assert_eq!(schema.apply_instruction.as_deref(), Some("Do the work."));
    }

    #[test]
    fn resolved_load_rejects_an_unknown_requires_id() {
        let tmp = TempDir::new("load-bad-requires");
        let schema_dir = tmp.join("schemas").join("bad");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: bad\nversion: 1\nartifacts:\n- id: proposal\n  generates: proposal.md\n  description: p\n  template: proposal.md\n  instruction: x\n  requires: [nonexistent]\napply:\n  requires: [proposal]\n  instruction: y\n",
        )
        .unwrap();

        let err = ResolvedSchema::load(&schema_dir, "bad").unwrap_err();
        assert_eq!(
            err.to_string(),
            "Invalid schema: Artifact 'proposal' requires unknown artifact 'nonexistent'"
        );
    }

    #[test]
    fn resolved_load_rejects_duplicate_artifact_ids() {
        let tmp = TempDir::new("load-duplicate-artifact");
        let schema_dir = tmp.join("schemas/bad");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: bad\nversion: 1\nartifacts:\n- id: proposal\n  generates: first.md\n  description: first\n  template: first.md\n  instruction: first\n  requires: []\n- id: proposal\n  generates: second.md\n  description: second\n  template: second.md\n  instruction: second\n  requires: []\napply:\n  requires: [proposal]\n  instruction: apply\n",
        )
        .unwrap();

        let error = ResolvedSchema::load(&schema_dir, "bad").unwrap_err();

        assert_eq!(error.to_string(), "Invalid schema: Duplicate artifact IDs");
    }

    #[test]
    fn resolved_load_rejects_dependency_cycles() {
        let tmp = TempDir::new("load-dependency-cycle");
        let schema_dir = tmp.join("schemas/bad");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: bad\nversion: 1\nartifacts:\n- id: proposal\n  generates: proposal.md\n  description: proposal\n  template: proposal.md\n  instruction: proposal\n  requires: [tasks]\n- id: tasks\n  generates: tasks.md\n  description: tasks\n  template: tasks.md\n  instruction: tasks\n  requires: [proposal]\napply:\n  requires: [tasks]\n  instruction: apply\n",
        )
        .unwrap();

        let error = ResolvedSchema::load(&schema_dir, "bad").unwrap_err();

        assert_eq!(
            error.to_string(),
            "Invalid schema: Schema contains circular dependencies"
        );
    }

    #[test]
    fn resolved_load_rejects_an_unknown_apply_requires_id() {
        let tmp = TempDir::new("load-bad-apply-requires");
        let schema_dir = tmp.join("schemas").join("bad");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: bad\nversion: 1\nartifacts:\n- id: proposal\n  generates: proposal.md\n  description: p\n  template: proposal.md\n  instruction: x\n  requires: []\napply:\n  requires: [ghost]\n  instruction: y\n",
        )
        .unwrap();

        let err = ResolvedSchema::load(&schema_dir, "bad").unwrap_err();
        assert_eq!(
            err.to_string(),
            "Invalid schema: Apply phase requires unknown artifact 'ghost'"
        );
    }

    #[test]
    fn resolved_load_rejects_absolute_template_path() {
        let tmp = TempDir::new("load-abs-template");
        let schema_dir = tmp.join("schemas").join("bad");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: bad\nversion: 1\nartifacts:\n- id: p\n  generates: p.md\n  description: p\n  template: /etc/passwd\n  instruction: x\n  requires: []\napply:\n  requires: [p]\n  instruction: y\n",
        )
        .unwrap();

        let err = ResolvedSchema::load(&schema_dir, "bad").unwrap_err();
        // 刻意分歧（D11-1）：oracle 接受並讀取 schema 目錄外的檔案。
        assert_eq!(
            err.to_string(),
            "Invalid schema: Artifact 'p' template '/etc/passwd' must be a relative path"
        );
    }

    #[test]
    fn resolved_load_rejects_dotdot_in_template_path() {
        let tmp = TempDir::new("load-dotdot-template");
        let schema_dir = tmp.join("schemas").join("bad");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: bad\nversion: 1\nartifacts:\n- id: p\n  generates: p.md\n  description: p\n  template: ../../../etc/passwd\n  instruction: x\n  requires: []\napply:\n  requires: [p]\n  instruction: y\n",
        )
        .unwrap();

        let err = ResolvedSchema::load(&schema_dir, "bad").unwrap_err();
        assert_eq!(
            err.to_string(),
            "Invalid schema: Artifact 'p' template '../../../etc/passwd' must not contain '..'"
        );
    }

    /// oracle 3.0.0（W7g 探測 p04 no-version）：`version` 必填。
    #[test]
    fn resolved_load_requires_version() {
        let tmp = TempDir::new("load-no-version");
        let schema_dir = tmp.join("schemas/bad");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(schema_dir.join("schema.yaml"), "name: bad\nartifacts: []\n").unwrap();

        let err = ResolvedSchema::load(&schema_dir, "bad").unwrap_err();
        assert_eq!(
            err.to_string(),
            "Schema parse error: missing field `version`"
        );
    }

    /// oracle 3.0.0（W7g 探測 p04 no-apply／art-no-instruction、q01）：`apply` 與
    /// artifact 的 `instruction` 可省略；沒有 `apply` 時 apply 階段要求全部 artifact。
    #[test]
    fn resolved_load_accepts_a_schema_without_apply_or_instructions() {
        let tmp = TempDir::new("load-minimal");
        let schema_dir = tmp.join("schemas/m");
        std::fs::create_dir_all(&schema_dir).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: m\nversion: 1\nartifacts:\n- id: a\n  generates: a.md\n  description: A\n  template: a.md\n- id: b\n  generates: b.md\n  description: B\n  template: b.md\n  requires: [a]\n",
        )
        .unwrap();

        let schema = ResolvedSchema::load(&schema_dir, "m").unwrap();
        assert_eq!(schema.artifacts[0].instruction, None);
        assert_eq!(schema.apply_requires, vec!["a", "b"]);
        assert_eq!(schema.apply_tracks, None);
        assert_eq!(schema.apply_instruction, None);
    }

    #[test]
    fn resolve_schema_loads_a_present_custom_schema_instead_of_rejecting_it() {
        let (_tmp, cfg) = project("resolve-custom");
        write_spec_config(&cfg, "schema: mycustom\n");
        let schema_dir = cfg.root.join("openspec").join("schemas").join("mycustom");
        std::fs::create_dir_all(schema_dir.join("templates")).unwrap();
        std::fs::write(
            schema_dir.join("schema.yaml"),
            "name: My Custom\nversion: 1\nartifacts:\n- id: proposal\n  generates: proposal.md\n  description: A proposal\n  template: proposal.md\n  instruction: Write it.\n  requires: []\napply:\n  requires: [proposal]\n  tracks: tasks.md\n  instruction: Do it.\n",
        )
        .unwrap();
        std::fs::write(
            schema_dir.join("templates").join("proposal.md"),
            "## Template\n",
        )
        .unwrap();

        let schema = resolve_schema(&cfg, None, None).unwrap();
        assert_eq!(schema.name, "My Custom");
        assert_eq!(schema.source, SchemaSource::Project);
    }

    #[test]
    fn resolve_schema_returns_builtin_for_unconfigured_project() {
        let (_tmp, cfg) = project("resolve-builtin");
        let schema = resolve_schema(&cfg, None, None).unwrap();
        assert_eq!(schema.name, SCHEMA_NAME);
        assert_eq!(schema.source, SchemaSource::Package);
    }

    #[test]
    fn resolve_user_schemas_dir_ignores_xdg_data_home_on_macos_and_honors_it_elsewhere() {
        use std::ffi::OsStr;

        // #232（oracle 3.0.0 實測）：macOS 固定走 ~/Library/Application Support，忽略 XDG_DATA_HOME。
        assert_eq!(
            resolve_user_schemas_dir(
                true,
                Some(OsStr::new("/Users/u")),
                Some(OsStr::new("/custom/xdg"))
            ),
            Some(std::path::PathBuf::from(
                "/Users/u/Library/Application Support/openspec/schemas"
            ))
        );
        assert_eq!(
            resolve_user_schemas_dir(true, None, Some(OsStr::new("/custom/xdg"))),
            None
        );
        assert_eq!(
            resolve_user_schemas_dir(true, Some(OsStr::new("")), Some(OsStr::new("/custom/xdg"))),
            None
        );

        // 非 macOS：絕對路徑的 XDG_DATA_HOME 優先，相對路徑或空值退回 $HOME/.local/share。
        assert_eq!(
            resolve_user_schemas_dir(
                false,
                Some(OsStr::new("/home/u")),
                Some(OsStr::new("/custom/xdg"))
            ),
            Some(std::path::PathBuf::from("/custom/xdg/openspec/schemas"))
        );
        assert_eq!(
            resolve_user_schemas_dir(false, None, Some(OsStr::new("/custom/xdg"))),
            Some(std::path::PathBuf::from("/custom/xdg/openspec/schemas"))
        );
        for ignored in [None, Some(OsStr::new("")), Some(OsStr::new("relative/xdg"))] {
            assert_eq!(
                resolve_user_schemas_dir(false, Some(OsStr::new("/home/u")), ignored),
                Some(std::path::PathBuf::from(
                    "/home/u/.local/share/openspec/schemas"
                )),
                "{ignored:?}"
            );
        }
        assert_eq!(
            resolve_user_schemas_dir(false, Some(OsStr::new("")), None),
            None
        );
    }
}
