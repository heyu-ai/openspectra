//! Presets (OpenSpec 2.4.0): a project links one or more *preset collections*
//! from `<spec_dir>/config.yaml`, and a change records which preset it uses in
//! its `.openspec.yaml` (`preset:`).
//!
//! A preset is `presets/<name>.yaml` inside a collection. It bundles a
//! `schema` (required) with optional `context`, `rules`, `operations` and
//! `lifecycle`; custom schemas live next to it in `schemas/<name>/`.
//!
//! This module covers the **read side** (docs/reverse-engineering/presets.md):
//! strict parsing of the `presets:` links, getting a collection onto disk
//! (a local folder, or a git repo pinned to a commit and cached under the
//! global data directory), loading a preset, and merging its `context` /
//! `rules` with the project's. `operations` and `lifecycle` are validated as
//! allowed keys but not interpreted yet, and the `preset add|update|extract`
//! commands are not implemented.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use once_cell::sync::Lazy;
use regex::Regex;
use serde_yaml::Value;
use sha2::{Digest, Sha256};

use crate::Config;

const LINK_KEYS: &[&str] = &["repo", "sha", "path", "use"];
const PRESET_KEYS: &[&str] = &["schema", "context", "rules", "operations", "lifecycle"];

static KEBAB_ID_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").expect("static regex"));
static FULL_SHA_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^([0-9a-fA-F]{40}|[0-9a-fA-F]{64})$").expect("static regex"));
static DRIVE_RELATIVE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[A-Za-z]:([^\\/]|$)").expect("static regex"));
static TOP_LEVEL_PRESETS_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^presets\s*:").expect("static regex"));

/// An error in the upstream's two-line shape: what is wrong, then `Fix: ...`.
fn problem(message: impl Display, fix: impl Display) -> anyhow::Error {
    anyhow!("{message}\nFix: {fix}")
}

/// Where a linked collection comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollectionSource {
    /// A git repository pinned to a full commit hash (lowercased).
    Repo { repo: String, sha: String },
    /// A local folder. Relative paths were resolved against the folder that
    /// holds `config.yaml`.
    Folder { dir: PathBuf },
}

/// One entry of `presets:` in `<spec_dir>/config.yaml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionLink {
    pub source: CollectionSource,
    /// Preset names to use from this collection (kebab-case, in file order).
    pub use_names: Vec<String>,
}

impl CollectionLink {
    fn label(&self) -> String {
        match &self.source {
            CollectionSource::Repo { repo, .. } => repo.clone(),
            CollectionSource::Folder { dir } => dir.display().to_string(),
        }
    }
}

/// How a preset's `schema` resolves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresetSchema {
    /// `<collection>/schemas/<name>/`.
    Collection { name: String, dir: PathBuf },
    /// A schema shipped in the binary.
    BuiltIn(String),
}

impl PresetSchema {
    pub fn name(&self) -> &str {
        match self {
            Self::Collection { name, .. } | Self::BuiltIn(name) => name,
        }
    }
}

/// A loaded `presets/<name>.yaml`.
#[derive(Debug, Clone)]
pub struct Preset {
    pub name: String,
    pub collection_dir: PathBuf,
    pub schema: PresetSchema,
    pub context: Option<String>,
    /// Artifact id -> rules, preset side only.
    pub rules: BTreeMap<String, Vec<String>>,
    /// Accepted but not interpreted yet.
    pub operations: Option<Value>,
    /// Accepted but not interpreted yet.
    pub lifecycle: Option<Value>,
}

impl Preset {
    /// Load the preset's schema: the collection's `schemas/<name>/` (reported
    /// as [`crate::schema::SchemaSource::Preset`]) or a built-in one.
    pub fn load_schema(&self) -> Result<crate::schema::ResolvedSchema> {
        match &self.schema {
            PresetSchema::Collection { name, dir } => {
                let mut schema = crate::schema::ResolvedSchema::load(dir, name)?;
                schema.source = crate::schema::SchemaSource::Preset;
                Ok(schema)
            }
            PresetSchema::BuiltIn(name) => crate::schema::ResolvedSchema::builtin_named(name)
                .ok_or_else(|| anyhow!("Schema '{name}' is not a built-in schema")),
        }
    }
}

fn config_path(cfg: &Config) -> PathBuf {
    cfg.root.join(&cfg.spec_dir).join("config.yaml")
}

fn is_kebab_id(value: &str) -> bool {
    KEBAB_ID_RE.is_match(value)
}

