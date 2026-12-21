use crate::binary::Reader;
use crate::model::{FieldKind, Header, Property, PropertyValue, RivFile, RivObject};
use crate::property_fields::property_field_id;
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadError {
    pub offset: usize,
    pub message: String,
}

impl ReadError {
    pub fn truncated(offset: usize) -> Self {
        Self {
            offset,
            message: "file ended while reading".into(),
        }
    }

    pub fn invalid(offset: usize, message: impl Into<String>) -> Self {
        Self {
            offset,
            message: message.into(),
        }
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.message, self.offset)
    }
}

impl std::error::Error for ReadError {}

pub fn read_riv(bytes: &[u8]) -> Result<RivFile, ReadError> {
    let mut reader = Reader::new(bytes);
    let fingerprint = reader.read_exact(4)?;
    if fingerprint != b"RIVE" {
        return Err(ReadError::invalid(0, "missing RIVE fingerprint"));
    }
    let major = reader.read_varuint()?;
    if major != 7 {
        return Err(ReadError::invalid(
            reader.position(),
            format!("unsupported major version {major}"),
        ));
    }
    let minor = reader.read_varuint()?;
    let file_id = reader.read_varuint()?;

    let mut toc_keys = Vec::new();
    loop {
        let key = reader.read_varuint()?;
        if key == 0 {
            break;
        }
        if key > u16::MAX as u64 {
            return Err(ReadError::invalid(reader.position(), "ToC key out of range"));
        }
        toc_keys.push(key as u16);
    }

    let mut toc = Vec::new();
    let mut toc_map = HashMap::new();
    let mut current_bit = 8u32;
    let mut current_word = 0u32;
    for key in toc_keys {
        if current_bit == 8 {
            current_word = reader.read_u32()?;
            current_bit = 0;
        }
        let bits = ((current_word >> current_bit) & 3) as u8;
        let kind = FieldKind::from_toc_bits(bits);
        toc.push((key, kind));
        toc_map.insert(key, kind);
        current_bit += 2;
    }

    let mut objects = Vec::new();
    while !reader.is_empty() {
        let type_key = reader.read_varuint()?;
        if type_key > u16::MAX as u64 {
            return Err(ReadError::invalid(
                reader.position(),
                "object type key out of range",
            ));
        }
        let mut object = RivObject::new(type_key as u16);
        loop {
            let key = reader.read_varuint()?;
            if key == 0 {
                break;
            }
            if key > u16::MAX as u64 {
                return Err(ReadError::invalid(
                    reader.position(),
                    "property key out of range",
                ));
            }
            let key = key as u16;
            let kind = field_kind(key, &toc_map).ok_or_else(|| {
                ReadError::invalid(
                    reader.position(),
                    format!("property {key} has no field type in the registry or ToC"),
                )
            })?;
            let value = read_value(&mut reader, kind)?;
            object.properties.push(Property { key, kind, value });
        }
        objects.push(object);
    }

    Ok(RivFile {
        header: Header {
            major,
            minor,
            file_id,
            toc,
        },
        objects,
    })
}

fn field_kind(key: u16, toc: &HashMap<u16, FieldKind>) -> Option<FieldKind> {
    if let Some(kind) = FieldKind::from_id(property_field_id(key)) {
        return Some(kind);
    }
    toc.get(&key).copied()
}

fn read_value(reader: &mut Reader<'_>, kind: FieldKind) -> Result<PropertyValue, ReadError> {
    Ok(match kind {
        FieldKind::Uint => PropertyValue::Uint(reader.read_varuint()?),
        FieldKind::Bytes => {
            let len = reader.read_varuint()? as usize;
            PropertyValue::Bytes(reader.read_exact(len)?.to_vec())
        }
        FieldKind::Float => PropertyValue::Float(reader.read_f32()?),
        FieldKind::Color => PropertyValue::Color(reader.read_u32()?),
        FieldKind::Bool => PropertyValue::Bool(reader.read_u8()? == 1),
    })
}
