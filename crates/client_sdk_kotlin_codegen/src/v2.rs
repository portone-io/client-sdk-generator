use super::*;
pub(super) const IMPORT_BASE: &str = "io/portone/sdk/android/type";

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
    // Mobile-only transformations (Android specific)
    for (path, entity) in entities.iter_mut() {
        if path.starts_with("request/") {
            if let Entity::Object(object) = entity {
                object
                    .fields
                    .retain(|field| field.name.as_ref() != "redirectUrl");
                for field in object.fields.iter_mut() {
                    if field.name.as_ref() == "appScheme" {
                        field.value_type.is_required = false;
                    }
                }
            }
            if let Entity::Intersection(intersection) = entity {
                intersection
                    .fields
                    .retain(|field| field.name.as_ref() != "redirectUrl");
                for field in intersection.fields.iter_mut() {
                    if field.name.as_ref() == "appScheme" {
                        field.value_type.is_required = false;
                    }
                }
            }
        }
    }
}