/// Why a `repo:` value cannot be fetched, or `None` when it can. Only
/// `https://`, `ssh://` and scp-style `user@host:path` URLs are accepted, and an
/// HTTPS URL may not carry credentials.
fn repo_url_problem(repo: &str) -> Option<&'static str> {
    if repo.starts_with('-') || repo.chars().any(char::is_whitespace) {
        return Some("it must be a plain URL without spaces");
    }
    if let Some(rest) = repo.strip_prefix("https://") {
        let authority = rest.split('/').next().unwrap_or("");
        if authority.is_empty() || !rest.contains('/') {
            return Some("it needs a host and a repository path");
        }
        if authority.contains('@') {
            return Some("an HTTPS URL can't include a username or password");
        }
        return None;
    }
    if let Some(rest) = repo.strip_prefix("ssh://") {
        return (rest.is_empty() || !rest.contains('/'))
            .then_some("it needs a host and a repository path");
    }
    if repo.contains("://") {
        return Some("use an https:// or ssh:// URL");
    }
    // scp-style: user@host:path
    let scp = repo
        .split_once('@')
        .filter(|(user, rest)| !user.is_empty() && rest.contains(':'));
    match scp {
        Some((_, rest)) if !rest.starts_with(':') && !rest.ends_with(':') => None,
        _ => Some("use an https:// or ssh:// URL"),
    }
}

/// Read and strictly validate `presets:` from the project's `config.yaml`.
///
/// A missing or unreadable file, a file that does not parse and never mentions
/// a top-level `presets` key, and a missing or null `presets` all mean "no
/// links". Anything wrong *inside* `presets` is an error rather than a warning,
/// so a team's rules are never silently dropped.
pub fn read_links(cfg: &Config) -> Result<Vec<CollectionLink>> {
    let path = config_path(cfg);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Ok(Vec::new());
    };
    parse_links(&text, &path)
}

pub fn parse_links(text: &str, config_path: &Path) -> Result<Vec<CollectionLink>> {
    let shown = config_path.display();
    let value: Value = match serde_yaml::from_str(text) {
        Ok(value) => value,
        Err(error) if TOP_LEVEL_PRESETS_RE.is_match(text) => {
            return Err(problem(
                format!("{shown} can't be read: {error}"),
                format!("Fix the YAML in {shown}."),
            ));
        }
        Err(_) => return Ok(Vec::new()),
    };
    let Some(presets) = value.as_mapping().and_then(|map| map.get("presets")) else {
        return Ok(Vec::new());
    };
    if presets.is_null() {
        return Ok(Vec::new());
    }
    let Some(entries) = presets.as_sequence() else {
        return Err(problem(
            format!("presets in {shown} must be a list."),
            "Start each entry under presets with \"- repo:\" or \"- path:\".",
        ));
    };
    let config_dir = config_path.parent().unwrap_or_else(|| Path::new("."));

    let mut links = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        links.push(parse_link(index, entry, config_dir, &shown)?);
    }

    // The same preset name may not be linked twice, even from different collections.
    let mut seen: BTreeMap<&str, String> = BTreeMap::new();
    for link in &links {
        for name in &link.use_names {
            if let Some(first) = seen.insert(name, link.label()) {
                return Err(problem(
                    format!(
                        "{shown} links two presets named '{name}': one from {first} and one from {}.",
                        link.label()
                    ),
                    format!("Remove '{name}' from one of them."),
                ));
            }
        }
    }
    Ok(links)
}

fn parse_link(
    index: usize,
    entry: &Value,
    config_dir: &Path,
    shown: &dyn Display,
) -> Result<CollectionLink> {
    let at = format!("presets[{index}] in {shown}");
    let Some(entry) = entry.as_mapping() else {
        return Err(problem(
            format!("{at} isn't a preset collection."),
            "Write each entry as a mapping with repo or path, and use.",
        ));
    };
    for key in entry.keys() {
        let known = key.as_str().is_some_and(|key| LINK_KEYS.contains(&key));
        if !known {
            let name = key
                .as_str()
                .map_or_else(|| format!("{key:?}"), str::to_string);
            return Err(problem(
                format!("{at} has an unknown field: {name}."),
                "Use only repo, sha, path, use.",
            ));
        }
    }

    let (repo, folder, sha) = (entry.get("repo"), entry.get("path"), entry.get("sha"));
    let source = match (repo, folder) {
        (Some(_), Some(_)) => {
            return Err(problem(
                format!("{at} sets both repo and path."),
                "Use repo for a git repository or path for a local folder, not both.",
            ));
        }
        (None, None) => {
            return Err(problem(
                format!("{at} needs a repo or a path."),
                "Add repo: <git url> with sha, or path: <folder>.",
            ));
        }
        (Some(repo), None) => {
            let repo = repo.as_str().map(str::trim).filter(|repo| !repo.is_empty());
            let Some(repo) = repo else {
                return Err(problem(
                    format!("{at} needs a repo URL."),
                    "Set repo to the URL of the git repository.",
                ));
            };
            if let Some(why) = repo_url_problem(repo) {
                return Err(problem(
                    format!("{at} has a repo that can't be used: {why}."),
                    "Use a URL like https://github.com/acme/presets or git@github.com:acme/presets.git.",
                ));
            }
            let sha = sha
                .and_then(Value::as_str)
                .filter(|s| FULL_SHA_RE.is_match(s));
            let Some(sha) = sha else {
                return Err(problem(
                    format!("{at} needs the full hash of a commit in sha."),
                    "Set sha to all 40 characters of the commit hash, in quotes if it has only digits.",
                ));
            };
            CollectionSource::Repo {
                repo: repo.to_string(),
                sha: sha.to_ascii_lowercase(),
            }
        }
        (None, Some(folder)) => {
            if sha.is_some() {
                return Err(problem(
                    format!("{at} sets sha with a path."),
                    "Remove sha: a local folder isn't pinned to a commit.",
                ));
            }
            let raw = folder.as_str().map(str::trim).filter(|p| !p.is_empty());
            let Some(raw) = raw else {
                return Err(problem(
                    format!("{at} needs a path."),
                    "Set path to the folder of the preset collection.",
                ));
            };
            if raw.starts_with('~') || DRIVE_RELATIVE_RE.is_match(raw) {
                return Err(problem(
                    format!("{at} has a path that can't be resolved: {raw}"),
                    "Use an absolute path or a path relative to the config file's folder.",
                ));
            }
            CollectionSource::Folder {
                dir: config_dir.join(raw.replace('\\', "/")),
            }
        }
    };

    let use_names = parse_use(&at, entry.get("use"))?;
    Ok(CollectionLink { source, use_names })
}

