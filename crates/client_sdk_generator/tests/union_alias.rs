use client_sdk_schema::Schema;
use std::{fs, path::Path};

#[test]
fn aliases_change_native_names_without_changing_the_underlying_types() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/union_alias.yml");
    let output = std::env::temp_dir().join(format!("client-sdk-alias-{}", std::process::id()));
    let read = |file: &str| fs::read_to_string(output.join(file)).unwrap();
    let load = || Schema::read(&path).unwrap();

    client_sdk_ts_codegen::generate(load(), &path, &output).unwrap();
    assert!(read("entity/Amount.ts").contains("type Amount = string | number"));
    assert!(read("entity/Choice.ts").contains("type Choice = First | Second"));

    client_sdk_kotlin_codegen::generate(load(), &path, &output).unwrap();
    let amount = read("entity/amount.kt");
    assert!(amount.contains("data class Text(val value: String)"));
    assert!(amount.contains("data class Numeric(val value: Double)"));
    let choice = read("entity/choice.kt");
    assert!(choice.contains("data class Custom(val value: _ChoiceFirst)"));
    assert!(choice.contains("is Custom -> value.toJson()"));
    assert!(choice.contains("is Second -> value.toJson()"));

    client_sdk_swift_codegen::generate(load(), &path, &output).unwrap();
    let amount = read("entity/V1Amount.swift");
    assert!(amount.contains("case Text(String)"));
    assert!(amount.contains("case .Text(let value): try container.encode(value)"));
    let choice = read("entity/V1Choice.swift");
    assert!(choice.contains("case custom(V1First)"));
    assert!(choice.contains("case v1Second(V1Second)"));

    client_sdk_dart_codegen::generate(load(), &path, &output).unwrap();
    assert!(read("entity/amount.dart").contains("if (value is String) return AmountText(value)"));
    assert!(read("entity/choice.dart").contains("class ChoiceCustom extends Choice"));
    assert!(read("entity/first.dart").contains("ChoiceCustom(this)"));
    assert!(read("entity/second.dart").contains("ChoiceSecond(this)"));
    fs::remove_dir_all(output).unwrap();
}
