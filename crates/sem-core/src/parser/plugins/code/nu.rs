//! Nushell. Calls are not linked: which command a call means depends on the imports of its file, and a link by
//! name alone is often wrong.

use tree_sitter::{Language, Node};

use super::languages::LanguageConfig;

pub(super) static CONFIG: LanguageConfig = LanguageConfig {
    id: "nu",
    extensions: &[".nu"],
    entity_node_types: &["decl_def", "decl_extern", "decl_module", "decl_alias", "stmt_const"],
    container_node_types: &["block"],
    call_entity_identifiers: &[],
    suppressed_nested_entities: &[],
    scope_boundary_types: &[],
    get_language: language,
    scope_resolve: None,
};

fn language() -> Option<Language> {
    Some(tree_sitter_nu::LANGUAGE.into())
}

/// The kind of thing a declaration makes.
pub(super) fn entity_type(node_type: &str) -> Option<&'static str> {
    match node_type {
        "decl_def" => Some("function"),
        "decl_module" => Some("module"),
        "decl_extern" => Some("extern"),
        "decl_alias" => Some("alias"),
        "stmt_const" => Some("constant"),
        _ => None,
    }
}

/// The name of a declaration. The grammar has no `name` field, because a command can have spaces in quotes.
pub(super) fn name_node<'a>(node: Node<'a>) -> Option<Node<'a>> {
    entity_type(node.kind())?;
    ["quoted_name", "unquoted_name", "var_name"]
        .iter()
        .find_map(|field| node.child_by_field_name(field))
}

pub(super) fn name(node: Node, source: &[u8]) -> Option<String> {
    let text = name_node(node)?.utf8_text(source).ok()?;
    Some(text.trim_matches(['"', '\'', '`']).to_string())
}
