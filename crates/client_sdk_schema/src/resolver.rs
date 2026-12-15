use std::{collections::HashMap, fs, path::Path};

use indexmap::IndexMap;

use crate::{Parameter, ParameterType, Resource, Schema, SdkVersion};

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
            visit_types(parameter, &mut |kind| {
                let ParameterType::ResourceRef(reference) = kind else {
                    return Ok(());
                };
                let key = reference.resource_ref();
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

    /// TypeScript also emits types for inline method parameters.
    pub fn uses_json_value(&self) -> bool {
        self.resources.uses_json_value()
            || self.methods.values().any(|method| {
                std::iter::once(&method.input)
                    .chain(&method.output)
                    .chain(
                        method
                            .callbacks
                            .iter()
                            .flat_map(|callbacks| callbacks.values())
                            .flat_map(|callback| callback.input.values()),
                    )
                    .any(uses_json_value)
            })
    }
}

impl Resource {
    pub fn uses_json_value(&self) -> bool {
        match self {
            Self::SubResources(children) => children.values().any(Self::uses_json_value),
            Self::Parameter(parameter) => uses_json_value(parameter),
        }
    }
}

fn uses_json_value(parameter: &Parameter) -> bool {
    let mut found = false;
    visit_types(parameter, &mut |kind| {
        found |= matches!(kind, ParameterType::JsonValue);
        Ok(())
    })
    .unwrap();
    found
}

fn visit_types(
    parameter: &Parameter,
    visit: &mut impl FnMut(&ParameterType) -> Result<(), String>,
) -> Result<(), String> {
    visit(&parameter.r#type)?;
    match &parameter.r#type {
        ParameterType::Array { items, .. } => visit_types(items, visit),
        ParameterType::Object { properties, .. }
        | ParameterType::Error { properties, .. }
        | ParameterType::OneOf { properties, .. } => {
            properties.values().try_for_each(|p| visit_types(p, visit))
        }
        ParameterType::Union { types, .. } => types
            .iter()
            .try_for_each(|v| visit_types(&v.parameter, visit)),
        ParameterType::Intersection { types, .. } => {
            types.iter().try_for_each(|p| visit_types(p, visit))
        }
        _ => Ok(()),
    }
}
