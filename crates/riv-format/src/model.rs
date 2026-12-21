#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Uint,
    Bytes,
    Float,
    Color,
    Bool,
}

impl FieldKind {
    pub fn from_id(id: i8) -> Option<Self> {
        match id {
            0 => Some(Self::Uint),
            1 => Some(Self::Bytes),
            2 => Some(Self::Float),
            3 => Some(Self::Color),
            4 => Some(Self::Bool),
            _ => None,
        }
    }

    pub fn toc_bits(self) -> u8 {
        match self {
            Self::Uint | Self::Bool => 0,
            Self::Bytes => 1,
            Self::Float => 2,
            Self::Color => 3,
        }
    }

    pub fn from_toc_bits(bits: u8) -> Self {
        match bits & 3 {
            0 => Self::Uint,
            1 => Self::Bytes,
            2 => Self::Float,
            _ => Self::Color,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyValue {
    Uint(u64),
    Bytes(Vec<u8>),
    Float(f32),
    Color(u32),
    Bool(bool),
}

impl PropertyValue {
    pub fn as_uint(&self) -> Option<u64> {
        match self {
            Self::Uint(v) => Some(*v),
            Self::Bool(v) => Some(u64::from(*v)),
            _ => None,
        }
    }

    pub fn as_f32(&self) -> Option<f32> {
        match self {
            Self::Float(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Bytes(v) => std::str::from_utf8(v).ok(),
            _ => None,
        }
    }

    pub fn as_color(&self) -> Option<u32> {
        match self {
            Self::Color(v) => Some(*v),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Property {
    pub key: u16,
    pub kind: FieldKind,
    pub value: PropertyValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RivObject {
    pub type_key: u16,
    pub properties: Vec<Property>,
}

impl RivObject {
    pub fn new(type_key: u16) -> Self {
        Self {
            type_key,
            properties: Vec::new(),
        }
    }

    pub fn property(&self, key: u16) -> Option<&Property> {
        self.properties.iter().find(|p| p.key == key)
    }

    pub fn set(&mut self, key: u16, kind: FieldKind, value: PropertyValue) {
        if let Some(existing) = self.properties.iter_mut().find(|p| p.key == key) {
            existing.kind = kind;
            existing.value = value;
            return;
        }
        self.properties.push(Property { key, kind, value });
    }

    pub fn name(&self) -> Option<&str> {
        self.property(crate::PROP_NAME).and_then(|p| p.value.as_str())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub major: u64,
    pub minor: u64,
    pub file_id: u64,
    pub toc: Vec<(u16, FieldKind)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RivFile {
    pub header: Header,
    pub objects: Vec<RivObject>,
}

pub const FORMAT_MAJOR: u64 = 7;
pub const FORMAT_MINOR: u64 = 6;

impl RivFile {
    pub fn new_empty() -> Self {
        Self {
            header: Header {
                major: FORMAT_MAJOR,
                minor: FORMAT_MINOR,
                file_id: 0,
                toc: Vec::new(),
            },
            objects: Vec::new(),
        }
    }
}
