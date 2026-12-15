use super::*;
use client_sdk_schema::native::{ScalarUnion, ScalarVariant};
use std::fmt::Write;

const IMPORT_BASE: &str = "io/portone/sdk/android/v1/type";

pub(super) fn generate(schema: &Schema, output: &Path, models: &NativeModels) {
    generate_models(SdkVersion::V1, &schema.resources, output, IMPORT_BASE);
    for union in &models.scalar_unions {
        write_scalar_union(union, output);
    }
}

fn write_scalar_union(union: &ScalarUnion, output: &Path) {
    let name = &union.name;
    let package =
        format!("{IMPORT_BASE}/{}", union.path.rsplit_once('/').unwrap().0).replace('/', ".");
    let mut code = format!(
        "package {package}\n\nimport android.os.Parcelable\nimport kotlinx.parcelize.Parcelize\n\n@Parcelize\nsealed class {name} : Parcelable {{\n    abstract fun toJson(): Any\n"
    );
    for variant in &union.variants {
        let class = variant.name();
        let (decl, value) = match variant {
            ScalarVariant::Literal { json, .. } => (format!("object {class}"), json.as_str()),
            _ => {
                let ty = match variant {
                    ScalarVariant::String => "String",
                    ScalarVariant::Number => "Double",
                    ScalarVariant::Strings => "List<String>",
                    ScalarVariant::Boolean => "Boolean",
                    _ => unreachable!(),
                };
                (format!("data class {class}(val value: {ty})"), "value")
            }
        };
        writeln!(
            code,
            "    {decl} : {name}() {{\n        override fun toJson(): Any = {value}\n    }}"
        )
        .unwrap();
    }
    writeln!(code, "}}").unwrap();
    let file = output
        .join(union.path.to_case(Case::Camel))
        .with_extension("kt");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    write_generated_file(file, code).unwrap();
}
