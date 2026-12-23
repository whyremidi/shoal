//! Data-binding object helpers for splash-free `.riv` 7.6 writes.
//! Keys come from the MIT generated headers.

use crate::model::{FieldKind, PropertyValue, RivObject};

pub const TYPE_VIEW_MODEL: u16 = 435;
pub const TYPE_VIEW_MODEL_INSTANCE: u16 = 437;
pub const TYPE_DATA_BIND: u16 = 446;
pub const TYPE_DATA_BIND_CONTEXT: u16 = 447;
pub const TYPE_DATA_BIND_PATH: u16 = 643;
pub const TYPE_SCRIPT_CONVERTER: u16 = 629;

pub const PROP_COMPONENT_NAME: u16 = 4;
pub const PROP_VIEW_MODEL_NAME: u16 = 557;
pub const PROP_VIEW_MODEL_TYPE: u16 = 981;
pub const PROP_COMPONENT_PROPS: u16 = 957;
pub const PROP_INSTANCE_VIEW_MODEL: u16 = 566;
pub const PROP_INSTANCE_PROPERTY: u16 = 554;
pub const PROP_ARTBOARD_VIEW_MODEL: u16 = 583;
pub const PROP_BIND_PROPERTY: u16 = 586;
pub const PROP_BIND_FLAGS: u16 = 587;
pub const PROP_BIND_PATH: u16 = 588;
pub const PROP_BIND_CONVERTER: u16 = 660;
pub const PROP_CONVERTER_NAME: u16 = 662;
pub const PROP_NESTED_STATEFUL: u16 = 1014;

pub const FLAG_TO_SOURCE: u32 = 1 << 0;
pub const FLAG_TWO_WAY: u32 = 1 << 1;
pub const FLAG_ONCE: u32 = 1 << 2;
pub const FLAG_SOURCE_TO_TARGET_FIRST: u32 = 1 << 3;
pub const FLAG_NAME_BASED: u32 = 1 << 4;

pub fn encode_path(ids: &[u32]) -> Vec<u8> {
    let mut out = Vec::new();
    for id in ids {
        write_varuint(&mut out, u64::from(*id));
    }
    out
}

pub fn write_varuint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

pub fn set_bytes(object: &mut RivObject, key: u16, value: impl Into<Vec<u8>>) {
    object.set(key, FieldKind::Bytes, PropertyValue::Bytes(value.into()));
}

pub fn set_uint(object: &mut RivObject, key: u16, value: u64) {
    object.set(key, FieldKind::Uint, PropertyValue::Uint(value));
}

pub fn set_float(object: &mut RivObject, key: u16, value: f32) {
    object.set(key, FieldKind::Float, PropertyValue::Float(value));
}

pub fn set_bool(object: &mut RivObject, key: u16, value: bool) {
    object.set(key, FieldKind::Bool, PropertyValue::Bool(value));
}

pub fn set_color(object: &mut RivObject, key: u16, value: u32) {
    object.set(key, FieldKind::Color, PropertyValue::Color(value));
}

pub fn converter_object(type_key: u16, name: Option<&str>) -> RivObject {
    let mut object = RivObject::new(type_key);
    if let Some(name) = name {
        // Runtime reads converter names from key 662. Key 4 keeps the authored
        // name visible to readers that only look at the component name.
        set_bytes(&mut object, PROP_CONVERTER_NAME, name.as_bytes().to_vec());
        set_bytes(&mut object, PROP_COMPONENT_NAME, name.as_bytes().to_vec());
    }
    object
}

pub fn view_model_object(name: Option<&str>, view_model_type: u64) -> RivObject {
    let mut object = RivObject::new(TYPE_VIEW_MODEL);
    if let Some(name) = name {
        set_bytes(&mut object, PROP_VIEW_MODEL_NAME, name.as_bytes().to_vec());
    }
    if view_model_type != 0 {
        set_uint(&mut object, PROP_VIEW_MODEL_TYPE, view_model_type);
    }
    object
}

pub fn data_bind_context(
    property_key: u32,
    flags: u32,
    path: &[u32],
    converter: Option<u64>,
) -> RivObject {
    let mut object = RivObject::new(TYPE_DATA_BIND_CONTEXT);
    set_uint(&mut object, PROP_BIND_PROPERTY, u64::from(property_key));
    if flags != 0 {
        set_uint(&mut object, PROP_BIND_FLAGS, u64::from(flags));
    }
    set_bytes(&mut object, PROP_BIND_PATH, encode_path(path));
    if let Some(converter) = converter {
        set_uint(&mut object, PROP_BIND_CONVERTER, converter);
    }
    object
}
