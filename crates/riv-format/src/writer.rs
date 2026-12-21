use crate::binary::Writer;
use crate::model::{FieldKind, PropertyValue, RivFile};
use crate::property_fields::property_field_id;

pub fn write_riv(file: &RivFile) -> Vec<u8> {
    let mut writer = Writer::new();
    writer.write_bytes(b"RIVE");
    writer.write_varuint(file.header.major);
    writer.write_varuint(file.header.minor);
    writer.write_varuint(file.header.file_id);

    let toc = toc_for_write(file);
    for (key, _) in &toc {
        writer.write_varuint(u64::from(*key));
    }
    writer.write_varuint(0);

    // RuntimeHeader reads one uint32 for every four ToC keys, two bits each.
    let mut word = 0u32;
    let mut bit = 0u32;
    for (_, kind) in &toc {
        word |= u32::from(kind.toc_bits()) << bit;
        bit += 2;
        if bit == 8 {
            writer.write_u32(word);
            word = 0;
            bit = 0;
        }
    }
    if bit != 0 {
        writer.write_u32(word);
    }

    for object in &file.objects {
        writer.write_varuint(u64::from(object.type_key));
        for property in &object.properties {
            writer.write_varuint(u64::from(property.key));
            write_value(&mut writer, property.kind, &property.value);
        }
        writer.write_varuint(0);
    }
    writer.bytes
}

fn toc_for_write(file: &RivFile) -> Vec<(u16, FieldKind)> {
    if !file.header.toc.is_empty() {
        return file.header.toc.clone();
    }
    let mut keys: Vec<(u16, FieldKind)> = Vec::new();
    for object in &file.objects {
        for property in &object.properties {
            if keys.iter().any(|(k, _)| *k == property.key) {
                continue;
            }
            // Baseline properties known since major 7 do not need a ToC entry
            // for current runtimes, but unknown keys do. Emitting every used
            // key keeps a generated file readable if a later reader only has
            // the ToC.
            let kind = FieldKind::from_id(property_field_id(property.key)).unwrap_or(property.kind);
            keys.push((property.key, kind));
        }
    }
    keys.sort_by_key(|(k, _)| *k);
    keys
}

fn write_value(writer: &mut Writer, kind: FieldKind, value: &PropertyValue) {
    match (kind, value) {
        (FieldKind::Uint, PropertyValue::Uint(v)) => writer.write_varuint(*v),
        (FieldKind::Bytes, PropertyValue::Bytes(v)) => {
            writer.write_varuint(v.len() as u64);
            writer.write_bytes(v);
        }
        (FieldKind::Float, PropertyValue::Float(v)) => writer.write_f32(*v),
        (FieldKind::Color, PropertyValue::Color(v)) => writer.write_u32(*v),
        (FieldKind::Bool, PropertyValue::Bool(v)) => writer.write_u8(u8::from(*v)),
        (_, PropertyValue::Uint(v)) => writer.write_varuint(*v),
        (_, PropertyValue::Bytes(v)) => {
            writer.write_varuint(v.len() as u64);
            writer.write_bytes(v);
        }
        (_, PropertyValue::Float(v)) => writer.write_f32(*v),
        (_, PropertyValue::Color(v)) => writer.write_u32(*v),
        (_, PropertyValue::Bool(v)) => writer.write_u8(u8::from(*v)),
    }
}
