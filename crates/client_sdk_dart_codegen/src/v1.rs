use super::*;
use client_sdk_schema::native::{ScalarUnion, ScalarVariant};
use std::fmt::Write;

const IMPORT_BASE: &str = "package:portone_flutter/v1/model";

pub(super) fn generate(schema: &Schema, output: &Path, models: &NativeModels) {
    generate_models(SdkVersion::V1, &schema.resources, output, IMPORT_BASE);
    for union in &models.scalar_unions {
        write_scalar_union(union, output);
    }
}

fn write_scalar_union(union: &ScalarUnion, output: &Path) {
    let name = &union.name;
    let mut code = format!(
        "sealed class {name} {{\n  Object toJson();\n  static {name} fromJson(Object? value) {{\n"
    );
    for variant in &union.variants {
        let class = format!("{name}{}", variant.name());
        let (guard, argument) = match variant {
            ScalarVariant::String => ("value is String", "value"),
            ScalarVariant::Number => ("value is num", "value.toDouble()"),
            ScalarVariant::Strings => ("value is List", "value.cast<String>()"),
            ScalarVariant::Boolean => ("value is bool", "value"),
            ScalarVariant::Literal { json, .. } => {
                writeln!(code, "    if (value == {json}) return {class}();").unwrap();
                continue;
            }
        };
        writeln!(code, "    if ({guard}) return {class}({argument});").unwrap();
    }
    writeln!(
        code,
        "    throw FormatException('Invalid {name}');\n  }}\n}}"
    )
    .unwrap();
    for variant in &union.variants {
        let class = format!("{name}{}", variant.name());
        writeln!(code, "class {class} extends {name} {{").unwrap();
        let ty = match variant {
            ScalarVariant::String => "String",
            ScalarVariant::Number => "double",
            ScalarVariant::Strings => "List<String>",
            ScalarVariant::Boolean => "bool",
            ScalarVariant::Literal { json, .. } => {
                writeln!(code, "  @override\n  Object toJson() => {json};\n}}").unwrap();
                continue;
            }
        };
        writeln!(code,"  final {ty} value;\n  {class}(this.value);\n  @override\n  Object toJson() => value;\n}}").unwrap();
    }
    let file = output
        .join(union.path.to_case(Case::Snake))
        .with_extension("dart");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    write_generated_file(file, code).unwrap();
}
