mod binary;
pub mod data;
mod indexes;
mod model;
pub mod property_fields;
mod reader;
mod splash;
mod writer;

pub use indexes::{resolve_indexes, signature_required, IndexSpaces};
pub use model::{
    FieldKind, Header, Property, PropertyValue, RivFile, RivObject, FORMAT_MAJOR, FORMAT_MINOR,
};
pub use property_fields::type_name;
pub use reader::{read_riv, ReadError};
pub use splash::{
    is_inserted_splash_name, is_splash_authoring_type, splash_findings, SplashFinding,
};
pub use writer::write_riv;

pub const TYPE_ARTBOARD: u16 = 1;
pub const TYPE_NODE: u16 = 2;
pub const TYPE_SHAPE: u16 = 3;
pub const TYPE_RECTANGLE: u16 = 7;
pub const TYPE_SOLID_COLOR: u16 = 18;
pub const TYPE_FILL: u16 = 20;
pub const TYPE_BACKBOARD: u16 = 23;
pub const TYPE_LINEAR_ANIMATION: u16 = 31;
pub const TYPE_STATE_MACHINE: u16 = 53;
pub const TYPE_FILE_ASSET_CONTENTS: u16 = 106;
pub const TYPE_SCRIPT_ASSET: u16 = 529;
pub const TYPE_MANIFEST_ASSET: u16 = 642;
pub const TYPE_SHADER_ASSET: u16 = 970;

pub const PROP_NAME: u16 = 4;
pub const PROP_PARENT_ID: u16 = 5;
pub const PROP_WIDTH: u16 = 7;
pub const PROP_HEIGHT: u16 = 8;
pub const PROP_ORIGIN_X_ARTBOARD: u16 = 11;
pub const PROP_ORIGIN_Y_ARTBOARD: u16 = 12;
pub const PROP_X: u16 = 13;
pub const PROP_Y: u16 = 14;
pub const PROP_PATH_WIDTH: u16 = 20;
pub const PROP_PATH_HEIGHT: u16 = 21;
pub const PROP_COLOR: u16 = 37;
pub const PROP_PATH_ORIGIN_X: u16 = 123;
pub const PROP_PATH_ORIGIN_Y: u16 = 124;
pub const PROP_FILE_BYTES: u16 = 212;
pub const PROP_CDN_UUID: u16 = 359;
pub const PROP_SIGNATURE: u16 = 911;
