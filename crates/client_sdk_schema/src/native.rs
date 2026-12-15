use std::{collections::HashSet, path::Path};

use crate::{Parameter, ParameterType as Type, RESOURCE_INDEX, Resource, Schema, SdkVersion};

#[derive(Default)]
pub struct NativeModels {
    pub shape_checked_unions: HashSet<String>,
    pub scalar_unions: Vec<ScalarUnion>,
}

/// Primitive alternatives have no generated object to delegate serialization to.
pub struct ScalarUnion {
    pub path: String,
    pub name: String,
    pub variants: Vec<(String, ScalarVariant)>,
}

pub enum ScalarVariant {
    String,
    Strings,
    Number,
    Boolean,
    Literal { json: String },
}

impl ScalarVariant {
    fn parse(kind: &Type, alias: Option<&str>) -> Result<(String, Self), String> {
        let (default, variant) = match kind {
            Type::String => ("Single", Self::String),
            Type::Array { items, .. } if matches!(items.r#type, Type::String) => {
                ("Multiple", Self::Strings)
            }
            Type::Number => ("Numeric", Self::Number),
            Type::Boolean => ("Flag", Self::Boolean),
            Type::BooleanLiteral { value } => (
                if *value { "True" } else { "False" },
                Self::Literal {
                    json: value.to_string(),
                },
            ),
            Type::StringLiteral { value } => (
                value.as_str(),
                Self::Literal {
                    json: serde_json::to_string(value).unwrap(),
                },
            ),
            _ => return Err(format!("unsupported native scalar variant {kind:?}")),
        };
        let name = alias.unwrap_or(default);
        validate_name(name)?;
        Ok((name.to_owned(), variant))
    }
}

fn validate_name(name: &str) -> Result<(), String> {
    if !name.starts_with(|c: char| c.is_ascii_alphabetic())
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(format!("invalid union variant name {name:?}"));
    }
    Ok(())
}

impl Schema {
    pub fn with_native_models(
        mut self,
        path: &Path,
        prefix: &str,
        generate: impl FnOnce(&Schema, &NativeModels),
    ) -> Result<(), String> {
        let models = self.prepare_native(prefix)?;
        let index = self.resolve_resources(path)?;
        for (path, parameter) in &index {
            let Type::Union { types, .. } = &parameter.r#type else {
                continue;
            };
            if !types.iter().any(|variant| variant.alias.is_some()) {
                continue;
            }
            let mut names = HashSet::new();
            for variant in types {
                let Type::ResourceRef(reference) = &variant.parameter.r#type else {
                    continue;
                };
                let key = reference.resource_ref();
                let name = variant
                    .alias
                    .as_deref()
                    .or_else(|| index.get(key)?.name.as_deref())
                    .unwrap_or_else(|| key.rsplit('/').next().unwrap());
                if variant.alias.is_some() {
                    validate_name(name).map_err(|err| format!("{path}: {err}"))?;
                }
                // Object cases change the initial's case in all three native generators.
                let mut normalized = name.to_owned();
                if let Some(initial) = normalized.get_mut(..1) {
                    initial.make_ascii_uppercase();
                }
                if !names.insert(normalized) {
                    return Err(format!("{path}: duplicate union variant name {name:?}"));
                }
            }
        }
        RESOURCE_INDEX.set(&index, || generate(&self, &models));
        Ok(())
    }

    fn prepare_native(&mut self, prefix: &str) -> Result<NativeModels, String> {
        if self.sdk_version == SdkVersion::V2 {
            return Ok(NativeModels {
                shape_checked_unions: self.lift_native_request_object_unions(),
                ..Default::default()
            });
        }
        let mut models = NativeModels::default();
        let index = self.build_resource_index();
        let Resource::SubResources(sections) = &mut self.resources else {
            return Err("expected V1 resource sections".into());
        };
        for (section, resources) in sections {
            let Resource::SubResources(resources) = resources else {
                continue;
            };
            for (key, resource) in resources {
                let Resource::Parameter(parameter) = resource else {
                    continue;
                };
                let path = format!("{section}/{key}");
                let name = parameter.name.as_deref().unwrap_or(key);
                let name = if name.starts_with(prefix) {
                    name.to_owned()
                } else {
                    format!("{prefix}{name}")
                };
                parameter.name = Some(name.clone());
                let variants = match &mut parameter.r#type {
                    Type::Object { properties, .. } => {
                        for (field, property) in properties {
                            if let Type::Union { types, .. } = &property.r#type {
                                let inner = match types.as_slice() {
                                    [a, b] if matches!(a.parameter.r#type, Type::NullLiteral) => b,
                                    [a, b] if matches!(b.parameter.r#type, Type::NullLiteral) => a,
                                    _ => {
                                        return Err(format!(
                                            "{path}/{field}: give this union its own resource"
                                        ));
                                    }
                                };
                                if !property.optional {
                                    return Err(format!(
                                        "{path}/{field}: required nullable fields are unsupported"
                                    ));
                                }
                                property.r#type = inner.parameter.r#type.clone();
                            }
                            // An alias has no native file of its own, including inside arrays.
                            if let Type::Array { items, .. } = &mut property.r#type
                                && let Type::ResourceRef(reference) = &items.r#type
                                && let Some(Parameter {
                                    r#type: Type::ResourceRef(target),
                                    ..
                                }) = index.get(reference.resource_ref())
                            {
                                items.r#type = Type::ResourceRef(target.clone());
                            }
                        }
                        continue;
                    }
                    Type::Union { types, .. }
                        if types
                            .iter()
                            .all(|t| matches!(t.parameter.r#type, Type::ResourceRef(_))) =>
                    {
                        models.shape_checked_unions.insert(path);
                        continue;
                    }
                    Type::Union { types, .. } => types
                        .iter()
                        .map(|t| ScalarVariant::parse(&t.parameter.r#type, t.alias.as_deref()))
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|err| format!("{path}: {err}"))?,
                    literal @ Type::BooleanLiteral { .. } => {
                        vec![ScalarVariant::parse(literal, None)?]
                    }
                    _ => continue,
                };
                let mut names = HashSet::new();
                for (variant, _) in &variants {
                    if !names.insert(variant) {
                        return Err(format!("{path}: duplicate union variant name {variant:?}"));
                    }
                }
                models.scalar_unions.push(ScalarUnion {
                    path,
                    name,
                    variants,
                });
            }
        }
        Ok(models)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_or_conflicting_aliases_fail_before_writing_files() {
        for (alias, error) in [
            ("bad-name", "invalid union variant name"),
            ("Numeric", "duplicate union variant name"),
        ] {
            let schema: Schema = serde_yaml_ng::from_str(&format!(
                r#"sdkVersion: v1
flags: {{}}
methods: {{}}
resources:
  entity:
    Amount:
      type: union
      types:
        - type: string
          alias: {alias}
        - type: number"#
            ))
            .unwrap();
            let result =
                schema.with_native_models(Path::new("test.yml"), "", |_, _| unreachable!());
            assert!(result.unwrap_err().contains(error));
        }
    }
}