fn parse_use(at: &str, value: Option<&Value>) -> Result<Vec<String>> {
    let items = value
        .and_then(Value::as_sequence)
        .filter(|items| !items.is_empty());
    let Some(items) = items else {
        return Err(problem(
            format!("{at} doesn't list any presets in use."),
            "List at least one preset, such as use: [my-preset].",
        ));
    };
    let mut names: Vec<String> = Vec::with_capacity(items.len());
    for item in items {
        let name = item.as_str().filter(|name| is_kebab_id(name));
        let Some(name) = name else {
            return Err(problem(
                format!("{at} has a preset name that isn't valid: {item:?}"),
                "Preset names are lowercase words joined by hyphens, such as strict-tdd.",
            ));
        };
        if names.iter().any(|seen| seen == name) {
            return Err(problem(
                format!("{at} lists '{name}' more than once."),
                format!("Remove the repeated '{name}'."),
            ));
        }
        names.push(name.to_string());
    }
    Ok(names)
}

/// Names of every linked preset, in link order. Reads `config.yaml` only: no
/// collection is downloaded or opened.
pub fn linked_names(cfg: &Config) -> Result<Vec<String>> {
    Ok(read_links(cfg)?
        .into_iter()
        .flat_map(|link| link.use_names)
        .collect())
}

/// What `new change` records in `.openspec.yaml` as `preset:` (`None` = record a
/// schema instead).
///
/// `--preset` must name a linked preset and excludes `--schema`; `--schema`
/// means "no preset"; with neither flag the first linked preset is used.
pub fn choose_for_new_change(
    cfg: &Config,
    preset: Option<&str>,
    schema: Option<&str>,
) -> Result<Option<String>> {
    match (preset, schema) {
        (Some(_), Some(_)) => Err(problem(
            "Choose either --preset or --schema. They can't be used together.",
            "Remove --schema to use the preset's schema, or --preset to use no preset.",
        )),
        (None, Some(_)) => Ok(None),
        (None, None) => Ok(linked_names(cfg)?.into_iter().next()),
        (Some(wanted), None) => {
            let names = linked_names(cfg)?;
            if names.iter().any(|name| name == wanted) {
                return Ok(Some(wanted.to_string()));
            }
            let linked = if names.is_empty() {
                "This project doesn't link any presets.".to_string()
            } else {
                format!("Linked presets: {}.", names.join(", "))
            };
            Err(problem(
                format!("There's no linked preset named '{wanted}'. {linked}"),
                format!("Add '{wanted}' to use: under presets in config.yaml."),
            ))
        }
    }
}

/// The preset a change uses, loaded. `None` when the change records none.
///
/// A change that names a preset the project no longer links is an error: its
/// settings can't be known, so every command on it stops until it is linked
/// again.
pub fn preset_for_change(cfg: &Config, change: &crate::Change) -> Result<Option<Preset>> {
    let Some(name) = change.metadata.preset.as_deref() else {
        return Ok(None);
    };
    let links = read_links(cfg)?;
    let Some(link) = links
        .iter()
        .find(|link| link.use_names.iter().any(|used| used == name))
    else {
        let linked: Vec<&str> = links
            .iter()
            .flat_map(|link| link.use_names.iter().map(String::as_str))
            .collect();
        let linked = if linked.is_empty() {
            "This project doesn't link any presets.".to_string()
        } else {
            format!("Linked presets: {}.", linked.join(", "))
        };
        return Err(problem(
            format!(
                "Change '{}' uses the preset '{name}', which isn't linked. {linked}",
                change.name
            ),
            format!(
                "Link it again under presets in {}.",
                config_path(cfg).display()
            ),
        ));
    };
    let dir = collection_dir(link)?;
    load_preset(&dir, name).map(Some)
}

