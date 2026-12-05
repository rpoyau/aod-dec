//! Frozen Stage-0 Self-Hosting Bootstrap Seed Verification Suite (`rpoyau/aod-dec`):
//! 1. Repository boundary guard: `rpoyau/aod-dec` contains ONLY `stage0_bootstrap/`,
//!    `self_host/dec_seed.dec`, and preserved read-only historical archives
//!    (`reference/aod-dec-dev/`, `tests/fixtures/v1_examples/`) — zero Python, zero active Rust
//!    outside `stage0_bootstrap/`, zero external Cargo dependencies, `#![forbid(unsafe_code)]`,
//!    zero floats, and zero circular `SOURCE_BINDING.json` back-references to `rpoyau/aod`.
//! 2. 3-stage self-hosting fixed point (`stage0_bootstrap -> dec_stage1 -> dec_stage2 == dec_stage3`)
//!    producing the static libc-free Linux x86-64 `dec-seed` ELF64 binary.
//! 3. Live smoke & negative-control execution via the emitted `dec-seed` ELF64 (`num` rationals,
//!    `BigNum` spill/unbox, `0_H != 0_D` structural separation, and fail-closed traps).

#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const EXPECTED_SEED_ELF_SHA256: &str =
    "24521063f6fb419df52ae6f80c5cd07de86b9658361ef5c4ae344a1849e2a9c4";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("stage0_bootstrap lives under repo root")
        .to_path_buf()
}

fn unique_work_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "dec_stage0_{tag}_{}_{}",
        std::process::id(),
        nanos
    ));
    fs::create_dir_all(&dir).expect("create temp work dir");
    dir
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == ".git" || name == "target" {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn assert_static_elf(bin: &Path) {
    let out = Command::new("ldd").arg(bin).output().expect("invoke ldd");
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let lower = combined.to_ascii_lowercase();
    assert!(
        lower.contains("not a dynamic executable") || lower.contains("statically linked"),
        "expected static libc-free ELF64 for {}, got ldd output:\n{}",
        bin.display(),
        combined
    );
    for forbidden in ["libllvm", "libc.so", "libpython", "libgmp"] {
        assert!(
            !lower.contains(forbidden),
            "forbidden dynamic link `{forbidden}` in {}",
            bin.display()
        );
    }
}

fn run_checked(cmd: &mut Command, label: &str) -> String {
    let out = cmd
        .output()
        .unwrap_or_else(|e| panic!("{label}: failed to spawn: {e}"));
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "{label}: exited with {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        out.status.code()
    );
    stdout
}

