use std::path::PathBuf;

use clap::{Parser as ClapParser, Subcommand, ValueEnum};
use client_sdk_schema::Schema;

#[derive(ClapParser, Debug)]
#[clap(name = "client-sdk-generator")]
struct Args {
    #[command(subcommand)]
    command: Commands,
    #[arg(short, long, global = true, default_value = "portone-client-sdk.yml")]
    schema: PathBuf,
}

#[derive(Subcommand, Debug)]
enum Commands {
    #[clap(name = "generate")]
    Generate {
        out_dir: PathBuf,
        #[arg(long, value_enum)]
        generator: Generator,
    },
}

#[derive(ValueEnum, Clone, Copy, Debug)]
enum Generator {
    #[clap(name = "typescript")]
    TypeScript,
    #[clap(name = "dart")]
    Dart,
    #[clap(name = "kotlin")]
    Kotlin,
    #[clap(name = "swift")]
    Swift,
}

fn main() -> Result<(), String> {
    let args = Args::parse();
    let Commands::Generate { out_dir, generator } = args.command;
    let schema = Schema::read(&args.schema)?;
    println!(
        "Generating {:?} {:?} code to {out_dir:?}",
        schema.sdk_version, generator
    );
    match generator {
        Generator::TypeScript => client_sdk_ts_codegen::generate(schema, &args.schema, &out_dir)?,
        Generator::Dart => client_sdk_dart_codegen::generate(schema, &args.schema, &out_dir)?,
        Generator::Kotlin => client_sdk_kotlin_codegen::generate(schema, &args.schema, &out_dir)?,
        Generator::Swift => client_sdk_swift_codegen::generate(schema, &args.schema, &out_dir)?,
    }
    let (program, flags): (&str, &[&str]) = match generator {
        Generator::TypeScript => return Ok(()),
        Generator::Dart => ("dart", &["format"]),
        Generator::Kotlin => ("ktlint", &["-F"]),
        Generator::Swift => ("swiftformat", &[]),
    };
    match std::process::Command::new(program)
        .args(flags)
        .arg(out_dir)
        .status()
    {
        Ok(status) if status.success() => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && program != "dart" => Ok(()),
        Ok(status) => Err(format!("{program} failed with {status}")),
        Err(e) => Err(format!("{program}: {e}")),
    }
}
