# Presets (OpenSpec 2.4.0)

How OpenSpectra reads **presets**, the OpenSpec 2.4.0 way of sharing one setup
(schema, context, rules, operations, lifecycle actions) across projects.
Implementation: `crates/spectra-core/src/presets.rs`, plus the preset hooks in
`schema.rs` (`resolve_schema`, `status`), `instructions.rs`
(`artifact_instructions`), `change.rs` (`ChangeMetadata::preset`,
`CreateOptions::preset`) and `validate.rs` (`PRESET_METADATA_KEYS`). Tests:
`presets.rs` unit tests and `crates/spectra-cli/tests/presets_integration.rs`.

> **Authority.** OpenSpec 2.4.0 decides preset behaviour. Every row marked
> *(probed)* was measured by running `@fission-ai/openspec@2.4.0` on a scratch
> project and collection and comparing OpenSpectra's output; rows marked
> *(docs)* come from the published Presets page and the 2.4.0 source layout
> (`src/core/presets/`), and rows marked *(inferred)* are OpenSpectra choices.
> There is no golden capture script yet, so the fixtures live in the tests.

## Scope

| Piece | State |
|---|---|
| `presets:` links in `<spec_dir>/config.yaml`, strict validation | done |
| Collection from a local folder (`path:`) or a git repo pinned to a commit (`repo:` + `sha:`), cached | done |
| `presets/<name>.yaml` parsing and validation | done |
| Preset schema (collection `schemas/<name>/` or built-in), same-name precedence | done |
| Change records `preset:`; `new change [--preset P \| --schema S]` | done |
| `status` shows the preset; `instructions` merges `context` and `rules` | done |
| `validate` accepts the `preset` key in `.openspec.yaml` | done |
| `operations` and `lifecycle` (parsed as allowed keys, **not interpreted**) | follow-up |
| `preset add` / `update` / `extract` commands | follow-up |
| `schemas` / `schema which` listing preset schemas | not in 2.4.0 either (probed) |
| Stores (`store:`, `references:`, dedicated checkouts) | out of scope |

Older tools ignore a preset link silently, so every machine and CI job that
touches a project must run a version with this support before the link is added.

## Files

A collection (a git repo or a folder):

```
presets/<kebab-name>.yaml        one file per preset
schemas/<schema>/schema.yaml     only when a preset uses a custom schema
schemas/<schema>/templates/
```

A preset file uses the keys `schema` (**required**), `context`, `rules`,
`operations`, `lifecycle`. Any other key is an error (probed): `Preset 'x' from
<dir> sets foo, which a preset can't set.` Its `schema` must exist as
`<collection>/schemas/<name>/schema.yaml` or be built in; otherwise `uses the
schema 'x', which isn't in its preset collection or built in` (probed).
A collection schema wins over a built-in of the same name *(inferred)*.

## Links in `config.yaml`

```yaml
presets:
  - repo: https://github.com/acme/openspec-presets
    sha: 3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e   # 40 or 64 hex, stored lowercase
    use: [strict-tdd]
  - path: ../openspec-presets                       # relative to the folder holding config.yaml
    use: [lightweight]
```

Errors (all probed unless noted) are raised, never downgraded to warnings, and
come as `<what>` plus `Fix: <how>`:

| Input | Message starts with |
|---|---|
| `presets: x` | `presets in <config> must be a list.` |
| entry that is not a mapping | `presets[i] in <config> isn't a preset collection.` |
| key other than `repo sha path use` | `... has an unknown field: foo.` |
| no `use`, or `use: []` | `... doesn't list any presets in use.` |
| `repo` without a full commit `sha` | `... needs the full hash of a commit in sha.` |
| `sha` next to `path` | `... sets sha with a path.` |
| `repo` and `path` together / neither | `... sets both repo and path.` / `... needs a repo or a path.` *(docs)* |
| same preset name linked twice | `<config> links two presets named 'x': ...` |
| `path:` folder missing | `The preset collection at <dir> isn't on this machine.` |
| name not in the collection | `There's no preset named 'x' in <dir>.` |
| `path` starting `~` or `C:x` | rejected *(docs)* |
| YAML that cannot be parsed | an error only when the text has a top-level `presets:` line; otherwise the link list is empty *(docs)* |