#[test]
fn stage0_sha256_nist_vectors() {
    assert_eq!(
        stage0_bootstrap::sha256::sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        stage0_bootstrap::sha256::sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        stage0_bootstrap::sha256::sha256_hex(
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        ),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn stage0_bootstrap_only_repository_guard() {
    let root = repo_root();

    // 1. No legacy crates/, domain stdlib/, manual_examples/, or circular SOURCE_BINDING.json.
    for retired in [
        "crates",
        "stdlib",
        "manual_examples",
        "examples",
        "tools",
        "docs",
        "bindings",
        "SOURCE_BINDING.json",
    ] {
        assert!(
            !root.join(retired).exists(),
            "Stage-0 seed repository must not retain migrated directory/file `{retired}` (now owned by rpoyau/aod/dec/)"
        );
    }

    // 2. Verify read-only historical archive `reference/aod-dec-dev/SHA256SUMS` byte-for-byte.
    let ref_dir = root.join("reference/aod-dec-dev");
    let sums = fs::read_to_string(ref_dir.join("SHA256SUMS"))
        .expect("read reference/aod-dec-dev/SHA256SUMS");
    let mut verified_archive_files = 0usize;
    for line in sums.lines().filter(|l| !l.trim().is_empty()) {
        let mut parts = line.split_whitespace();
        let expected_sha = parts.next().expect("sha256 column");
        let rel_file = parts.next().expect("filename column");
        let bytes = fs::read(ref_dir.join(rel_file))
            .unwrap_or_else(|e| panic!("missing archive file {rel_file}: {e}"));
        let actual_sha = stage0_bootstrap::sha256::sha256_hex(&bytes);
        assert_eq!(
            actual_sha, expected_sha,
            "read-only archive mutated: reference/aod-dec-dev/{rel_file}"
        );
        verified_archive_files += 1;
    }
    assert_eq!(verified_archive_files, 15);

    // 2b. Verify frozen v1 regression manifest (`tests/fixtures/v1_examples/*`) byte-for-byte.
    let v1_expected = [
        (
            "tests/fixtures/v1_examples/awareness_response.dec",
            "62b117a1f6d7e58dcf175d4dc3c20d76ade511baae9f597255b8dec93ec47500",
        ),
        (
            "tests/fixtures/v1_examples/awareness_response.stdout",
            "9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa",
        ),
        (
            "tests/fixtures/v1_examples/boundary_coefficients.dec",
            "3f913d98d96a91825c8447b0e8475ae1cbcebbee440bf960fab424ea43b378db",
        ),
        (
            "tests/fixtures/v1_examples/boundary_coefficients.stdout",
            "877a8799041017f1719854e4e295c6dca56cd1cf1b1914d1bfed9281f7fc2686",
        ),
        (
            "tests/fixtures/v1_examples/chiral_core_collision.dec",
            "e7483a2b5274b523e9246a24a0bb7f25034933069484aacb05ba396fa5fc2ba0",
        ),
        (
            "tests/fixtures/v1_examples/chiral_core_collision.stdout",
            "1b9bd2a046071488932210931c31b29966b0e0a851274c37c012537e22d5f2b1",
        ),
        (
            "tests/fixtures/v1_examples/closure.dec",
            "68a58121e7ad796f15c5671a9974e92f879babecfebb83ef2fdeaa5f3614c931",
        ),
        (
            "tests/fixtures/v1_examples/closure.stdout",
            "223a2a8f5fa6002e4a1a5679d38c05355d6e9a9595ccd770c3051306dbc01bde",
        ),
        (
            "tests/fixtures/v1_examples/coupling.dec",
            "c162acf7baa463f80be0428e2d0275db6bfebe54a8c967f4e6c5e38ed81db8f7",
        ),
        (
            "tests/fixtures/v1_examples/coupling.stdout",
            "ba9dff43308c0e7692b2257fb78c6ca4e5c9bb94fa7cab28b512633e30a9145e",
        ),
        (
            "tests/fixtures/v1_examples/fusion.dec",
            "d6769bf948b34e00e51f9f622220a5f0d1d6d32d947fa5c9c2601c2459a76bae",
        ),
        (
            "tests/fixtures/v1_examples/fusion.stdout",
            "adf580d7eabbb6757191e9fac04cb9fc74e4b05436dc4811828baa24ccf7d612",
        ),
        (
            "tests/fixtures/v1_examples/region_current.dec",
            "dffbe018457fc797e8a746ef81d33b91efebc390186b3d8e7726d3ef351770f7",
        ),
        (
            "tests/fixtures/v1_examples/region_current.stdout",
            "1f54a37cdefe3639269a93163db9b20cc5127e6f06a268db0db50ac6ccce028e",
        ),
        (
            "tests/fixtures/v1_examples/ternary.dec",
            "d009e7bcbe71a4f8cd8622e35d58beffaf493c52caf7b17dc2d6cca50587e6e2",
        ),
        (
            "tests/fixtures/v1_examples/ternary.stdout",
            "967947265cf2e0b0674b06fbb1df80cbe2a103b522606a822074d157ecd4ac98",
        ),
        (
            "tests/fixtures/v1_examples/tesseract_cell_jitter.dec",
            "8cea2237a1b9983d0f7daca874abc4fbbe2032f59e4c756a202e70959c06a00c",
        ),
        (
            "tests/fixtures/v1_examples/tesseract_cell_jitter.stdout",
            "83e47542d5330d5cc0653d43deff97732af4dc778ada67203f916e3bde293a41",
        ),
        (
            "tests/fixtures/v1_examples/weights.dec",
            "f59230c9a4abe5f99a5d054e7622bcc3f5905ef2d7b01de5e2208c9bcaa83054",
        ),
        (
            "tests/fixtures/v1_examples/weights.stdout",
            "55e5fe60ec6242ace4bdf6fb7329a5c5ac2ceda4f25f29c94f525f4892e04466",
        ),
    ];
    for (rel, exp_sha) in v1_expected {
        let bytes = fs::read(root.join(rel))
            .unwrap_or_else(|e| panic!("missing frozen v1 file {rel}: {e}"));
        assert_eq!(
            stage0_bootstrap::sha256::sha256_hex(&bytes),
            exp_sha,
            "frozen v1 regression archive mutated: {rel}"
        );
    }

    // 3. Scan the entire repository for forbidden active Rust, Python, or unexpected .dec files.
    let mut all_files = Vec::new();
    collect_files(&root, &mut all_files);
    let mut active_dec_files = Vec::new();
    for path in &all_files {
        let rel = path.strip_prefix(&root).unwrap();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        assert_ne!(ext, "py", "Zero-Python violation: found {}", rel.display());
        if rel.starts_with("reference/aod-dec-dev") || rel.starts_with("tests/fixtures/v1_examples")
        {
            continue;
        }
        if ext == "rs" {
            assert!(
                rel.starts_with("stage0_bootstrap"),
                "Active Rust file outside `stage0_bootstrap/`: {}",
                rel.display()
            );
        }
        if ext == "dec" {
            active_dec_files.push(rel.to_path_buf());
        }
        if path.file_name().and_then(|n| n.to_str()) == Some("Cargo.toml") {
            assert!(
                rel == Path::new("Cargo.toml") || rel == Path::new("stage0_bootstrap/Cargo.toml"),
                "Unexpected Cargo.toml outside `stage0_bootstrap/`: {}",
                rel.display()
            );
        }
    }
    assert_eq!(
        active_dec_files,
        vec![PathBuf::from("self_host/dec_seed.dec")],
        "Stage-0 repository must have `self_host/dec_seed.dec` as its sole active .dec file"
    );

    // 4. stage0_bootstrap/Cargo.toml must remain std-only with zero external dependencies.
    let manifest = fs::read_to_string(root.join("stage0_bootstrap/Cargo.toml"))
        .expect("read stage0_bootstrap/Cargo.toml");
    assert!(
        !manifest.contains("[dependencies]") && !manifest.contains("[dev-dependencies]"),
        "stage0_bootstrap must remain strictly std-only with zero external dependencies"
    );

    // 5. Every Rust source in stage0_bootstrap/src must forbid unsafe and contain zero floats.
    let lib_rs = fs::read_to_string(root.join("stage0_bootstrap/src/lib.rs")).unwrap();
    let main_rs = fs::read_to_string(root.join("stage0_bootstrap/src/main.rs")).unwrap();
    assert!(lib_rs.contains("#![forbid(unsafe_code)]"));
    assert!(main_rs.contains("#![forbid(unsafe_code)]"));

    let mut src_files = Vec::new();
    collect_files(&root.join("stage0_bootstrap/src"), &mut src_files);
    for path in src_files {
        let text = fs::read_to_string(&path).unwrap();
        for forbidden in ["unsafe {", "unsafe fn", "f32", "f64", "libLLVM", "extern \"C\""] {
            assert!(
                !text.contains(forbidden),
                "forbidden token `{forbidden}` in {}",
                path.display()
            );
        }
    }
}

#[test]
fn stage0_seed_fixed_point_and_smoke_suite() {
    let root = repo_root();
    let work = unique_work_dir("seed");
    let seed_src = root.join("self_host/dec_seed.dec");
    let seed_bin = work.join("dec-seed-linux-x86_64");

    // 1. Verify 3-stage self-hosting fixed point (`stage0 -> stage1 -> stage2 == stage3`)
    let report = stage0_bootstrap::bootstrap_verify(&seed_src, &work.join("boot"), Some(&seed_bin))
        .expect("3-stage self-host bootstrap fixed point must succeed");
    assert!(report.fixed_point_verified);
    assert_eq!(report.stage1_sha256, report.stage2_sha256);
    assert_eq!(report.stage2_sha256, report.stage3_sha256);
    assert_eq!(report.stage2_sha256, EXPECTED_SEED_ELF_SHA256);
    assert_static_elf(&seed_bin);

    // 2. Positive smoke check via emitted `dec-seed`: exact rationals, BigNum spill/unbox, & 0_H detection
    let smoke_src = work.join("smoke_pos.dec");
    let smoke_elf = work.join("smoke_pos.elf");
    fs::write(
        &smoke_src,
        concat!(
            "dec mul3(x: num) -> num:\n",
            "    x * 3\n",
            "dec main() -> num:\n",
            "    let r = (1 / 3) + (2 / 3)\n",
            "    assert r == 1\n",
            "    let big = walk(1, 50, mul3)\n",
            "    assert (big / big) == 1\n",
            "    assert has_hinge(0_H) == 1\n",
            "    assert has_hinge(0_D) == 0\n",
            "    42\n",
        ),
    )
    .unwrap();
    run_checked(
        Command::new(&seed_bin).arg(&smoke_src).arg(&smoke_elf),
        "dec-seed compile smoke_pos",
    );
    assert_static_elf(&smoke_elf);
    let pos_out = run_checked(&mut Command::new(&smoke_elf), "smoke_pos run");
    assert_eq!(pos_out.trim(), "42");

    // 3. Fail-closed negative controls via emitted `dec-seed` (`1 + 0_H` and `1 / 0_D` trap nonzero)
    for (tag, bad_code) in [
        ("add_hinge", "dec main() -> num:\n    1 + 0_H\n"),
        ("div_zero", "dec main() -> num:\n    1 / 0_D\n"),
    ] {
        let neg_src = work.join(format!("neg_{tag}.dec"));
        let neg_elf = work.join(format!("neg_{tag}.elf"));
        fs::write(&neg_src, bad_code).unwrap();
        run_checked(
            Command::new(&seed_bin).arg(&neg_src).arg(&neg_elf),
            &format!("dec-seed compile {tag}"),
        );
        let status = Command::new(&neg_elf).status().expect("run neg elf");
        assert!(!status.success(), "{tag} must trap nonzero at runtime");
    }

    let _ = fs::remove_dir_all(&work);
}
