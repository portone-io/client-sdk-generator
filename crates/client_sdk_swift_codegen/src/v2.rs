use super::*;
pub(super) const IMPORT_BASE: &str = "PortOneSDK";

pub(super) fn generate(schema: &Schema, output: &Path, models: &NativeModels) {
    generate_resources_module(
        &schema.resources,
        output,
        IMPORT_BASE,
        &models.shape_checked_unions,
    );
}

pub fn generate_resources_module(
    resource: &Resource,
    file_base_path: impl AsRef<Path>,
    module_name: &str,
    lifted_unions: &HashSet<String>,
) {
    generate_models(
        SdkVersion::V2,
        resource,
        file_base_path,
        module_name,
        lifted_unions,
    );
}

pub(super) fn adapt_requests(entities: &mut HashMap<String, Entity>) {
    // Mobile-only transformations (iOS specific)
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
