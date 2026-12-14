use super::*;
pub(super) const IMPORT_BASE: &str = "package:portone_flutter/v2/model";

pub(super) fn generate(schema: &Schema, output: &Path, _models: &NativeModels) {
    generate_resources_module(&schema.resources, output, IMPORT_BASE);
}

pub fn generate_resources_module(
    resource: &Resource,
    file_base_path: impl AsRef<Path>,
    import_base_path: impl AsRef<Path>,
) {
    generate_models(SdkVersion::V2, resource, file_base_path, import_base_path);
}

pub(super) fn adapt_requests(entities: &mut HashMap<String, Entity>) {
    // Mobile-only transformations
    for (path, entity) in entities.iter_mut() {
        if path.starts_with("request/") {
            let fields = match entity {
                Entity::Object(object) => &mut object.fields,
                Entity::Intersection(intersection) => &mut intersection.fields,
                _ => continue,
            };
            fields.retain(|field| field.name.as_ref() != "redirectUrl");
            for field in fields.iter_mut() {
                if field.name.as_ref() == "appScheme" {
                    field.value_type.is_required = true;
                }
            }
        }
    }
}
