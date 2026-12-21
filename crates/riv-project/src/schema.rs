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
    let mut types = vec![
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
    ];
    types.extend(phase2_types());
    types
}

fn phase2_types() -> Vec<SchemaType> {
    vec![
        ty("Ellipse", 4, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
        ]),
        ty("Triangle", 8, vec![
            prop("width", 20, "float", true, true),
            prop("height", 21, "float", true, true),
        ]),
        ty("Polygon", 51, vec![prop("points", 0, "uint", false, false)]),
        ty("Star", 52, vec![prop("points", 0, "uint", false, false)]),
        ty("Stroke", 24, vec![prop("thickness", 47, "float", true, true)]),
        ty("LinearGradient", 22, vec![
            prop("startX", 42, "float", true, true),
            prop("endX", 0, "float", true, true),
        ]),
        ty("Image", 100, vec![prop("asset", 206, "string", false, false)]),
        ty("Text", 134, vec![
            prop("width", 285, "float", true, true),
            prop("height", 286, "float", true, true),
            prop("align", 281, "uint", true, true),
        ]),
        ty("TextValueRun", 135, vec![prop("text", 268, "string", false, false)]),
        ty("LinearAnimation", 31, vec![prop("name", 55, "string", false, false)]),
        ty("NestedArtboard", 92, vec![prop("artboard", 197, "string", false, false)]),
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