OpenSpectra only accepts `https://`, `ssh://` and `user@host:path` repo URLs; an
HTTPS URL may not carry credentials and `file://` is rejected (probed:
`openspec preset add x file:///...` fails).

Presets are loaded **lazily**: only the preset a change names is opened (and its
repo downloaded). Upstream validates every linked preset on each command
*(inferred difference)*; the observable errors for the used preset are the same.

## Cache

`<data dir>/presets/<name>-<hash>/<sha>/` *(docs)*, where `<data dir>` is the same
per-user data folder as the user schemas (`$XDG_DATA_HOME/openspec`, or
`~/.local/share/openspec`; macOS: `~/Library/Application Support/openspec`; probed:
upstream keeps `projects.json` there). `<name>` is the repo's last path segment
without `.git`, characters outside `[A-Za-z0-9_.-]` replaced by `-`, cut to 40;
`<hash>` is the first 12 hex characters of SHA-256 of the repo string. Because the
layout matches, OpenSpec and OpenSpectra reuse each other's downloads.

A download goes into `.tmp-<pid>-<n>` beside the target, loses its `.git`, then is
renamed into place; the target folder exists only when the download is complete
(*docs*). Fetch is `git fetch --depth 1 <repo> <sha>` with a fallback to fetching
all refs for hosts that refuse an unadvertised commit. Failures are told apart as
git not installed, offline, no such commit, other.

## What a change records

`new change` (probed):

| Flags | `.openspec.yaml` |
|---|---|
| none, presets linked | `preset: <first linked>` and no `schema:` |
| `--preset P` | `preset: P` (must be linked: `There's no linked preset named 'P'. Linked presets: a, b.`) |
| `--schema S` | `schema: S` |
| `--preset` and `--schema` | `Choose either --preset or --schema. They can't be used together.` |
| none, nothing linked | unchanged: `schema:` from config or `spec-driven` |

A rejected `--preset` leaves no change directory behind *(inferred)*.

## Resolution

For a change with `preset:`, schema resolution (`resolve_schema`) is:

1. `--schema` (explicit) outranks everything, as before;
2. otherwise **the preset's schema** (probed: it beats a project schema of the same
   name; `schema which` does not list collection schemas);
3. a change without `preset:` resolves as before (its `schema:`, then the project
   `config.yaml`, then the built-in).

A change whose preset is not linked fails every command: `Change 'x' uses the
preset 'y', which isn't linked. This project doesn't link any presets.` / `Linked
presets: a, b.` (probed wording).

Output: `status` prints `Preset: <name>` after the `Schema:` line and
`status --json` and `instructions --json` gain a top-level `preset` key, and so
does OpenSpectra's own `new change --json` (upstream nests it under `change`),
**only for changes that use one** (probed in 2.4.0); every other shape is unchanged.

## Merging with the project's settings

Probed with a preset and a project that both set everything:

| Setting | Result |
|---|---|
| `schema` | the preset's |
| `context` | preset's, a blank line, project's (each trimmed, empty ones dropped); `contextRef` hashes the merged text |
| `rules` | per artifact: the preset's list, then the project's |
| `operations` | preset's guidance, then the project's *(not implemented)* |
| `lifecycle` | preset's actions, then the project's; names must be unique *(not implemented)* |

An `--schema` override that is not the preset's schema skips the preset's context
and rules too.

## `validate`

OpenSpec 2.4.0 lists `preset` among the known `.openspec.yaml` keys (probed). A
change that uses a preset therefore does not get the unknown-key WARNING
(`PRESET_METADATA_KEYS`). The message's "Known keys: ..." list is still the 2.0.0
one that `golden/validate-openspec-2.0.0.json` pins, so it lacks `preset`; it only
appears next to some other unknown key.

## Not done, and why it matters

- **`operations` and `lifecycle`** are accepted in a preset but nothing reads them.
  A preset that relies on `auto` lifecycle actions behaves as if it had none until
  they are implemented.
- **`preset add|update|extract`.** Until they exist, links are edited by hand in
  `config.yaml` (pin `sha` yourself), and `update` does not move in-progress
  changes. These commands write files and need the network, so they must be added
  to `impl_switch::WRITING_SUBCOMMANDS` when implemented.
- **Agent skills** do not mention presets or lifecycle actions.