/// The collection's folder on this machine, fetching it first when it is a
/// repo that isn't cached yet.
pub fn collection_dir(link: &CollectionLink) -> Result<PathBuf> {
    match &link.source {
        CollectionSource::Folder { dir } => {
            if dir.is_dir() {
                Ok(dir.clone())
            } else {
                Err(problem(
                    format!("The preset collection at {} isn't on this machine.", dir.display()),
                    "Clone it there, or link it from a git repo with repo: and sha: instead of path:.",
                ))
            }
        }
        CollectionSource::Repo { repo, sha } => {
            let base = crate::schema::global_data_dir().ok_or_else(|| {
                problem(
                    "Can't find a folder to keep downloaded presets in.",
                    "Set HOME (or XDG_DATA_HOME to an absolute path).",
                )
            })?;
            ensure_cached(&base.join("presets"), repo, sha, &git_download)
        }
    }
}

fn is_safe_schema_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.starts_with('.')
}

/// Read and validate `<collection>/presets/<name>.yaml`.
pub fn load_preset(collection_dir: &Path, name: &str) -> Result<Preset> {
    let from = collection_dir.display();
    let file = collection_dir.join("presets").join(format!("{name}.yaml"));
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(problem(
                format!("There's no preset named '{name}' in {from}."),
                format!(
                    "Check the name. A preset is a file in the preset collection's presets folder, such as presets/{name}.yaml."
                ),
            ));
        }
        Err(error) => {
            return Err(problem(
                format!("Preset '{name}' from {from} can't be read: {error}"),
                format!("Check the permissions of {}.", file.display()),
            ));
        }
    };
    let fix_file = format!("Fix {}.", file.display());
    let value: Value = serde_yaml::from_str(&text).map_err(|error| {
        problem(
            format!("Preset '{name}' from {from} can't be read: {error}"),
            &fix_file,
        )
    })?;
    let invalid = |why: &str| {
        problem(
            format!("Preset '{name}' from {from} isn't valid: {why}"),
            &fix_file,
        )
    };
    let Some(map) = value.as_mapping() else {
        return Err(invalid("it must be a YAML mapping"));
    };
    for key in map.keys() {
        let known = key.as_str().is_some_and(|key| PRESET_KEYS.contains(&key));
        if !known {
            let key = key
                .as_str()
                .map_or_else(|| format!("{key:?}"), str::to_string);
            return Err(problem(
                format!("Preset '{name}' from {from} sets {key}, which a preset can't set."),
                format!(
                    "Remove it from {}. A preset can set schema, context, rules, operations, lifecycle.",
                    file.display()
                ),
            ));
        }
    }

    let schema_name = match map.get("schema") {
        Some(Value::String(schema)) if !schema.trim().is_empty() => schema.trim().to_string(),
        Some(Value::String(_) | Value::Null) | None => {
            return Err(problem(
                format!("Preset '{name}' from {from} must set schema."),
                format!("Add schema to {}.", file.display()),
            ));
        }
        Some(_) => return Err(invalid("Invalid 'schema' field (must be string)")),
    };

    let context = match map.get("context") {
        None | Some(Value::Null) => None,
        Some(Value::String(context)) => Some(context.clone()),
        Some(_) => return Err(invalid("Invalid 'context' field (must be string)")),
    };

    let mut rules = BTreeMap::new();
    match map.get("rules") {
        None | Some(Value::Null) => {}
        Some(Value::Mapping(entries)) => {
            for (artifact, list) in entries {
                let artifact = artifact.as_str().ok_or_else(|| {
                    invalid("Invalid 'rules' field (artifact ids must be strings)")
                })?;
                let list = list
                    .as_sequence()
                    .and_then(|items| {
                        items
                            .iter()
                            .map(|item| item.as_str().map(str::to_string))
                            .collect::<Option<Vec<_>>>()
                    })
                    .ok_or_else(|| {
                        invalid("Invalid 'rules' field (each artifact needs a list of strings)")
                    })?;
                rules.insert(artifact.to_string(), list);
            }
        }
        Some(_) => return Err(invalid("Invalid 'rules' field (must be object)")),
    }

    let schema = if !is_safe_schema_name(&schema_name) {
        return Err(invalid(
            "Invalid 'schema' field (must be a schema name, not a path)",
        ));
    } else if collection_dir
        .join("schemas")
        .join(&schema_name)
        .join("schema.yaml")
        .exists()
    {
        PresetSchema::Collection {
            dir: collection_dir.join("schemas").join(&schema_name),
            name: schema_name,
        }
    } else if crate::schema::ResolvedSchema::builtin_named(&schema_name).is_some() {
        PresetSchema::BuiltIn(schema_name)
    } else {
        let wanted = collection_dir.join("schemas").join(&schema_name);
        return Err(problem(
            format!(
                "Preset '{name}' from {from} uses the schema '{schema_name}', which isn't in its preset collection or built in."
            ),
            format!(
                "Add the schema as {}, or use a built-in schema.",
                wanted.display()
            ),
        ));
    };

    Ok(Preset {
        name: name.to_string(),
        collection_dir: collection_dir.to_path_buf(),
        schema,
        context,
        rules,
        operations: map.get("operations").filter(|v| !v.is_null()).cloned(),
        lifecycle: map.get("lifecycle").filter(|v| !v.is_null()).cloned(),
    })
}

