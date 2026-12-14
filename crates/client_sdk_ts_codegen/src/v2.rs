use std::path::PathBuf;

use super::{
    entrypoint::generate_entrypoint_module, generate_resource_module, loader::generate_loader,
    method::generate_method_modules,
};
use client_sdk_schema::Schema;

pub(super) fn generate(schema: &Schema, output: &PathBuf) {
    generate_resource_module(output, "", &schema.resources, output);
    generate_method_modules(output, &schema.methods);
    generate_loader(output, &schema.methods);
    generate_entrypoint_module(output, &schema.methods);
}
