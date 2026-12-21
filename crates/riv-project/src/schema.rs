use serde::Serialize;

#[derive(Clone, Debug)]
pub struct SchemaQuery {
    pub name: Option<String>,
    pub search: Option<String>,
    pub animatable: bool,
    pub bindable: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SchemaProperty {
    pub name: String,
    pub key: u16,
    pub kind: String,
    pub animatable: bool,
    pub bindable: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct SchemaType {
    pub name: String,
    pub type_key: u16,
    pub properties: Vec<SchemaProperty>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SchemaResult {
    pub types: Vec<SchemaType>,
}

pub fn lookup_schema(query: &SchemaQuery) -> SchemaResult {
    let mut types = phase1_types();
    if let Some(search) = &query.search {
        let needle = search.to_ascii_lowercase();
        types.retain(|t| t.name.to_ascii_lowercase().contains(&needle));
    }
    if let Some(name) = &query.name {
        types.retain(|t| t.name.eq_ignore_ascii_case(name));
    }
    if query.animatable {
        for ty in &mut types {
            ty.properties.retain(|p| p.animatable);
        }
    }
    if query.bindable {
        for ty in &mut types {
            ty.properties.retain(|p| p.bindable);
        }
    }
    SchemaResult { types }
}

fn phase1_types() -> Vec<SchemaType> {
    vec![
        ty("Artboard", 1, vec![
            prop("name", 4, "string", false, false),
            prop("width", 7, "float", true, true),
            prop("height", 8, "float", true, true),
            prop("originX", 11, "float", true, true),
            prop("originY", 12, "float", true, true),
        ]),
        ty("Shape", 3, vec![
            prop("name", 4, "string", false, false),
            prop("x", 13, "float", true, true),
            prop("y", 14, "float", true, true),
        ]),
        ty("Rectangle", 7, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
            prop("originX", 123, "float", true, true),
            prop("originY", 124, "float", true, true),
        ]),
        ty("Fill", 20, vec![prop("name", 4, "string", false, false)]),
        ty("SolidColor", 18, vec![prop("colorValue", 37, "color", true, true)]),
    ]
}

fn ty(name: &str, type_key: u16, properties: Vec<SchemaProperty>) -> SchemaType {
    SchemaType {
        name: name.into(),
        type_key,
        properties,
    }
}

fn prop(name: &str, key: u16, kind: &str, animatable: bool, bindable: bool) -> SchemaProperty {
    SchemaProperty {
        name: name.into(),
        key,
        kind: kind.into(),
        animatable,
        bindable,
    }
}
