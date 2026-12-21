use rasn_compiler::prelude::*;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = env::args().collect();
    let proto = args.get(1).map(String::as_str).unwrap_or("pcap");

    let asn_dir = PathBuf::from(format!("asn/{}", proto));
    let mut asn_files: Vec<PathBuf> = fs::read_dir(&asn_dir)
        .unwrap_or_else(|e| panic!("Failed to read {:?}: {}", asn_dir, e))
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().and_then(|s| s.to_str()) == Some("asn"))
        .collect();

    asn_files.sort();
    if asn_files.is_empty() {
        panic!("No .asn files found inside {:?}", asn_dir);
    }

    println!("Compiling {} ASN.1 files: {:?}", proto, asn_files);

    let out_path = PathBuf::from(format!("src/codec/{}_asn.rs", proto));

    let res = Compiler::<RasnBackend, _>::new()
        .add_asn_sources_by_path(asn_files.iter())
        .set_output_mode(OutputMode::SingleFile(out_path.clone()))
        .compile();

    match res {
        Ok(warnings) => {
            if !warnings.is_empty() {
                eprintln!("Compiler warnings:\n{:?}", warnings);
            }
            println!("Successfully generated {:?}", out_path);
        }
        Err(err) => {
            eprintln!("ASN.1 compilation failed:\n{}", err);
            std::process::exit(1);
        }
    }
}

