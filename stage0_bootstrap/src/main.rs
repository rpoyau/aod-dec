//! CLI entrypoint for the minimal frozen Stage-0 self-hosting bootstrap crate.
//! Usage:
//!   stage0_bootstrap emit <compiler.dec> <input.dec> <output_elf>
//!   stage0_bootstrap bootstrap-verify [--compiler <path>] [--emit-stage2 <path>] [--json]

#![forbid(unsafe_code)]

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("stage0_bootstrap: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        return Err(usage());
    }
    match args[1].as_str() {
        "emit" => {
            if args.len() != 5 {
                return Err(usage());
            }
            stage0_bootstrap::run_stage0(
                &PathBuf::from(&args[2]),
                &PathBuf::from(&args[3]),
                &PathBuf::from(&args[4]),
            )
        }
        "bootstrap-verify" => {
            let default_seed = PathBuf::from("self_host/dec_seed.dec");
            let mut compiler = if default_seed.exists() {
                default_seed
            } else {
                PathBuf::from("self_host/aodc_self.dec")
            };
            let mut emit_stage2: Option<PathBuf> = None;
            let mut json_mode = false;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--compiler" => {
                        i += 1;
                        if i >= args.len() {
                            return Err("missing value after --compiler".to_string());
                        }
                        compiler = PathBuf::from(&args[i]);
                    }
                    "--emit-stage2" => {
                        i += 1;
                        if i >= args.len() {
                            return Err("missing value after --emit-stage2".to_string());
                        }
                        emit_stage2 = Some(PathBuf::from(&args[i]));
                    }
                    "--json" => {
                        json_mode = true;
                    }
                    other => return Err(format!("unknown argument `{other}`\n{}", usage())),
                }
                i += 1;
            }
            let pid = std::process::id();
            let work_dir = env::temp_dir().join(format!("aod_stage0_bootstrap_{pid}"));
            let report =
                stage0_bootstrap::bootstrap_verify(&compiler, &work_dir, emit_stage2.as_deref());
            let _ = std::fs::remove_dir_all(&work_dir);
            let report = report?;
            if json_mode {
                println!("{}", report.to_json());
            } else {
                println!(
                    "stage0_bootstrap: PASS | source={} | stage1={}B ({}) | stage2==stage3={}B ({})",
                    report.compiler_source,
                    report.stage1_bytes,
                    report.stage1_sha256,
                    report.stage2_bytes,
                    report.stage2_sha256
                );
            }
            Ok(())
        }
        _ => Err(usage()),
    }
}

fn usage() -> String {
    "usage:\n  stage0_bootstrap emit <compiler.dec> <input.dec> <output_elf>\n  stage0_bootstrap bootstrap-verify [--compiler <path>] [--emit-stage2 <path>] [--json]".to_string()
}
