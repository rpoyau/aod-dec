//! Phase S3--S4 & Phase 12 end-to-end verification suite:
//! 1. Permanent architectural guard: Rust exists EXCLUSIVELY in `stage0_bootstrap/`.
//! 2. 3-stage self-hosting fixed point (`stage0_bootstrap -> stage1 -> stage2 == stage3`).
//! 3. Lexical `strict_num` firewall across 100% of active `.dec` files (including `aodc_self.dec`)
//!    and `pure_math` firewall across all 6 mathematical stdlib modules.
//! 4. Live execution of all 8 pure-`num` self-hosted tools compiled to static libc-free ELF64 by `stage2`.

#![forbid(unsafe_code)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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
        "aod_phase_s3_{tag}_{}_{}",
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
        if name == ".git" || name == "target" || name == ".ci-aod-lint" {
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
    let out = Command::new("ldd")
        .arg(bin)
        .output()
        .expect("invoke ldd");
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
fn phase_s3_rust_stage0_bootstrap_only_guard() {
    let root = repo_root();

    // 1. Legacy non-bootstrap crates/ directory MUST be retired.
    assert!(
        !root.join("crates").exists(),
        "Phase S3 violation: legacy `crates/` directory must remain retired"
    );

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
    assert_eq!(
        verified_archive_files, 15,
        "expected 15 verified archive files in reference/aod-dec-dev/SHA256SUMS"
    );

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

    // 3. Scan the entire repository for forbidden active Rust outside stage0_bootstrap/ and any Python files.
    let mut all_files = Vec::new();
    collect_files(&root, &mut all_files);
    for path in &all_files {
        let rel = path.strip_prefix(&root).unwrap();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        assert_ne!(
            ext,
            "py",
            "Zero-Python violation: found {}",
            rel.display()
        );
        if rel.starts_with("reference/aod-dec-dev") {
            continue;
        }
        if ext == "rs" {
            assert!(
                rel.starts_with("stage0_bootstrap"),
                "Phase S3 violation: active Rust file outside `stage0_bootstrap/`: {}",
                rel.display()
            );
        }
        if path.file_name().and_then(|n| n.to_str()) == Some("Cargo.toml") {
            assert!(
                rel == Path::new("Cargo.toml") || rel == Path::new("stage0_bootstrap/Cargo.toml"),
                "Phase S3 violation: unexpected Cargo.toml outside `stage0_bootstrap/`: {}",
                rel.display()
            );
        }
    }

    // 4. stage0_bootstrap/Cargo.toml must have zero external dependencies.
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
fn stage0_bootstrap_fixed_point_and_full_selfhost_toolchain_suite() {
    let root = repo_root();
    let work = unique_work_dir("toolchain");
    let bin_dir = work.join("bin");
    let scratch_dir = work.join("scratch");
    fs::create_dir_all(&bin_dir).unwrap();
    fs::create_dir_all(&scratch_dir).unwrap();

    // 1. Run 3-stage self-host fixed point: stage0_bootstrap -> stage1 -> stage2 == stage3
    let compiler_src = root.join("self_host/aodc_self.dec");
    let stage2_bin = bin_dir.join("aodc_stage2");
    let report = stage0_bootstrap::bootstrap_verify(
        &compiler_src,
        &work.join("boot"),
        Some(&stage2_bin),
    )
    .expect("3-stage self-host bootstrap fixed point must succeed");
    assert!(report.fixed_point_verified);
    assert_eq!(report.stage1_sha256, report.stage2_sha256);
    assert_eq!(report.stage2_sha256, report.stage3_sha256);
    assert_static_elf(&stage2_bin);

    // 2. Compile ALL 8 pure-num self-hosted tools via stage2 (ZERO Rust execution!)
    let tool_names = [
        "test_sys_primitives",
        "aod_fmt",
        "aod_audit",
        "aod_docgen",
        "aod_manual_data",
        "aod_manual_verify",
        "aod_net_daemon",
        "aod_audit_pdf",
    ];
    for tool in tool_names {
        let src = root.join(format!("tools/selfhost/{tool}.dec"));
        let out = bin_dir.join(tool);
        let mut cmd = Command::new(&stage2_bin);
        cmd.current_dir(&root).arg(&src).arg(&out);
        run_checked(&mut cmd, &format!("stage2 compile {tool}"));
        assert_static_elf(&out);
    }

    // 3. Run test_sys_primitives (unit + live AF_UNIX client-server line & framed streaming)
    let sys_bin = bin_dir.join("test_sys_primitives");
    let sys_tmp = scratch_dir.join("sys_roundtrip.txt");
    let sys_out = run_checked(
        Command::new(&sys_bin)
            .current_dir(&root)
            .arg("unit")
            .arg(&sys_tmp),
        "test_sys_primitives unit",
    );
    assert!(sys_out.contains("SYS_S3_PASS"), "got: {sys_out}");

    // Live AF_UNIX client-server line + framed streaming test
    let sock_sys = scratch_dir.join("sys_test.sock");
    let sock_sys_str = sock_sys.to_string_lossy().into_owned();
    let srv_bin = sys_bin.clone();
    let root_srv = root.clone();
    let sock_for_srv = sock_sys_str.clone();
    let srv_handle = thread::spawn(move || {
        Command::new(&srv_bin)
            .current_dir(&root_srv)
            .arg("server")
            .arg(&sock_for_srv)
            .output()
            .expect("test_sys_primitives server")
    });
    for _ in 0..50 {
        if sock_sys.exists() {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let cli_out = run_checked(
        Command::new(&sys_bin)
            .current_dir(&root)
            .arg("client")
            .arg(&sock_sys_str),
        "test_sys_primitives AF_UNIX client",
    );
    let expected_frame_sha = stage0_bootstrap::sha256::sha256_hex(b"DUON_FRAME_0H");
    assert!(cli_out.contains(&expected_frame_sha), "got: {cli_out}");
    let srv_res = srv_handle.join().expect("server thread join");
    assert!(
        srv_res.status.success(),
        "test_sys_primitives server failed: {}",
        String::from_utf8_lossy(&srv_res.stderr)
    );

    // 4. Collect EVERY active `.dec` file in the repository (outside frozen archives)
    let mut all_repo_files = Vec::new();
    collect_files(&root, &mut all_repo_files);
    let mut active_dec_files: Vec<PathBuf> = all_repo_files
        .into_iter()
        .filter(|p| {
            let rel = p.strip_prefix(&root).unwrap();
            !rel.starts_with("reference/aod-dec-dev")
                && !rel.starts_with("tests/fixtures/v1_examples")
                && p.extension().and_then(|e| e.to_str()) == Some("dec")
        })
        .collect();
    active_dec_files.sort();
    assert_eq!(
        active_dec_files.len(),
        42,
        "expected 42 active pure-num .dec files, found {}",
        active_dec_files.len()
    );

    // 5. Run self-hosted `aod_fmt check` across ALL 42 active `.dec` files
    let mut fmt_cmd = Command::new(bin_dir.join("aod_fmt"));
    fmt_cmd.current_dir(&root).arg("check");
    for f in &active_dec_files {
        fmt_cmd.arg(f.strip_prefix(&root).unwrap());
    }
    let fmt_out = run_checked(&mut fmt_cmd, "aod_fmt check");
    assert!(fmt_out.contains("aod_fmt: check OK (42 files)"));

    // 6. Run self-hosted `aod_audit <file> strict_num` across ALL 42 active `.dec` files (including aodc_self.dec!)
    let audit_bin = bin_dir.join("aod_audit");
    for f in &active_dec_files {
        let rel = f.strip_prefix(&root).unwrap();
        let out = run_checked(
            Command::new(&audit_bin)
                .current_dir(&root)
                .arg(rel)
                .arg("strict_num"),
            &format!("aod_audit strict_num {}", rel.display()),
        );
        assert!(out.contains("\"hooks_passed\": 6"));
        assert!(out.contains("\"strict_num_only\": true"));
        assert!(out.contains("\"status\": \"PASS\""));
        if rel == Path::new("self_host/aodc_self.dec") {
            assert!(out.contains(&report.compiler_source_sha256));
        }
    }

    // 6b. Run `aod_audit <file> pure_math` across all 6 mathematical stdlib modules
    for math_mod in [
        "stdlib/num/q4.dec",
        "stdlib/num/wavelet.dec",
        "stdlib/num/support.dec",
        "stdlib/num/chamber.dec",
        "stdlib/num/markov.dec",
        "stdlib/num/cluster_sadar.dec",
    ] {
        let out = run_checked(
            Command::new(&audit_bin)
                .current_dir(&root)
                .arg(math_mod)
                .arg("pure_math"),
            &format!("aod_audit pure_math {math_mod}"),
        );
        assert!(out.contains("\"hooks_passed\": 6"));
        assert!(out.contains("\"pure_math_only\": true"));
        assert!(out.contains("\"status\": \"PASS\""));
    }

    // 6c. Negative control on `aod_audit`: `bool`, `bytes`, `b"`, and `aod::sys` in pure_math MUST fail closed!
    for (bad_name, bad_src, mode) in [
        ("bad_bool.dec", "dec f(x: bool) -> num:\n    0\n", "strict_num"),
        ("bad_true.dec", "dec main() -> num:\n    let x = true\n    0\n", "strict_num"),
        ("bad_bytes.dec", "dec f(x: bytes) -> num:\n    0\n", "strict_num"),
        ("bad_bstr.dec", "dec main() -> num:\n    let s = b\"hi\"\n    0\n", "strict_num"),
        (
            "bad_math_sys.dec",
            "use aod::sys:\n    read_file\ndec f(x: num) -> num:\n    x\n",
            "pure_math",
        ),
    ] {
        let bad_p = scratch_dir.join(bad_name);
        fs::write(&bad_p, bad_src).unwrap();
        assert!(
            !Command::new(&audit_bin)
                .current_dir(&root)
                .arg(&bad_p)
                .arg(mode)
                .status()
                .unwrap()
                .success(),
            "aod_audit {mode} must reject {bad_name}"
        );
    }

    // 7. Run self-hosted `aod_docgen check` on docs/manual/chapters/08_selfhost_num_api.typ
    //    and verify `stdlib/num/cluster_sadar.dec` SHA-256 in 07_api_reference.typ
    let docgen_out = run_checked(
        Command::new(bin_dir.join("aod_docgen"))
            .current_dir(&root)
            .arg("check")
            .arg("docs/manual/chapters/08_selfhost_num_api.typ")
            .arg("stdlib/num/q4.dec")
            .arg("stdlib/num/wavelet.dec")
            .arg("stdlib/num/support.dec")
            .arg("stdlib/num/chamber.dec")
            .arg("stdlib/num/markov.dec")
            .arg("stdlib/num/text.dec")
            .arg("stdlib/num/net.dec"),
        "aod_docgen check",
    );
    assert!(docgen_out.contains("aod_docgen: check OK"));
    let cs_sha = stage0_bootstrap::sha256::sha256_hex(
        &fs::read(root.join("stdlib/num/cluster_sadar.dec")).unwrap(),
    );
    let api07 = fs::read_to_string(root.join("docs/manual/chapters/07_api_reference.typ")).unwrap();
    assert!(
        api07.contains(&cs_sha),
        "07_api_reference.typ is out of sync with stdlib/num/cluster_sadar.dec ({cs_sha})"
    );

    // 7b. Verify pinned vendored files & P16@3a00ddf dev binding in SOURCE_BINDING.json
    let sb = fs::read_to_string(root.join("SOURCE_BINDING.json"))
        .expect("read SOURCE_BINDING.json");
    assert!(sb.contains("\"id\": \"P8@ec9568b\""));
    assert!(sb.contains("\"id\": \"P16@3a00ddf\""));
    assert!(sb.contains("3a00ddf8cd12a165c706081573b708c69f66f63e"));
    for (rel, expected) in [
        (
            "bindings/aod/main_registry.json",
            "e9044676f91fdcaeffa8f1a1d21d605358a0923ec9fd6788146822b6d496c884",
        ),
        (
            "bindings/aod/aod_schema.typ",
            "4e6861360657c906ab18499afd1c114b87c8521ead1df471ddc28ab8e9c44d46",
        ),
        (
            "bindings/aod/s2_vectors/rational_core.jsonl",
            "a852094458a884ec456fd712a1fbfdb8cff46f2e90095b74bafe7644ad72cc99",
        ),
        (
            "bindings/aod/s2_vectors/symbolic_and_display.jsonl",
            "d2ea7c41ff7fb7b62258cb137576f12f667c38377406d695557fa37b3541d19f",
        ),
        (
            "bindings/aod/s4_fixtures/wavelet_shedding_simulation.csv",
            "d7b0592997d47b2b550508d663afe8943a98ba9d58d087ce77e9d4d0a0c3ff40",
        ),
    ] {
        let actual = stage0_bootstrap::sha256::sha256_hex(&fs::read(root.join(rel)).unwrap());
        assert_eq!(actual, expected, "vendored binding drift in {rel}");
    }

    // 8. Run self-hosted `aod_manual_data check` (live chamber + Markov + RC-047..RC-052 -> JSON parity)
    let data_out = run_checked(
        Command::new(bin_dir.join("aod_manual_data"))
            .current_dir(&root)
            .arg("check")
            .arg("docs/manual/data/selfhost_num_witnesses.json"),
        "aod_manual_data check",
    );
    assert!(data_out.contains("aod_manual_data: check OK"));

    // 9. Run self-hosted `aod_manual_verify` (6 witnesses + 12 manual fixtures + 37 negative controls + 10 chapters zero-raster)
    let mv_out = run_checked(
        Command::new(bin_dir.join("aod_manual_verify"))
            .current_dir(&root)
            .arg(&stage2_bin)
            .arg(&scratch_dir),
        "aod_manual_verify",
    );
    assert!(mv_out.contains("\"witnesses_verified\": 6"));
    assert!(mv_out.contains("\"manual_examples_verified\": 12"));
    assert!(mv_out.contains("\"negative_controls_verified\": 17"));
    assert!(mv_out.contains("\"manual_neg_controls_verified\": 7"));
    assert!(mv_out.contains("\"cluster_sadar_neg_controls_verified\": 13"));
    assert!(mv_out.contains("\"typst_chapters_zero_raster_checked\": 10"));
    assert!(mv_out.contains("\"status\": \"PASS\""));

    // 10. Run self-hosted `aod_net_daemon` over BOTH `/net/bus` stdio AND live `AF_UNIX` client-server
    let net_bin = bin_dir.join("aod_net_daemon");
    let mut bus_child = Command::new(&net_bin)
        .current_dir(&root)
        .arg("server")
        .arg("/net/bus")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn aod_net_daemon /net/bus");
    bus_child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"STATUS\nQUIT\n")
        .unwrap();
    let bus_res = bus_child.wait_with_output().unwrap();
    assert!(bus_res.status.success());
    let bus_stdout = String::from_utf8_lossy(&bus_res.stdout);
    assert!(bus_stdout.contains("OK 1/9 2/3 2/9\nBYE\n"), "got: {bus_stdout}");

    let sock_net = scratch_dir.join("net_daemon.sock");
    let sock_net_str = sock_net.to_string_lossy().into_owned();
    let net_srv_bin = net_bin.clone();
    let root_net = root.clone();
    let sock_net_for_srv = sock_net_str.clone();
    let net_srv_handle = thread::spawn(move || {
        Command::new(&net_srv_bin)
            .current_dir(&root_net)
            .arg("server")
            .arg(&sock_net_for_srv)
            .output()
            .expect("aod_net_daemon AF_UNIX server")
    });
    for _ in 0..50 {
        if sock_net.exists() {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let net_cli_out = run_checked(
        Command::new(&net_bin)
            .current_dir(&root)
            .arg("client")
            .arg(&sock_net_str),
        "aod_net_daemon AF_UNIX client",
    );
    let expected_ack = format!(
        "ACK:{}",
        stage0_bootstrap::sha256::sha256_hex(b"DN03_WAVELET_0H")
    );
    assert!(net_cli_out.contains(&expected_ack), "got: {net_cli_out}");
    let net_srv_res = net_srv_handle.join().expect("net daemon server join");
    assert!(
        net_srv_res.status.success(),
        "aod_net_daemon server failed: {}",
        String::from_utf8_lossy(&net_srv_res.stderr)
    );

    // 11. Run self-hosted `aod_audit_pdf` against synthetic valid deterministic pair + 4 hostile PDFs
    let pdf_bin = bin_dir.join("aod_audit_pdf");
    let mut valid_pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog >> endobj\n".to_vec();
    valid_pdf.resize(2048, b' ');
    valid_pdf.extend_from_slice(b"\n%%EOF\n");
    let pdf1 = scratch_dir.join("valid_1.pdf");
    let pdf2 = scratch_dir.join("valid_2.pdf");
    fs::write(&pdf1, &valid_pdf).unwrap();
    fs::write(&pdf2, &valid_pdf).unwrap();
    let expected_pdf_sha = stage0_bootstrap::sha256::sha256_hex(&valid_pdf);
    let pdf_out = run_checked(
        Command::new(&pdf_bin)
            .current_dir(&root)
            .arg(&pdf1)
            .arg(&pdf2),
        "aod_audit_pdf valid deterministic pair",
    );
    assert!(pdf_out.contains(&expected_pdf_sha));
    assert!(pdf_out.contains("\"deterministic_match\": true"));
    assert!(pdf_out.contains("\"raster_violations\": 0"));
    assert!(pdf_out.contains("\"status\": \"PASS\""));

    // Hostile PDF 1: embedded `/Subtype /Image`
    let mut hostile_img1 = valid_pdf.clone();
    hostile_img1.splice(60..60, b"/Subtype /Image".iter().copied());
    let h1 = scratch_dir.join("hostile_img1.pdf");
    fs::write(&h1, &hostile_img1).unwrap();
    assert!(
        !Command::new(&pdf_bin).arg(&h1).status().unwrap().success(),
        "aod_audit_pdf must reject /Subtype /Image"
    );

    // Hostile PDF 2: compact `/Subtype/Image`
    let mut hostile_img2 = valid_pdf.clone();
    hostile_img2.splice(60..60, b"/Subtype/Image".iter().copied());
    let h2 = scratch_dir.join("hostile_img2.pdf");
    fs::write(&h2, &hostile_img2).unwrap();
    assert!(
        !Command::new(&pdf_bin).arg(&h2).status().unwrap().success(),
        "aod_audit_pdf must reject /Subtype/Image"
    );

    // Hostile PDF 3: missing `%%EOF`
    let mut hostile_trunc = b"%PDF-1.7\n1 0 obj << /Type /Catalog >> endobj\n".to_vec();
    hostile_trunc.resize(2048, b' ');
    let h3 = scratch_dir.join("hostile_trunc.pdf");
    fs::write(&h3, &hostile_trunc).unwrap();
    assert!(
        !Command::new(&pdf_bin).arg(&h3).status().unwrap().success(),
        "aod_audit_pdf must reject truncated PDF missing %%EOF"
    );

    // Hostile PDF 4: non-deterministic pair (`pdf1 != pdf_diff`)
    let mut pdf_diff_bytes = valid_pdf.clone();
    pdf_diff_bytes[100] = b'X';
    let h4 = scratch_dir.join("valid_diff.pdf");
    fs::write(&h4, &pdf_diff_bytes).unwrap();
    assert!(
        !Command::new(&pdf_bin)
            .arg(&pdf1)
            .arg(&h4)
            .status()
            .unwrap()
            .success(),
        "aod_audit_pdf must reject non-deterministic PDF pair"
    );

    let _ = fs::remove_dir_all(&work);
}
