use std::path::PathBuf;
use std::process::Command;

use aod_core::json::{parse_strict_json, JsonValue};
use aod_core::sha256::Sha256;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn aodc_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_aodc"))
}

#[test]
fn self_host_four_stage_fixed_point_cli_json_and_trit_sample_parity() {
    let root = repo_root();
    let tmp_dir = std::env::temp_dir().join(format!("aodc_sh_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).unwrap();

    let custom_sample = tmp_dir.join("trit_pipeline_sample.dec");
    let stage2_bin = tmp_dir.join("aodc_stage2_emitted");
    let sample_src = "\
struct Vec2:
    x: trit
    y: trit

dec scale_role:
    (v: trit) where v > 10 -> trit:
        v * 2
    (0: trit) -> trit:
        99
    (v: trit) -> trit:
        -v + 3

dec add_sq(acc: trit, k: trit) -> trit:
    acc + (k * k)

dec triple(k: trit) -> trit:
    k * 3

dec main() -> trit:
    let anchor = 00_8
    assert anchor != 0_8
    let pt = Vec2(15, -7)
    let large: trit = -123456789tr
    assert -large == 123456789
    let xs = range_seq(1, 6)
    let sq_sum = fold(xs, 0, add_sq)
    let piped = each(xs, triple) |> +/
    let role = pt.x <=> pt.y
    let bonus = mux(role, -5, 0, 11)
    emit scale_role(pt.x)
    emit scale_role(0)
    emit scale_role(pt.y)
    emit sq_sum + piped + bonus
    0
";
    std::fs::write(&custom_sample, sample_src).unwrap();

    // 1. Verify 4-stage fixed-point bootstrap, JSON schema, and pure balanced-ternary sample 3-way parity
    let out = Command::new(aodc_bin())
        .current_dir(&root)
        .args([
            "bootstrap-verify",
            "--sample",
            &custom_sample.to_string_lossy(),
            "--emit-stage2",
            &stage2_bin.to_string_lossy(),
            "--json",
        ])
        .output()
        .expect("spawn aodc bootstrap-verify --json");
    assert!(
        out.status.success(),
        "bootstrap-verify failed: status={}, stderr={}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    let doc = parse_strict_json(stdout.trim()).expect("strict zero-float JSON");
    assert_eq!(
        doc.get("schema").and_then(JsonValue::as_str),
        Some("aod.dec.bootstrap_verify.v1")
    );
    assert_eq!(doc.get("status").and_then(JsonValue::as_str), Some("PASS"));
    assert_eq!(
        doc.get("fixed_point_verified").and_then(JsonValue::as_bool),
        Some(true)
    );
    assert_eq!(
        doc.get("sample_stdout_parity_verified")
            .and_then(JsonValue::as_bool),
        Some(true)
    );
    let s2_sha = doc.get("stage2_sha256").and_then(JsonValue::as_str).unwrap();
    let s3_sha = doc.get("stage3_sha256").and_then(JsonValue::as_str).unwrap();
    assert_eq!(s2_sha.len(), 64);
    assert_eq!(s2_sha, s3_sha, "SHA256(stage2) must equal SHA256(stage3)");
    let s2_bytes = doc.get("stage2_bytes").and_then(JsonValue::as_int).unwrap();
    let s3_bytes = doc.get("stage3_bytes").and_then(JsonValue::as_int).unwrap();
    assert_eq!(s2_bytes, s3_bytes);

    // 2. Verify emitted stage2 ELF64 header, SHA-256 identity, and static libc-free isolation
    let emitted_bytes = std::fs::read(&stage2_bin).expect("read emitted stage2 binary");
    assert!(emitted_bytes.starts_with(b"\x7FELF"));
    assert_eq!(Sha256::digest_hex(&emitted_bytes), s2_sha);
    let ldd_out = Command::new("ldd")
        .arg(&stage2_bin)
        .output()
        .expect("run ldd on stage2 ELF");
    let ldd_combined = format!(
        "{}{}",
        String::from_utf8_lossy(&ldd_out.stdout),
        String::from_utf8_lossy(&ldd_out.stderr)
    );
    assert!(
        ldd_combined.contains("not a dynamic executable")
            || ldd_combined.contains("statically linked"),
        "expected static libc-free ELF64, got ldd output: {ldd_combined}"
    );

    // 3. Negative control: §5.17 Spine Audit rejects source with zero `dec` blocks without creating output ELF
    let bad_sample = tmp_dir.join("missing_spine.dec");
    let bad_elf = tmp_dir.join("should_not_exist.elf");
    std::fs::write(&bad_sample, "const ONLY_CONST: trit = 42\n").unwrap();
    let bad_run = Command::new(&stage2_bin)
        .args([&bad_sample, &bad_elf])
        .output()
        .expect("run stage2 on malformed Dec source");
    assert!(
        !bad_run.status.success(),
        "malformed sample without dec block must be rejected by stage2 spine audit"
    );
    assert!(
        !bad_elf.exists(),
        "stage2 must not create output ELF when spine audit fails"
    );

    // 4. Negative control: stage2 self-host compiler itself rejects binary hardware types (`int`, `b64`)
    let hw_sample = tmp_dir.join("forbidden_hw_type.dec");
    let hw_elf = tmp_dir.join("should_not_exist_hw.elf");
    std::fs::write(&hw_sample, "dec main() -> int:\n    0\n").unwrap();
    let hw_run = Command::new(&stage2_bin)
        .args([&hw_sample, &hw_elf])
        .output()
        .expect("run stage2 on forbidden int type");
    assert!(
        !hw_run.status.success(),
        "stage2 self-host compiler must reject hidden hardware type `int`"
    );
    assert!(!hw_elf.exists());

    // 5. Compile and execute the pure-Dec Markov Q_4 chamber simulation directly via stage2 ELF64 (zero Rust!)
    let markov_src = root.join("examples/fractal_shells/02_selfhost_markov_q4_chamber.dec");
    let markov_expected =
        std::fs::read_to_string(root.join("examples/fractal_shells/02_selfhost_markov_q4_chamber.stdout"))
            .expect("read 02_selfhost_markov_q4_chamber.stdout");
    let markov_elf = tmp_dir.join("markov_q4_chamber_stage2.elf");
    let compile_markov = Command::new(&stage2_bin)
        .args([&markov_src, &markov_elf])
        .output()
        .expect("compile 02_selfhost_markov_q4_chamber.dec via stage2");
    assert!(
        compile_markov.status.success(),
        "stage2 failed to compile 02_selfhost_markov_q4_chamber.dec: stderr={}",
        String::from_utf8_lossy(&compile_markov.stderr)
    );
    let run_markov = Command::new(&markov_elf)
        .output()
        .expect("execute stage2-emitted markov_q4_chamber ELF64");
    assert!(
        run_markov.status.success(),
        "stage2-emitted markov_q4_chamber ELF64 exited nonzero: {:?}",
        run_markov.status
    );
    let actual_stdout = String::from_utf8(run_markov.stdout).unwrap();
    assert_eq!(
        actual_stdout, markov_expected,
        "stage2-compiled 02_selfhost_markov_q4_chamber.dec stdout mismatch"
    );

    // 6. Compile and execute all 5 pure `num`-only 2-to-1 trit-backed Phase S1/S2 witnesses directly via stage2 ELF64 (zero Rust!)
    for stem in [
        "01_num_only_markov_q4_wavelets",
        "02_num_bigtrit_stress_and_deep_q4",
        "03_multifile_enum_and_biglit",
        "04_transparent_chamber_and_observers",
        "05_markov_stochastic_convergence",
    ] {
        let src_path = root.join(format!("examples/selfhost_num/{stem}.dec"));
        let expected = std::fs::read_to_string(root.join(format!("examples/selfhost_num/{stem}.stdout")))
            .unwrap_or_else(|e| panic!("read {stem}.stdout: {e}"));
        let elf_path = tmp_dir.join(format!("{stem}_stage2.elf"));
        let comp = Command::new(&stage2_bin)
            .current_dir(&root)
            .args([&src_path, &elf_path])
            .output()
            .unwrap_or_else(|e| panic!("compile {stem}.dec via stage2: {e}"));
        assert!(
            comp.status.success(),
            "stage2 failed to compile {stem}.dec: stderr={}",
            String::from_utf8_lossy(&comp.stderr)
        );
        let elf_bytes = std::fs::read(&elf_path).expect("read emitted pure-num ELF64");
        assert!(elf_bytes.starts_with(b"\x7FELF"));
        let run = Command::new(&elf_path)
            .output()
            .unwrap_or_else(|e| panic!("execute {stem} ELF64: {e}"));
        assert!(
            run.status.success(),
            "stage2-emitted {stem} ELF64 exited nonzero: {:?}, stderr={}",
            run.status,
            String::from_utf8_lossy(&run.stderr)
        );
        let actual = String::from_utf8(run.stdout).unwrap();
        assert_eq!(actual, expected, "stage2-compiled {stem}.dec stdout mismatch");
    }

    // 7. Verify relative `use local::...:` multi-file resolution + enum pattern matching from temp dir
    let local_lib = tmp_dir.join("local_hinge_helper.dec");
    let local_main = tmp_dir.join("local_main.dec");
    let local_elf = tmp_dir.join("local_main.elf");
    std::fs::write(
        &local_lib,
        "enum GateState:\n    Closed\n    Open\n\ndec gate_ratio:\n    (GateState::Closed: GateState) -> num:\n        0_D\n    (GateState::Open: GateState) -> num:\n        61 / 52\n",
    )
    .unwrap();
    std::fs::write(
        &local_main,
        "use local::local_hinge_helper:\n    GateState, gate_ratio\n\ndec main() -> num:\n    assert gate_ratio(GateState::Closed) == 0_D\n    assert gate_ratio(GateState::Open) == 61 / 52\n    emit gate_ratio(GateState::Open)\n    0\n",
    )
    .unwrap();
    let local_comp = Command::new(&stage2_bin)
        .args([&local_main, &local_elf])
        .output()
        .expect("compile local:: multi-file test via stage2");
    assert!(
        local_comp.status.success(),
        "stage2 failed local:: multi-file compile: stderr={}",
        String::from_utf8_lossy(&local_comp.stderr)
    );
    let local_run = Command::new(&local_elf).output().expect("execute local_main.elf");
    assert!(local_run.status.success());
    assert_eq!(String::from_utf8(local_run.stdout).unwrap(), "61/52\n0\n");

    // 8. Negative fail-closed controls for `0_H` firewall, `0_D` division, fractional `//`/indexing, & BigTrit traps
    let neg_cases = [
        ("div_hinge", "dec main() -> num:\n    1 / 0_H\n"),
        ("div_zero", "dec main() -> num:\n    1 / 0_D\n"),
        ("add_hinge", "dec main() -> num:\n    1 + 0_H\n"),
        ("cmp_hinge", "dec main() -> num:\n    let b = 0_H < 1\n    0\n"),
        ("floordiv_frac", "dec main() -> num:\n    (1 / 2) // 1\n"),
        ("idx_frac", "dec main() -> num:\n    let xs = range_seq(0, 4)\n    xs[1 / 2]\n"),
        ("idx_hinge", "dec main() -> num:\n    let xs = range_seq(0, 4)\n    xs[0_H]\n"),
        (
            "bn_floordiv_frac",
            "dec p3(a: num) -> num:\n    a * 3\ndec main() -> num:\n    let b = walk(1, 50, p3)\n    (1 / b) // 1\n",
        ),
        (
            "bn_div_zero",
            "dec p3(a: num) -> num:\n    a * 3\ndec main() -> num:\n    let b = walk(1, 50, p3)\n    b / 0_D\n",
        ),
        (
            "bn_div_hinge",
            "dec p3(a: num) -> num:\n    a * 3\ndec main() -> num:\n    let b = walk(1, 50, p3)\n    b / 0_H\n",
        ),
        (
            "bn_add_hinge",
            "dec p3(a: num) -> num:\n    a * 3\ndec main() -> num:\n    let b = walk(1, 50, p3)\n    b + 0_H\n",
        ),
        (
            "bn_cmp_hinge",
            "dec p3(a: num) -> num:\n    a * 3\ndec main() -> num:\n    let b = walk(1, 50, p3)\n    let c = b < 0_H\n    0\n",
        ),
        (
            "bn_idx_oob",
            "dec p3(a: num) -> num:\n    a * 3\ndec main() -> num:\n    let b = walk(1, 50, p3)\n    let xs = range_seq(0, 4)\n    xs[b]\n",
        ),
        (
            "bn_mod_zero",
            "dec p3(a: num) -> num:\n    a * 3\ndec main() -> num:\n    let b = walk(1, 50, p3)\n    b % 0\n",
        ),
    ];
    for (name, src) in neg_cases {
        let neg_src = tmp_dir.join(format!("neg_{name}.dec"));
        let neg_elf = tmp_dir.join(format!("neg_{name}.elf"));
        std::fs::write(&neg_src, src).unwrap();
        let comp = Command::new(&stage2_bin)
            .args([&neg_src, &neg_elf])
            .output()
            .unwrap_or_else(|e| panic!("compile neg_{name}: {e}"));
        assert!(
            comp.status.success(),
            "stage2 failed to compile negative control {name}: {}",
            String::from_utf8_lossy(&comp.stderr)
        );
        let run = Command::new(&neg_elf)
            .output()
            .unwrap_or_else(|e| panic!("run neg_{name}: {e}"));
        assert!(
            !run.status.success(),
            "negative control {name} MUST fail closed (nonzero exit), stdout={}",
            String::from_utf8_lossy(&run.stdout)
        );
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
