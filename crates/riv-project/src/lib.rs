mod assets;
mod audio;
mod compile;
mod data;
mod diagnostic;
mod import;
mod layout;
mod manifest;
mod phase3;
mod rml;
mod schema;

pub use compile::{compile_project, CompiledProject};
pub use diagnostic::{Diagnostic, Severity};
pub use import::{agents_md, import_riv, ImportReport};
pub use manifest::{load_manifest, manifest_path, Manifest};
pub use rml::{parse_project_rml, RmlNode};
pub mod rml_node {
    pub use crate::rml::RmlNode;
}
pub use schema::{lookup_schema, SchemaQuery, SchemaResult};

pub const PROJECT_MANIFEST: &str = "shoal.toml";
pub const LEGACY_PROJECT_MANIFEST: &str = "rive-stack.toml";
pub const AGENTS_FILE: &str = "AGENTS.md";
