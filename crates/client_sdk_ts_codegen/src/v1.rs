use std::path::PathBuf;

use client_sdk_schema::Schema;

pub(super) fn generate(schema: &Schema, output: &PathBuf) {
    // IMP methods and the callback-based runtime live in browser-sdk.
    super::generate_resource_module(output, "", &schema.resources, output);
}
