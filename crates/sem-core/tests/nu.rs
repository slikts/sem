//! Nushell, from the outside: what `sem` lists, and which edits it counts as a change.
#![cfg(feature = "lang-nu")]

use sem_core::model::entity::SemanticEntity;
use sem_core::parser::graph::EntityGraph;
use sem_core::parser::plugins::create_default_registry;
use sem_core::parser::registry::detect_ext_from_content;

fn entities(source: &str) -> Vec<SemanticEntity> {
    create_default_registry().extract_entities("a.nu", source)
}

fn only(source: &str) -> SemanticEntity {
    let mut found = entities(source);
    assert_eq!(found.len(), 1, "{found:?}");
    found.remove(0)
}

#[test]
fn declarations_have_their_names_and_kinds() {
    let source = r#"
const LIMIT = 5
export alias ll = ls -l
extern "git push" [--force]
export def "db migrate" [--dry-run]: nothing -> string { "done" }
def --env go [dir: path] { cd $dir }
module build {
    export def main [] { "built" }
}
"#;
    let found: Vec<(String, String)> =
        entities(source).into_iter().map(|e| (e.entity_type, e.name)).collect();
    let expected = [
        ("constant", "LIMIT"),
        ("alias", "ll"),
        ("extern", "git push"),
        ("function", "db migrate"),
        ("function", "go"),
        ("module", "build"),
        ("function", "main"),
    ];
    assert_eq!(found, expected.map(|(t, n)| (t.to_string(), n.to_string())));
}

#[test]
fn formatting_and_a_new_name_are_not_a_new_structure() {
    let before = only("def \"a b\" [x: int] { $x + 1 }\n");
    let formatted = only("def \"a b\" [x: int] {\n    # Next\n    $x + 1\n}\n");
    let renamed = only("def \"a c\" [x: int] { $x + 1 }\n");
    let changed = only("def \"a b\" [x: int] { $x + 2 }\n");
    assert_eq!(before.structural_hash, formatted.structural_hash);
    assert_eq!(before.structural_hash, renamed.structural_hash);
    assert_ne!(before.structural_hash, changed.structural_hash);
}

#[test]
fn a_script_without_an_extension_is_found_by_its_first_line() {
    for line in ["#!/usr/bin/env nu", "#!/usr/bin/env -S nu --stdin", "#!/usr/bin/env nus"] {
        assert_eq!(detect_ext_from_content(line).as_deref(), Some(".nu"), "{line}");
    }
}

#[test]
fn calls_are_not_linked() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.nu"), "export def query [] { 1 }\ndef table [] { $env.query | sort }\ndef both [] { query | table }\n").unwrap();
    std::fs::write(dir.path().join("b.nu"), "def rows [] { stor open | query db \"SELECT 1\" }\n").unwrap();
    let files = ["a.nu".to_string(), "b.nu".to_string()];
    let (graph, _) = EntityGraph::build(dir.path(), &files, &create_default_registry());
    assert!(graph.edges.is_empty(), "{:?}", graph.edges);
}
