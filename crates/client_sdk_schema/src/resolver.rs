use std::{collections::HashMap, fs, path::Path};

use indexmap::IndexMap;

use crate::{Parameter, ParameterType, Schema, SdkVersion};

/// External keys retain their file name so local and V2 entities can share a name.
pub fn external_resource(key: &str) -> Option<(&str, &str)> {
    key.split_once("#/resources/")
        .filter(|(file, _)| !file.is_empty())
}

impl Schema {
    pub fn read(path: &Path) -> Result<Self, String> {
        let contents = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_yaml_ng::from_str(&contents).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn resolve_resources(&self, path: &Path) -> Result<IndexMap<String, Parameter>, String> {
        let mut index = self.build_resource_index();
        let mut files = HashMap::new();
        let mut imports = IndexMap::new();
        for (owner, parameter) in &index {
            visit_refs(parameter, &mut |key| {
                let Some((file, resource)) = external_resource(key) else {
                    return if index.contains_key(key) {
                        Ok(())
                    } else {
                        Err(format!("{owner}: missing resource {key}"))
                    };
                };
                if self.sdk_version != SdkVersion::V1
                    || !file.starts_with("./")
                    || file[2..].contains(['/', '\\'])
                    || !file.ends_with(".yml") && !file.ends_with(".yaml")
                    || !resource.starts_with("entity/")
                {
                    return Err(format!(
                        "{owner}: expected a sibling V2 entity reference, got {key}"
                    ));
                }
                if !files.contains_key(file) {
                    let other = Schema::read(&path.with_file_name(&file[2..]))?;
                    if other.sdk_version != SdkVersion::V2 {
                        return Err(format!("{owner}: expected a V2 schema in {file}"));
                    }
                    files.insert(file.to_owned(), other.build_resource_index());
                }
                let target = files[file]
                    .get(resource)
                    .ok_or_else(|| format!("{owner}: missing resource {key}"))?;
                imports.insert(key.to_owned(), target.clone());
                Ok(())
            })?;
        }
        index.extend(imports);
        Ok(index)
    }
}

fn visit_refs(
    parameter: &Parameter,
    visit: &mut impl FnMut(&str) -> Result<(), String>,
) -> Result<(), String> {
    match &parameter.r#type {
        ParameterType::ResourceRef(reference) => visit(reference.resource_ref()),
        ParameterType::Array { items, .. } => visit_refs(items, visit),
        ParameterType::Object { properties, .. }
        | ParameterType::Error { properties, .. }
        | ParameterType::OneOf { properties, .. } => {
            properties.values().try_for_each(|p| visit_refs(p, visit))
        }
        ParameterType::Union { types, .. } => types
            .iter()
            .try_for_each(|v| visit_refs(&v.parameter, visit)),
        ParameterType::Intersection { types, .. } => {
            types.iter().try_for_each(|p| visit_refs(p, visit))
        }
        _ => Ok(()),
    }
}
