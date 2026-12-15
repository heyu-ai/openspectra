//! Presets (OpenSpec 2.4.0), read side: a project links a collection from
//! `<spec_dir>/config.yaml`, a change records `preset:` instead of `schema:`, and
//! `status` / `instructions` / `new change` follow it. Behaviours were probed
//! against OpenSpec 2.4.0 (docs/reverse-engineering/presets.md).

mod common;

use common::{git, spectra, TempDir};
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A project (`openspec/` as spec dir) next to a collection folder `coll/`.
struct Fixture {
    root: TempDir,
    data_home: TempDir,
}

impl Fixture {
    fn new(label: &str) -> Self {
        let root = TempDir::new(label);
        let data_home = TempDir::new(&format!("{label}-home"));
        git(&root, &["init", "-q"]);
        git(&root, &["config", "user.name", "Howie"]);
        git(&root, &["config", "user.email", "howie@example.com"]);
        let fixture = Self { root, data_home };
        let init = fixture.run(&["init", "--dir", "openspec"]);
        assert!(init.status.success(), "init failed: {init:?}");
        fixture
    }

    fn run(&self, args: &[&str]) -> Output {
        let mut command = spectra();
        command
            .args(args)
            .current_dir(&*self.root)
            // Where a downloaded collection is cached (macOS ignores XDG_DATA_HOME).
            .env("HOME", &*self.data_home)
            .env("XDG_DATA_HOME", self.data_home.join("data"));
        command.output().unwrap()
    }

    fn config(&self, text: &str) {
        write(&self.root.join("openspec/config.yaml"), text);
    }

