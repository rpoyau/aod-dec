//! Minimal frozen Stage-0 self-hosting bootstrap crate (`stage0_bootstrap`).
//!
//! Architectural Law:
//! `rpoyau/aod-dec` is the frozen cold-start Stage-0 bootstrap seed origin. Rust here exists
//! strictly to evaluate `self_host/dec_seed.dec` into `dec_stage1`, verify the 3-stage fixed point
//! `dec_stage1 -> dec_stage2 == dec_stage3`, and emit the static libc-free Linux x86-64 `dec-seed`
//! ELF64 binary consumed by the pure self-hosted compiler and reference engine in `rpoyau/aod/dec/`.

#![forbid(unsafe_code)]

pub mod eval;
pub mod lexer;
pub mod parser;
pub mod sha256;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct BootstrapReport {
    pub compiler_source: String,
    pub compiler_source_sha256: String,
    pub stage1_bytes: usize,
    pub stage1_sha256: String,
    pub stage2_bytes: usize,
    pub stage2_sha256: String,
    pub stage3_bytes: usize,
    pub stage3_sha256: String,
    pub fixed_point_verified: bool,
}

impl BootstrapReport {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"schema\":\"aod.stage0.bootstrap.v1\",\"compiler_source\":\"{}\",\"compiler_source_sha256\":\"{}\",\"stage1_bytes\":{},\"stage1_sha256\":\"{}\",\"stage2_bytes\":{},\"stage2_sha256\":\"{}\",\"stage3_bytes\":{},\"stage3_sha256\":\"{}\",\"fixed_point_verified\":{},\"status\":\"PASS\"}}",
            escape_json(&self.compiler_source),
            self.compiler_source_sha256,
            self.stage1_bytes,
            self.stage1_sha256,
            self.stage2_bytes,
            self.stage2_sha256,
            self.stage3_bytes,
            self.stage3_sha256,
            self.fixed_point_verified
        )
    }
}

/// Evaluate `compiler_src` (`self_host/dec_seed.dec`) in Stage-0 to compile `input_dec` -> `output_elf`.
pub fn run_stage0(compiler_src: &Path, input_dec: &Path, output_elf: &Path) -> Result<(), String> {
    let raw = fs::read(compiler_src)
        .map_err(|e| format!("failed to read {}: {e}", compiler_src.display()))?;
    let toks = lexer::lex(&raw)?;
    let prog = parser::parse(&toks)?;
    let cli_args = vec![
        b"dec_seed".to_vec(),
        input_dec.to_string_lossy().as_bytes().to_vec(),
        output_elf.to_string_lossy().as_bytes().to_vec(),
    ];

    let handle = std::thread::Builder::new()
        .name("stage0-eval".to_string())
        .stack_size(64 * 1024 * 1024)
        .spawn(move || eval::run_program(&prog, cli_args).map(|_| ()))
        .map_err(|e| format!("failed to spawn stage0 worker thread: {e}"))?;

    handle
        .join()
        .map_err(|_| "stage0 worker thread panicked".to_string())??;
    Ok(())
}

/// Run full 3-stage self-hosting fixed-point verification:
/// `stage0_bootstrap -> dec_stage1 -> dec_stage2 -> dec_stage3`, asserting `SHA256(stage2) == SHA256(stage3)`.
pub fn bootstrap_verify(
    compiler_src: &Path,
    work_dir: &Path,
    emit_stage2: Option<&Path>,
) -> Result<BootstrapReport, String> {
    fs::create_dir_all(work_dir)
        .map_err(|e| format!("failed to create work_dir {}: {e}", work_dir.display()))?;

    let src_bytes = fs::read(compiler_src)
        .map_err(|e| format!("failed to read {}: {e}", compiler_src.display()))?;
    let compiler_source_sha256 = sha256::sha256_hex(&src_bytes);

    let stage1 = work_dir.join("dec_stage1");
    let stage2 = work_dir.join("dec_stage2");
    let stage3 = work_dir.join("dec_stage3");

    // Stage 0 (frozen Rust) -> stage1 static ELF64
    run_stage0(compiler_src, compiler_src, &stage1)?;
    let stage1_bytes = fs::read(&stage1)
        .map_err(|e| format!("failed to read stage1 {}: {e}", stage1.display()))?;
    let stage1_sha256 = sha256::sha256_hex(&stage1_bytes);

    // stage1 (native static ELF64) -> stage2
    run_elf_compile(&stage1, compiler_src, &stage2, "stage1 -> stage2")?;
    let stage2_bytes = fs::read(&stage2)
        .map_err(|e| format!("failed to read stage2 {}: {e}", stage2.display()))?;
    let stage2_sha256 = sha256::sha256_hex(&stage2_bytes);

    // stage2 (native static ELF64) -> stage3
    run_elf_compile(&stage2, compiler_src, &stage3, "stage2 -> stage3")?;
    let stage3_bytes = fs::read(&stage3)
        .map_err(|e| format!("failed to read stage3 {}: {e}", stage3.display()))?;
    let stage3_sha256 = sha256::sha256_hex(&stage3_bytes);

    if stage2_bytes != stage3_bytes || stage2_sha256 != stage3_sha256 {
        return Err(format!(
            "self-host fixed point FAILED: stage2={stage2_sha256} ({}) != stage3={stage3_sha256} ({})",
            stage2_bytes.len(),
            stage3_bytes.len()
        ));
    }

    if let Some(dst) = emit_stage2 {
        if let Some(parent) = dst.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create_dir_all({}): {e}", parent.display()))?;
        }
        fs::write(dst, &stage2_bytes)
            .map_err(|e| format!("failed to emit stage2 to {}: {e}", dst.display()))?;
        let mut perms = fs::metadata(dst)
            .map_err(|e| format!("metadata({}): {e}", dst.display()))?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(dst, perms)
            .map_err(|e| format!("chmod({}): {e}", dst.display()))?;
    }

    Ok(BootstrapReport {
        compiler_source: compiler_src.to_string_lossy().into_owned(),
        compiler_source_sha256,
        stage1_bytes: stage1_bytes.len(),
        stage1_sha256,
        stage2_bytes: stage2_bytes.len(),
        stage2_sha256,
        stage3_bytes: stage3_bytes.len(),
        stage3_sha256,
        fixed_point_verified: true,
    })
}

fn run_elf_compile(compiler_elf: &Path, input_dec: &Path, out_elf: &Path, label: &str) -> Result<(), String> {
    let output = Command::new(compiler_elf)
        .arg(input_dec)
        .arg(out_elf)
        .output()
        .map_err(|e| format!("{label}: failed to execute {}: {e}", compiler_elf.display()))?;
    if !output.status.success() {
        return Err(format!(
            "{label}: exited with {:?}\nstdout: {}\nstderr: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}
