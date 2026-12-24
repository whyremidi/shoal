use crate::model::RivFile;
use crate::{
    TYPE_ARTBOARD, TYPE_FILE_ASSET_CONTENTS, TYPE_LINEAR_ANIMATION, TYPE_MANIFEST_ASSET,
    TYPE_SCRIPT_ASSET, TYPE_SHADER_ASSET, TYPE_STATE_MACHINE,
};

const TYPE_SCRIPT_MODULE_ASSET: u16 = 1071;
const PROP_MODULE_LANGUAGE: u16 = 1087;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexSpaces {
    pub artboards: Vec<usize>,
    pub assets: Vec<usize>,
    pub animations: Vec<usize>,
    pub state_machines: Vec<usize>,
    pub objects: usize,
}

pub fn resolve_indexes(file: &RivFile) -> IndexSpaces {
    let mut spaces = IndexSpaces {
        objects: file.objects.len(),
        ..IndexSpaces::default()
    };
    for (index, object) in file.objects.iter().enumerate() {
        match object.type_key {
            TYPE_ARTBOARD => spaces.artboards.push(index),
            TYPE_LINEAR_ANIMATION => spaces.animations.push(index),
            TYPE_STATE_MACHINE => spaces.state_machines.push(index),
            TYPE_FILE_ASSET_CONTENTS | TYPE_MANIFEST_ASSET | TYPE_SCRIPT_ASSET | TYPE_SHADER_ASSET => {
                spaces.assets.push(index)
            }
            key if is_asset_type(key) => spaces.assets.push(index),
            _ => {}
        }
    }
    spaces
}

/// Indexes of the records official product runtimes refuse without a Rive
/// signature: every `ShaderAsset` and every Luau `ScriptAsset`. A `ScriptAsset`
/// is AnimaScript, which needs no signature, when it has no contents of its own
/// and the file carries a `language` 1 module.
pub fn signature_required(file: &RivFile) -> Vec<usize> {
    let has_animascript_module = file.objects.iter().any(|object| {
        object.type_key == TYPE_SCRIPT_MODULE_ASSET
            && object
                .property(PROP_MODULE_LANGUAGE)
                .and_then(|property| property.value.as_uint())
                == Some(1)
    });
    file.objects
        .iter()
        .enumerate()
        .filter(|(index, object)| match object.type_key {
            TYPE_SHADER_ASSET => true,
            TYPE_SCRIPT_ASSET => !has_animascript_module || has_own_contents(file, *index),
            _ => false,
        })
        .map(|(index, _)| index)
        .collect()
}

/// Contents belong to the latest file asset record before them.
fn has_own_contents(file: &RivFile, asset: usize) -> bool {
    file.objects[asset + 1..]
        .iter()
        .take_while(|object| {
            !is_asset_type(object.type_key)
                && !matches!(
                    object.type_key,
                    TYPE_SCRIPT_ASSET | TYPE_SHADER_ASSET | TYPE_MANIFEST_ASSET
                )
        })
        .any(|object| object.type_key == TYPE_FILE_ASSET_CONTENTS)
}

fn is_asset_type(key: u16) -> bool {
    matches!(
        key,
        99 | 103 | 104 | 105 | 141 | 406 | 422 | 649 | 971 | 1071
    )
}
