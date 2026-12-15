use super::*;
use client_sdk_schema::native::{ScalarUnion, ScalarVariant};
use std::fmt::Write;

const IMPORT_BASE: &str = "PortOneSDK";

pub(super) fn generate(schema: &Schema, output: &Path, models: &NativeModels) {
    generate_models(
        SdkVersion::V1,
        &schema.resources,
        output,
        IMPORT_BASE,
        &models.shape_checked_unions,
    );
    for union in &models.scalar_unions {
        write_scalar_union(union, output);
    }
}

fn write_scalar_union(union: &ScalarUnion, output: &Path) {
    let name = &union.name;
    let mut code = format!("public enum {name}: Codable {{\n");
    let mut decode = String::new();
    let mut encode = String::new();
    for variant in &union.variants {
        let case = variant.name();
        let ty = match variant {
            ScalarVariant::String => "String",
            ScalarVariant::Number => "Double",
            ScalarVariant::Strings => "[String]",
            ScalarVariant::Boolean => "Bool",
            ScalarVariant::Literal { json, .. } => {
                let ty = if json.starts_with('"') {
                    "String"
                } else {
                    "Bool"
                };
                writeln!(code, "    case {case}").unwrap();
                writeln!(decode,"        if (try? container.decode({ty}.self)) == {json} {{ self = .{case}; return }}").unwrap();
                writeln!(encode, "        case .{case}: try container.encode({json})").unwrap();
                continue;
            }
        };
        writeln!(code, "    case {case}({ty})").unwrap();
        writeln!(decode,"        if let value = try? container.decode({ty}.self) {{ self = .{case}(value); return }}").unwrap();
        writeln!(
            encode,
            "        case .{case}(let value): try container.encode(value)"
        )
        .unwrap();
    }
    writeln!(code,r#"
    public init(from decoder: Decoder) throws {{
        let container = try decoder.singleValueContainer()
{decode}        throw DecodingError.dataCorruptedError(in: container, debugDescription: "Invalid {name}")
    }}

    public func encode(to encoder: Encoder) throws {{
        var container = encoder.singleValueContainer()
        switch self {{
{encode}        }}
    }}
}}"#).unwrap();
    let file = output
        .join(&union.path)
        .with_file_name(name)
        .with_extension("swift");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    write_generated_file(file, code).unwrap();
}
