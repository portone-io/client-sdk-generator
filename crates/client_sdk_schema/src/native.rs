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
    pub variants: Vec<ScalarVariant>,
}

pub enum ScalarVariant {
    String,
    Strings,
    Number,
    Boolean,
    Literal { name: String, json: String },
}

impl ScalarVariant {
    pub fn name(&self) -> &str {
        match self {
            Self::String => "Single",
            Self::Strings => "Multiple",
            Self::Number => "Numeric",
            Self::Boolean => "Flag",
            Self::Literal { name, .. } => name,
        }
    }

    fn parse(kind: &Type) -> Result<Self, String> {
        match kind {
            Type::String => Ok(Self::String),
            Type::Array { items, .. } if matches!(items.r#type, Type::String) => Ok(Self::Strings),
            Type::Number => Ok(Self::Number),
            Type::Boolean => Ok(Self::Boolean),
            Type::BooleanLiteral { value } => Ok(Self::Literal {
                name: if *value { "True" } else { "False" }.into(),
                json: value.to_string(),
            }),
            Type::StringLiteral { value }
                if value.starts_with(|c: char| c.is_ascii_alphabetic())
                    && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') =>
            {
                Ok(Self::Literal {
                    name: value.clone(),
                    json: serde_json::to_string(value).unwrap(),
                })
            }
            _ => Err(format!("unsupported native scalar variant {kind:?}")),
        }
    }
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
                                    [a, b] if matches!(a.r#type, Type::NullLiteral) => b,
                                    [a, b] if matches!(b.r#type, Type::NullLiteral) => a,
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
                                property.r#type = inner.r#type.clone();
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
                            .all(|t| matches!(t.r#type, Type::ResourceRef(_))) =>
                    {
                        models.shape_checked_unions.insert(path);
                        continue;
                    }
                    Type::Union { types, .. } => types
                        .iter()
                        .map(|t| ScalarVariant::parse(&t.r#type))
                        .collect::<Result<Vec<_>, _>>()?,
                    literal @ Type::BooleanLiteral { .. } => vec![ScalarVariant::parse(literal)?],
                    _ => continue,
                };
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
