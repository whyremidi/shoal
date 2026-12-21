mod compile;
mod diagnostic;
mod import;
mod manifest;
mod rml;
mod schema;

pub use compile::{compile_project, CompiledProject};
pub use diagnostic::{Diagnostic, Severity};
pub use import::{agents_md, import_riv, ImportReport};
pub use manifest::{load_manifest, Manifest};
pub use rml::parse_project_rml;
pub use schema::{lookup_schema, SchemaQuery, SchemaResult};

pub const PROJECT_MANIFEST: &str = "rive-stack.toml";
pub const AGENTS_FILE: &str = "AGENTS.md";