    fn collection(&self) -> std::path::PathBuf {
        self.root.join("coll")
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn json(output: &Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

const LINKED: &str = "presets:\n  - path: ../coll\n    use: [strict]\n\ncontext: |\n  Project context.\nrules:\n  proposal:\n    - Project rule\n";

fn linked_fixture(label: &str) -> Fixture {
    let fixture = Fixture::new(label);
    write(
        &fixture.collection().join("presets/strict.yaml"),
        "schema: spec-driven\ncontext: |\n  Preset context.\nrules:\n  proposal:\n    - Preset rule\n  tasks:\n    - Preset task rule\n",
    );
    fixture.config(LINKED);
    fixture
}

#[test]
fn a_new_change_uses_the_first_linked_preset_and_records_no_schema() {
    let fixture = linked_fixture("presets-new");
    let created = fixture.run(&["new", "change", "add-x", "--json"]);
    let created = json(&created);
    assert_eq!(created["preset"], "strict");
    let metadata =
        std::fs::read_to_string(fixture.root.join("openspec/changes/add-x/.openspec.yaml"))
            .unwrap();
    assert!(
        metadata.starts_with("preset: strict\ncreated: "),
        "{metadata}"
    );
    assert!(!metadata.contains("schema:"), "{metadata}");
}

#[test]
fn schema_flag_means_no_preset_and_conflicts_with_preset() {
    let fixture = linked_fixture("presets-flags");
    let plain = fixture.run(&[
        "new",
        "change",
        "plain",
        "--schema",
        "spec-driven",
        "--json",
    ]);
    assert!(json(&plain).get("preset").is_none());
    let metadata =
        std::fs::read_to_string(fixture.root.join("openspec/changes/plain/.openspec.yaml"))
            .unwrap();
    assert!(metadata.starts_with("schema: spec-driven\n"), "{metadata}");

    let both = fixture.run(&[
        "new",
        "change",
        "both",
        "--schema",
        "spec-driven",
        "--preset",
        "strict",
    ]);
    assert!(!both.status.success());
    assert!(
        stderr(&both).contains("Choose either --preset or --schema"),
        "{both:?}"
    );

    let unknown = fixture.run(&["new", "change", "nope", "--preset", "other"]);
    assert!(!unknown.status.success());
    let message = stderr(&unknown);
    assert!(
        message.contains("no linked preset named 'other'"),
        "{message}"
    );
    assert!(message.contains("Linked presets: strict."), "{message}");
    // A rejected --preset leaves no change behind.
    assert!(!fixture.root.join("openspec/changes/nope").exists());
}

#[test]
fn status_and_instructions_follow_the_preset() {
    let fixture = linked_fixture("presets-status");
    assert!(fixture.run(&["new", "change", "add-x"]).status.success());

    let status = fixture.run(&["status", "--change", "add-x", "--json"]);
    let status = json(&status);
    assert_eq!(status["preset"], "strict");
    assert_eq!(status["schemaName"], "spec-driven");
    let human = stdout(&fixture.run(&["status", "--change", "add-x"]));
    assert!(
        human.starts_with("Change: add-x\nSchema: spec-driven\nPreset: strict\n"),
        "{human}"
    );

    let proposal = json(&fixture.run(&["instructions", "proposal", "--change", "add-x", "--json"]));
    assert_eq!(proposal["preset"], "strict");
    // Preset first, then the project's.
    assert_eq!(proposal["context"], "Preset context.\n\nProject context.");
    assert_eq!(
        proposal["rules"],
        serde_json::json!(["Preset rule", "Project rule"])
    );
    let tasks = json(&fixture.run(&["instructions", "tasks", "--change", "add-x", "--json"]));
    assert_eq!(tasks["rules"], serde_json::json!(["Preset task rule"]));
}

#[test]
fn a_change_without_a_preset_ignores_the_linked_presets() {
    let fixture = linked_fixture("presets-none");
    assert!(fixture
        .run(&["new", "change", "plain", "--schema", "spec-driven"])
        .status
        .success());
    let status = json(&fixture.run(&["status", "--change", "plain", "--json"]));
    assert!(status.get("preset").is_none());
    let proposal = json(&fixture.run(&["instructions", "proposal", "--change", "plain", "--json"]));
    assert!(proposal.get("preset").is_none());
    assert_eq!(proposal["context"], "Project context.");
    assert_eq!(proposal["rules"], serde_json::json!(["Project rule"]));
}

#[test]
fn a_collection_schema_beats_a_project_schema_with_the_same_name() {
    let fixture = Fixture::new("presets-schema");
    // Fork the built-in schema twice under the same name: one for the project, one for the collection.
    let fork = fixture.run(&["schema", "fork", "spec-driven", "tdd"]);
    assert!(fork.status.success(), "{fork:?}");
    let project_schema = fixture.root.join("openspec/schemas/tdd/schema.yaml");
    let text = std::fs::read_to_string(&project_schema).unwrap();
    assert!(text.contains("Create the proposal document that establishes WHY"));
    std::fs::write(
        &project_schema,
        text.replace(
            "Create the proposal document that establishes WHY",
            "PROJECT-COPY establishes WHY",
        ),
    )
    .unwrap();
    let coll_schema = fixture.collection().join("schemas/tdd");
    std::fs::create_dir_all(&coll_schema).unwrap();
    let copy = Command::new("cp")
        .args(["-R"])
        .arg(fixture.root.join("openspec/schemas/tdd/."))
        .arg(&coll_schema)
        .status()
        .unwrap();
    assert!(copy.success());
    std::fs::write(
        coll_schema.join("schema.yaml"),
        text.replace(
            "Create the proposal document that establishes WHY",
            "COLLECTION-COPY establishes WHY",
        ),
    )
    .unwrap();
    write(
        &fixture.collection().join("presets/strict.yaml"),
        "schema: tdd\n",
    );
    fixture.config("presets:\n  - path: ../coll\n    use: [strict]\n");

    assert!(fixture.run(&["new", "change", "add-x"]).status.success());
    let proposal = json(&fixture.run(&["instructions", "proposal", "--change", "add-x", "--json"]));
    assert_eq!(proposal["schemaName"], "tdd");
    assert!(
        proposal["instruction"]
            .as_str()
            .unwrap()
            .starts_with("COLLECTION-COPY"),
        "{proposal}"
    );
    // `--schema` still outranks the preset.
    let forced = json(&fixture.run(&[
        "instructions",
        "proposal",
        "--change",
        "add-x",
        "--schema",
        "tdd",
        "--json",
    ]));
    assert!(forced["instruction"]
        .as_str()
        .unwrap()
        .starts_with("PROJECT-COPY"));
}

#[test]
fn a_change_whose_preset_is_no_longer_linked_stops_with_a_fix() {
    let fixture = linked_fixture("presets-unlinked");
    assert!(fixture.run(&["new", "change", "add-x"]).status.success());
    fixture.config("schema: spec-driven\n");
    let status = fixture.run(&["status", "--change", "add-x"]);
    assert!(!status.status.success());
    let message = stderr(&status);
    assert!(
        message.contains("Change 'add-x' uses the preset 'strict', which isn't linked."),
        "{message}"
    );
    assert!(
        message.contains("This project doesn't link any presets."),
        "{message}"
    );
    assert!(message.contains("Fix: "), "{message}");
}

#[test]
fn bad_links_and_bad_presets_fail_loudly() {
    let fixture = linked_fixture("presets-bad");
    assert!(fixture.run(&["new", "change", "add-x"]).status.success());

    let cases: &[(&str, &str)] = &[
        (
            "presets:\n  - path: ../coll\n    use: [strict]\n    foo: 1\n",
            "unknown field: foo",
        ),
        (
            "presets:\n  - repo: https://github.com/a/b\n    use: [strict]\n",
            "full hash of a commit",
        ),
        (
            "presets:\n  - path: ../nowhere\n    use: [strict]\n",
            "isn't on this machine",
        ),
    ];
    for (config, expected) in cases {
        fixture.config(config);
        let status = fixture.run(&["status", "--change", "add-x"]);
        assert!(!status.status.success(), "{config}");
        assert!(
            stderr(&status).contains(expected),
            "{config} -> {}",
            stderr(&status)
        );
    }

    fixture.config(LINKED);
    write(
        &fixture.collection().join("presets/strict.yaml"),
        "rules:\n  proposal: [x]\n",
    );
    let status = fixture.run(&["status", "--change", "add-x"]);
    assert!(
        stderr(&status).contains("must set schema"),
        "{}",
        stderr(&status)
    );

    // The linked name has no file in the collection.
    std::fs::remove_file(fixture.collection().join("presets/strict.yaml")).unwrap();
    let status = fixture.run(&["status", "--change", "add-x"]);
    assert!(
        stderr(&status).contains("no preset named 'strict'"),
        "{}",
        stderr(&status)
    );
}

#[test]
fn a_pinned_repo_collection_is_read_from_the_cache() {
    let fixture = Fixture::new("presets-cache");
    let sha = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";
    let repo = "https://github.com/acme/openspec-presets";
    let data_dir = if cfg!(target_os = "macos") {
        fixture
            .data_home
            .join("Library/Application Support/openspec")
    } else {
        fixture.data_home.join("data/openspec")
    };
    let cached = spectra_core::presets::cache_path(&data_dir.join("presets"), repo, sha);
    write(
        &cached.join("presets/strict.yaml"),
        "schema: spec-driven\ncontext: from the cache\n",
    );
    fixture.config(&format!(
        "presets:\n  - repo: {repo}\n    sha: {sha}\n    use: [strict]\n"
    ));
    assert!(fixture.run(&["new", "change", "add-x"]).status.success());
    let proposal = json(&fixture.run(&["instructions", "proposal", "--change", "add-x", "--json"]));
    assert_eq!(proposal["context"], "from the cache");
}

#[test]
fn validate_accepts_the_preset_key_in_change_metadata() {
    let fixture = linked_fixture("presets-validate");
    assert!(fixture.run(&["new", "change", "add-x"]).status.success());
    let output = fixture.run(&["validate", "add-x", "--json", "--format", "openspec"]);
    let text = stdout(&output);
    assert!(!text.contains("Unrecognized key"), "{text}");
}
