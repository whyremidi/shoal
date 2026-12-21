use crate::model::RivFile;
use crate::{
    TYPE_ARTBOARD, TYPE_FILE_ASSET_CONTENTS, TYPE_LINEAR_ANIMATION, TYPE_MANIFEST_ASSET,
    TYPE_SCRIPT_ASSET, TYPE_SHADER_ASSET, TYPE_STATE_MACHINE,
};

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

fn is_asset_type(key: u16) -> bool {
    matches!(
        key,
        99 | 103 | 104 | 105 | 141 | 406 | 422 | 649 | 971 | 1071
    )
}
