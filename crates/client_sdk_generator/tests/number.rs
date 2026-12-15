use client_sdk_schema::Schema;
use std::{fs, path::Path};

#[test]
fn number_and_integer_are_distinct_across_generators() {
    let schema = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/number.yml");
    let output = std::env::temp_dir().join(format!("client-sdk-number-{}", std::process::id()));
    let read = |path: &str| fs::read_to_string(output.join(path)).unwrap();
    let load = || Schema::read(&schema).unwrap();

    client_sdk_ts_codegen::generate(load(), &schema, &output).unwrap();
    assert!(read("entity/Amount.ts").contains("type Amount = string | number"));
    let ts = read("response/Example.ts");
    assert!(ts.contains("price: number"));
    assert!(ts.contains("refund?: number | undefined"));
    assert!(ts.contains("values: number[]"));

    client_sdk_kotlin_codegen::generate(load(), &schema, &output).unwrap();
    assert!(read("entity/amount.kt").contains("Numeric(val value: Double)"));
    let kotlin = read("response/example.kt");
    assert!(kotlin.contains("val refund: Double? = null"));
    assert!(kotlin.contains("val values: List<Double>"));
    assert!(kotlin.contains("val count: Long"));
    assert!(kotlin.contains(r#"put("values", this@Example.values)"#));

    client_sdk_swift_codegen::generate(load(), &schema, &output).unwrap();
    assert!(read("entity/V1Amount.swift").contains("container.decode(Double.self)"));
    let swift = read("response/V1Example.swift");
    assert!(swift.contains("let refund: Double?"));
    assert!(swift.contains("let values: [Double]"));
    assert!(swift.contains("let count: Int"));

    client_sdk_dart_codegen::generate(load(), &schema, &output).unwrap();
    assert!(read("entity/amount.dart").contains("AmountNumeric(value.toDouble())"));
    let dart = read("response/example.dart");
    assert!(dart.contains("(json['price'] as num).toDouble()"));
    assert!(dart.contains("(json['refund'] as num?)?.toDouble()"));
    assert!(dart.contains("as List?)?.map((e) => (e as num).toDouble())"));
    assert!(dart.contains("final int count;"));
    fs::remove_dir_all(output).unwrap();
}