/// Project `context` after the preset's: both trimmed, empty ones dropped, the
/// rest joined by a blank line. `None` when nothing is left.
pub fn merge_context(preset: Option<&str>, project: Option<&str>) -> Option<String> {
    let parts: Vec<&str> = [preset, project]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

/// Rules for one artifact: the preset's first, then the project's. Without a
/// preset (or without preset rules for this artifact) the project's value is
/// returned untouched.
pub fn merge_rules(
    preset: Option<&Preset>,
    project: Option<Vec<String>>,
    artifact_id: &str,
) -> Option<Vec<String>> {
    let from_preset = preset
        .and_then(|preset| preset.rules.get(artifact_id))
        .filter(|rules| !rules.is_empty());
    match from_preset {
        None => project,
        Some(first) => {
            let mut merged = first.clone();
            merged.extend(project.unwrap_or_default());
            Some(merged)
        }
    }
}

// ---------------------------------------------------------------------------
// Collection cache
// ---------------------------------------------------------------------------

/// `<name>` part of a cache folder: the repo's last path segment without `.git`,
/// every character outside `[A-Za-z0-9_.-]` replaced by `-`, cut to 40
/// characters; `presets` when nothing is left.
fn repo_label(repo: &str) -> String {
    let trimmed = repo.trim_end_matches('/');
    let last = trimmed
        .rsplit(['/', ':'])
        .next()
        .unwrap_or("")
        .trim_end_matches(".git");
    let cleaned: String = last
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-') {
                c
            } else {
                '-'
            }
        })
        .take(40)
        .collect();
    if cleaned.is_empty() {
        "presets".to_string()
    } else {
        cleaned
    }
}

/// First 12 hex characters of the SHA-256 of the repo string.
fn repo_hash(repo: &str) -> String {
    let digest = Sha256::digest(repo.as_bytes());
    digest
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// `<presets dir>/<name>-<hash12>/<sha>`.
pub fn cache_path(presets_dir: &Path, repo: &str, sha: &str) -> PathBuf {
    presets_dir
        .join(format!("{}-{}", repo_label(repo), repo_hash(repo)))
        .join(sha)
}

type Download<'a> = &'a dyn Fn(&str, &str, &Path) -> Result<()>;

/// Return the cached copy of `repo` at `sha`, downloading it first when
/// missing. The folder only exists once a download is complete: it is fetched
/// into a hidden sibling, stripped of `.git`, then renamed into place, so an
/// interrupted run leaves nothing that looks finished and two processes racing
/// for the same commit both end up with a complete copy.
pub fn ensure_cached(
    presets_dir: &Path,
    repo: &str,
    sha: &str,
    download: Download<'_>,
) -> Result<PathBuf> {
    let target = cache_path(presets_dir, repo, sha);
    if target.is_dir() {
        return Ok(target);
    }
    let parent = target.parent().expect("cache path has a parent");
    std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;

    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let staging = parent.join(format!(".tmp-{}-{seq}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).with_context(|| format!("creating {}", staging.display()))?;

    let outcome =
        download(repo, sha, &staging).and_then(|()| {
            let git_dir = staging.join(".git");
            if git_dir.exists() {
                std::fs::remove_dir_all(&git_dir)
                    .with_context(|| format!("removing {}", git_dir.display()))?;
            }
            match std::fs::rename(&staging, &target) {
                Ok(()) => Ok(()),
                // Another process finished the same download first: use its copy.
                Err(_) if target.is_dir() => Ok(()),
                Err(error) => Err(anyhow!(error)
                    .context(format!("moving the download into {}", target.display()))),
            }
        });
    let _ = std::fs::remove_dir_all(&staging);
    outcome?;
    Ok(target)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GitFailure {
    NotInstalled,
    Offline,
    NoSuchCommit,
    Other,
}

fn classify_git_stderr(stderr: &str) -> GitFailure {
    let text = stderr.to_ascii_lowercase();
    if text.contains("not our ref")
        || text.contains("couldn't find remote ref")
        || text.contains("unadvertised object")
        || text.contains("reference is not a tree")
        || text.contains("unknown revision")
        || text.contains("did not match any")
        || text.contains("invalid object")
        || text.contains("unable to read tree")
        || text.contains("bad object")
        || text.contains("not a valid object name")
    {
        GitFailure::NoSuchCommit
    } else if text.contains("could not resolve host")
        || text.contains("unable to access")
        || text.contains("network is unreachable")
        || text.contains("connection timed out")
        || text.contains("could not read from remote")
    {
        GitFailure::Offline
    } else {
        GitFailure::Other
    }
}

fn run_git(dir: &Path, args: &[&str]) -> std::result::Result<(), (GitFailure, String)> {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                (GitFailure::NotInstalled, String::new())
            } else {
                (GitFailure::Other, error.to_string())
            }
        })?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    Err((classify_git_stderr(&stderr), stderr))
}

/// Download `repo` at exactly `sha` into the empty folder `dest`.
fn git_download(repo: &str, sha: &str, dest: &Path) -> Result<()> {
    let result = run_git(dest, &["init", "-q"])
        .and_then(|()| {
            // A shallow fetch of one commit is enough on hosts that allow it;
            // others only serve reachable history, so fall back to everything.
            run_git(dest, &["fetch", "-q", "--depth", "1", "--", repo, sha]).or_else(
                |(kind, detail)| {
                    if kind == GitFailure::NoSuchCommit {
                        run_git(
                            dest,
                            &["fetch", "-q", "--", repo, "+refs/*:refs/remotes/all/*"],
                        )
                    } else {
                        Err((kind, detail))
                    }
                },
            )
        })
        .and_then(|()| run_git(dest, &["checkout", "-q", "--detach", sha]));
    let (kind, detail) = match result {
        Ok(()) => return Ok(()),
        Err(failure) => failure,
    };
    Err(match kind {
        GitFailure::NotInstalled => problem(
            "Git isn't installed, so the preset collection can't be downloaded.",
            "Install git, or link a local clone with path: instead.",
        ),
        GitFailure::Offline => problem(
            format!("Can't reach {repo} to download the preset collection. {detail}"),
            "Check your network and access to the repository, or link a local clone with path: instead.",
        ),
        GitFailure::NoSuchCommit => problem(
            format!("{repo} has no commit {sha}."),
            "Check sha: in config.yaml. It must be a commit that exists in the repository.",
        ),
        GitFailure::Other => problem(
            format!("Downloading {repo} failed. {detail}"),
            "Check the repository URL and your git access.",
        ),
    })
}

/// Names of presets that a collection offers (files in `presets/`), sorted.
pub fn available_presets(collection_dir: &Path) -> Vec<String> {
    let mut names = BTreeSet::new();
    if let Ok(entries) = std::fs::read_dir(collection_dir.join("presets")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "yaml") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    names.insert(stem.to_string());
                }
            }
        }
    }
    names.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    const SHA: &str = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";

    fn links(text: &str) -> Result<Vec<CollectionLink>> {
        parse_links(text, Path::new("/proj/openspec/config.yaml"))
    }

    fn message(result: Result<Vec<CollectionLink>>) -> String {
        result.unwrap_err().to_string()
    }

    #[test]
    fn no_presets_key_means_no_links() {
        assert!(links("").unwrap().is_empty());
        assert!(links("schema: spec-driven\n").unwrap().is_empty());
        assert!(links("presets:\n").unwrap().is_empty());
        // Broken YAML that never mentions presets is the lenient reader's problem.
        assert!(links("schema: [x\n").unwrap().is_empty());
    }

    #[test]
    fn broken_yaml_that_mentions_presets_is_an_error() {
        let text =
            format!("presets:\n  - repo: https://github.com/a/b\n    sha: {SHA}\n    use: [x\n");
        assert!(message(links(&text)).contains("can't be read"));
    }

    #[test]
    fn repo_and_folder_entries_parse() {
        let text = format!(
            "presets:\n  - repo: https://github.com/acme/presets\n    sha: {}\n    use: [strict-tdd, light]\n  - path: ../../coll\n    use: [mine]\n",
            SHA.to_ascii_uppercase()
        );
        let parsed = links(&text).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(
            parsed[0].source,
            CollectionSource::Repo {
                repo: "https://github.com/acme/presets".into(),
                sha: SHA.into()
            }
        );
        assert_eq!(parsed[0].use_names, ["strict-tdd", "light"]);
        assert_eq!(
            parsed[1].source,
            CollectionSource::Folder {
                dir: PathBuf::from("/proj/openspec/../../coll")
            }
        );
    }

    #[test]
    fn invalid_links_are_errors_with_a_fix() {
        let cases: &[(&str, &str)] = &[
            ("presets: x", "must be a list"),
            ("presets:\n  - x", "isn't a preset collection"),
            (
                "presets:\n  - path: a\n    use: [b]\n    foo: 1",
                "unknown field: foo",
            ),
            ("presets:\n  - path: a", "doesn't list any presets in use"),
            (
                "presets:\n  - path: a\n    use: []",
                "doesn't list any presets in use",
            ),
            ("presets:\n  - path: a\n    use: [Bad_Name]", "isn't valid"),
            ("presets:\n  - path: a\n    use: [x, x]", "more than once"),
            ("presets:\n  - use: [x]", "needs a repo or a path"),
            (
                "presets:\n  - repo: https://github.com/a/b\n    path: c\n    use: [x]",
                "both repo and path",
            ),
            (
                "presets:\n  - repo: https://github.com/a/b\n    use: [x]",
                "full hash",
            ),
            (
                "presets:\n  - repo: https://github.com/a/b\n    sha: abc123\n    use: [x]",
                "full hash",
            ),
            (
                "presets:\n  - path: a\n    sha: 3f9c\n    use: [x]",
                "sets sha with a path",
            ),
            (
                "presets:\n  - path: '~/x'\n    use: [x]",
                "can't be resolved",
            ),
            (
                "presets:\n  - path: 'C:x'\n    use: [x]",
                "can't be resolved",
            ),
            (
                "presets:\n  - path: a\n    use: [x]\n  - path: b\n    use: [x]",
                "two presets named 'x'",
            ),
        ];
        for (text, expected) in cases {
            let error = message(links(text));
            assert!(error.contains(expected), "{text:?} -> {error}");
            assert!(error.contains("\nFix: "), "{text:?} -> {error}");
        }
    }

    #[test]
    fn repo_urls_follow_the_accepted_forms() {
        for ok in [
            "https://github.com/acme/presets",
            "https://github.com/acme/presets.git",
            "ssh://git@github.com/acme/presets.git",
            "git@github.com:acme/presets.git",
        ] {
            assert_eq!(repo_url_problem(ok), None, "{ok}");
        }
        for bad in [
            "https://user:pw@github.com/acme/presets",
            "http://github.com/acme/presets",
            "file:///tmp/x",
            "-oProxyCommand=x",
            "https://github.com",
            "github.com/acme/presets",
            "https://github.com/a b",
        ] {
            assert!(repo_url_problem(bad).is_some(), "{bad}");
        }
    }

    #[test]
    fn cache_folder_names_follow_the_upstream_layout() {
        assert_eq!(
            repo_label("https://github.com/acme/openspec-presets.git"),
            "openspec-presets"
        );
        assert_eq!(repo_label("git@github.com:acme/my presets"), "my-presets");
        assert_eq!(repo_label("https://example.com/"), "example.com");
        assert_eq!(
            repo_label(&format!("https://x/{}", "a".repeat(60))).len(),
            40
        );
        assert_eq!(repo_label(".git"), "presets");
        // First 12 hex characters of sha256("abc").
        assert_eq!(repo_hash("abc"), "ba7816bf8f01");
        let path = cache_path(Path::new("/d/presets"), "abc", SHA);
        assert_eq!(path, Path::new("/d/presets/abc-ba7816bf8f01").join(SHA));
    }

    #[test]
    fn git_failures_are_classified_from_stderr() {
        assert_eq!(
            classify_git_stderr("fatal: Could not resolve host: github.com"),
            GitFailure::Offline
        );
        assert_eq!(
            classify_git_stderr("fatal: remote error: upload-pack: not our ref abc"),
            GitFailure::NoSuchCommit
        );
        // Newer git words a missing commit differently.
        assert_eq!(
            classify_git_stderr(
                "fatal: unable to read tree (3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e)"
            ),
            GitFailure::NoSuchCommit
        );
        assert_eq!(
            classify_git_stderr("fatal: something else"),
            GitFailure::Other
        );
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn collection(label: &str, preset: &str) -> TempDir {
        let dir = TempDir::new(label);
        write(&dir.join("presets/strict.yaml"), preset);
        dir
    }

    #[test]
    fn a_preset_loads_with_a_builtin_schema() {
        let coll = collection(
            "preset-builtin",
            "schema: spec-driven\ncontext: |\n  Hello\nrules:\n  proposal:\n    - Short\n",
        );
        let preset = load_preset(&coll, "strict").unwrap();
        assert_eq!(preset.schema, PresetSchema::BuiltIn("spec-driven".into()));
        assert_eq!(preset.context.as_deref(), Some("Hello\n"));
        assert_eq!(preset.rules["proposal"], ["Short"]);
        assert_eq!(preset.load_schema().unwrap().name, "spec-driven");
    }

    #[test]
    fn a_collection_schema_is_found_and_reported_as_a_preset_schema() {
        let coll = collection("preset-schema", "schema: tdd\n");
        let source = crate::schema::ResolvedSchema::builtin();
        // Write a minimal copy of the built-in schema under the collection.
        let schema_dir = coll.join("schemas/tdd");
        write(
            &schema_dir.join("schema.yaml"),
            "name: tdd\nversion: 1\ndescription: d\nartifacts:\n  - id: proposal\n    generates: proposal.md\n    description: p\n    template: proposal.md\n    requires: []\n",
        );
        write(&schema_dir.join("templates/proposal.md"), "# p\n");
        assert_eq!(source.name, "spec-driven");
        let preset = load_preset(&coll, "strict").unwrap();
        let schema = preset.load_schema().unwrap();
        assert_eq!(schema.name, "tdd");
        assert_eq!(schema.source, crate::schema::SchemaSource::Preset);
    }

    #[test]
    fn invalid_preset_files_are_errors_with_a_fix() {
        let cases: &[(&str, &str)] = &[
            ("rules:\n  proposal:\n    - x\n", "must set schema"),
            (
                "schema: spec-driven\nfoo: 1\n",
                "sets foo, which a preset can't set",
            ),
            (
                "schema: nonexistent\n",
                "isn't in its preset collection or built in",
            ),
            ("schema: [x\n", "can't be read"),
            ("schema: spec-driven\nrules: 5\n", "must be object"),
            ("schema: spec-driven\ncontext: [a]\n", "'context' field"),
            ("schema: ../x\n", "not a path"),
            ("- a\n", "must be a YAML mapping"),
        ];
        for (text, expected) in cases {
            let coll = collection("preset-invalid", text);
            let error = load_preset(&coll, "strict").unwrap_err().to_string();
            assert!(error.contains(expected), "{text:?} -> {error}");
            assert!(error.contains("\nFix: "), "{text:?} -> {error}");
        }
        let coll = collection("preset-missing", "schema: spec-driven\n");
        let error = load_preset(&coll, "other").unwrap_err().to_string();
        assert!(error.contains("no preset named 'other'"), "{error}");
    }

    #[test]
    fn context_and_rules_merge_preset_first() {
        assert_eq!(
            merge_context(Some(" a "), Some("b\n")).as_deref(),
            Some("a\n\nb")
        );
        assert_eq!(merge_context(None, Some("b")).as_deref(), Some("b"));
        assert_eq!(merge_context(Some("  "), Some("")), None);
        assert_eq!(merge_context(None, None), None);

        let coll = collection(
            "preset-merge",
            "schema: spec-driven\nrules:\n  proposal:\n    - from preset\n",
        );
        let preset = load_preset(&coll, "strict").unwrap();
        assert_eq!(
            merge_rules(Some(&preset), Some(vec!["from project".into()]), "proposal"),
            Some(vec!["from preset".into(), "from project".into()])
        );
        assert_eq!(
            merge_rules(Some(&preset), Some(vec!["p".into()]), "tasks"),
            Some(vec!["p".into()])
        );
        assert_eq!(
            merge_rules(Some(&preset), None, "proposal"),
            Some(vec!["from preset".into()])
        );
        assert_eq!(
            merge_rules(None, Some(vec!["p".into()]), "proposal"),
            Some(vec!["p".into()])
        );
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let output = std::process::Command::new("git")
            .args(["-c", "user.email=t@example.com", "-c", "user.name=t"])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    #[test]
    fn a_pinned_commit_is_downloaded_once_and_cached_without_git_metadata() {
        let origin = TempDir::new("preset-origin");
        git(&origin, &["init", "-q", "-b", "main", "."]);
        write(&origin.join("presets/strict.yaml"), "schema: spec-driven\n");
        git(&origin, &["add", "-A"]);
        git(&origin, &["commit", "-q", "-m", "one"]);
        let first = git(&origin, &["rev-parse", "HEAD"]);
        write(&origin.join("presets/strict.yaml"), "schema: no-spec\n");
        git(&origin, &["commit", "-q", "-am", "two"]);

        let cache = TempDir::new("preset-cache");
        let repo = origin.to_str().unwrap();
        let dir = ensure_cached(&cache, repo, &first, &git_download).unwrap();
        assert_eq!(dir, cache_path(&cache, repo, &first));
        // The pinned commit, not the branch tip, and no .git folder left behind.
        assert_eq!(
            load_preset(&dir, "strict").unwrap().schema.name(),
            "spec-driven"
        );
        assert!(!dir.join(".git").exists());

        // A second call never touches the network (the origin is gone).
        let calls = std::cell::Cell::new(0);
        let again = ensure_cached(&cache, repo, &first, &|_, _, _| {
            calls.set(calls.get() + 1);
            Ok(())
        })
        .unwrap();
        assert_eq!((again, calls.get()), (dir, 0));

        // No staging folders are left in the cache.
        let leftovers: Vec<_> =
            std::fs::read_dir(cache_path(&cache, repo, &first).parent().unwrap())
                .unwrap()
                .flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with(".tmp-"))
                .collect();
        assert!(leftovers.is_empty());
    }

    #[test]
    fn a_failed_download_leaves_no_finished_looking_folder() {
        let cache = TempDir::new("preset-cache-fail");
        let result = ensure_cached(&cache, "https://x/y", SHA, &|_, _, _| Err(anyhow!("boom")));
        assert!(result.is_err());
        assert!(!cache_path(&cache, "https://x/y", SHA).exists());
    }

    #[test]
    fn an_unknown_commit_is_reported_as_such() {
        let origin = TempDir::new("preset-origin-missing");
        git(&origin, &["init", "-q", "-b", "main", "."]);
        write(&origin.join("presets/strict.yaml"), "schema: spec-driven\n");
        git(&origin, &["add", "-A"]);
        git(&origin, &["commit", "-q", "-m", "one"]);
        let cache = TempDir::new("preset-cache-missing");
        let error = ensure_cached(&cache, origin.to_str().unwrap(), SHA, &git_download)
            .unwrap_err()
            .to_string();
        assert!(error.contains(&format!("has no commit {SHA}")), "{error}");
    }
}
