use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use aod_llvm::{CodegenPlan, OptLevel};
use aodc::diagnostics::DiagnosticCode;
use aodc::eval::{DEFAULT_FUEL, DEFAULT_MAX_DEPTH};
use aodc::{
    build_aot_file, build_aot_source, check_source, compile_file_to_ir, compile_jit_source,
    emit_llvm_source, emit_llvm_source_with_plan, exec_ir_file, format_source,
    generate_typst_docs_for_paths, jit_file_captured, jit_source_with_plan_captured, run_file,
    run_source, DocGenOptions,
};

static SEQ: AtomicU64 = AtomicU64::new(0);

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

fn temp_dir(tag: &str) -> PathBuf {
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!(
        "aodc_trit_doc_{}_{}_{tag}",
        std::process::id(),
        seq
    ));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn assert_6mode_file_parity(path: &Path, expected: &str, tmp: &Path, stem: &str) {
    // 1. Exact VM
    let vm = run_file(path)
        .unwrap_or_else(|e| panic!("{stem} VM failed: {e}"))
        .to_stdout_string();
    assert_eq!(vm, expected, "{stem} VM mismatch");

    // 2. Hermetic DecIR v3
    let ir_text = compile_file_to_ir(path).unwrap();
    let ir_path = tmp.join(format!("{stem}.ir.json"));
    fs::write(&ir_path, &ir_text).unwrap();
    let ir_out = exec_ir_file(&ir_path).unwrap().to_stdout_string();
    assert_eq!(ir_out, expected, "{stem} DecIR v3 mismatch");

    // 3 & 4. AOT -O0 and -O2
    for (tag, opt) in [("o0", OptLevel::O0), ("o2", OptLevel::O2)] {
        let exe = tmp.join(format!("{stem}_{tag}"));
        build_aot_file(path, opt, &exe)
            .unwrap_or_else(|e| panic!("{stem} AOT -{tag} build failed: {e}"));
        let out = Command::new(&exe).output().unwrap();
        assert!(
            out.status.success(),
            "{stem} AOT -{tag} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
    }

    // 5 & 6. ORC LLJIT -O0 and -O2
    for (tag, opt) in [("o0", OptLevel::O0), ("o2", OptLevel::O2)] {
        let (jout, jres) = jit_file_captured(path, opt, DEFAULT_FUEL, DEFAULT_MAX_DEPTH)
            .unwrap_or_else(|e| panic!("{stem} JIT -{tag} compile failed: {e}"));
        jres.unwrap_or_else(|e| panic!("{stem} JIT -{tag} runtime failed: {e}"));
        assert_eq!(jout, expected);
    }
}

#[test]
fn hardware_primitives_forbidden_pre_codegen_across_all_backends() {
    let tmp = temp_dir("hw_forbidden_firewall");
    let never_exe = tmp.join("never_built");

    // Every binary hardware type, legacy ratio literal, bit-word builtin, and non-q4 bitwise
    // operator MUST fail statically with HardwarePrimitiveForbidden before any IR or binary.
    let hw_forbidden_cases: &[(&str, &str)] = &[
        (
            "int_return_type",
            "dec main() -> int:\n    0\n",
        ),
        (
            "int_binding",
            "dec main() -> trit:\n    let _x: int = 1\n    0\n",
        ),
        (
            "ratio_type",
            "dec main() -> trit:\n    let _x: ratio = 1/3tr\n    0\n",
        ),
        (
            "legacy_ratio_lit",
            "dec main() -> trit:\n    let _x = 1/3r\n    0\n",
        ),
        (
            "b8_type",
            "dec main() -> trit:\n    let _x: b8 = 1\n    0\n",
        ),
        (
            "b64_type",
            "dec main() -> trit:\n    let _x: b64 = 1\n    0\n",
        ),
        (
            "fixed_width_int64",
            "dec main() -> trit:\n    let _x: int64 = 1\n    0\n",
        ),
        (
            "fixed_width_u64",
            "dec main() -> trit:\n    let _x: u64 = 1\n    0\n",
        ),
        (
            "call_b64",
            "dec main() -> trit:\n    let _x = b64(1)\n    0\n",
        ),
        (
            "call_b8",
            "dec main() -> trit:\n    let _x = b8(1)\n    0\n",
        ),
        (
            "call_int",
            "dec main() -> trit:\n    let _x = int(1)\n    0\n",
        ),
        (
            "call_ratio",
            "dec main() -> trit:\n    let _x = ratio(1, 3)\n    0\n",
        ),
        (
            "call_b64_bits",
            "dec main() -> trit:\n    let _x = b64_bits(1)\n    0\n",
        ),
        (
            "call_u64_int",
            "dec main() -> trit:\n    let _x = u64_int(1)\n    0\n",
        ),
        (
            "call_pack_trit_ratio",
            "dec main() -> trit:\n    let _x = pack_trit_ratio(1/3tr)\n    0\n",
        ),
        (
            "call_pack_ratio",
            "dec main() -> trit:\n    let _x = pack_ratio(1/3tr)\n    0\n",
        ),
        (
            "call_pack",
            "dec main() -> trit:\n    let _x = pack(1)\n    0\n",
        ),
        (
            "bitwise_shl_trit",
            "dec main() -> trit:\n    let _x = 1 << 2\n    0\n",
        ),
        (
            "bitwise_shr_trit",
            "dec main() -> trit:\n    let _x = 8 >> 1\n    0\n",
        ),
        (
            "bitwise_and_trit",
            "dec main() -> trit:\n    let _x = 3 & 1\n    0\n",
        ),
        (
            "bitwise_or_trit",
            "dec main() -> trit:\n    let _x = 3 | 1\n    0\n",
        ),
        (
            "bitwise_xor_trit",
            "dec main() -> trit:\n    let _x = 3 ^ 1\n    0\n",
        ),
        (
            "bitwise_not_trit",
            "dec main() -> trit:\n    let _x = ~1\n    0\n",
        ),
        (
            "use_core_b64",
            "use aod::core::b64\ndec main() -> trit:\n    0\n",
        ),
        (
            "use_core_int",
            "use aod::core::int\ndec main() -> trit:\n    0\n",
        ),
        (
            "use_core_ratio",
            "use aod::core::ratio\ndec main() -> trit:\n    0\n",
        ),
        (
            "use_qext_from_ratio",
            "use aod::qext::qext_from_ratio\ndec main() -> trit:\n    0\n",
        ),
    ];

    for (tag, src) in hw_forbidden_cases {
        let chk_err = check_source(src).unwrap_err();
        assert_eq!(
            chk_err.code,
            DiagnosticCode::HardwarePrimitiveForbidden,
            "{tag}: expected HardwarePrimitiveForbidden from check_source, got {chk_err}"
        );
        assert_eq!(
            emit_llvm_source(src, OptLevel::O2).unwrap_err().code,
            DiagnosticCode::HardwarePrimitiveForbidden,
            "{tag}: emit_llvm_source must reject before codegen"
        );
        assert_eq!(
            build_aot_source(src, OptLevel::O2, &never_exe)
                .unwrap_err()
                .code,
            DiagnosticCode::HardwarePrimitiveForbidden,
            "{tag}: build_aot_source must reject before codegen"
        );
        assert!(!never_exe.exists(), "{tag}: binary must never be created");
        assert_eq!(
            compile_jit_source(src, OptLevel::O2).err().unwrap().code,
            DiagnosticCode::HardwarePrimitiveForbidden,
            "{tag}: compile_jit_source must reject before codegen"
        );
    }

    // Pure balanced-ternary implicit-coercion firewall remains strict (`trit + trit_ratio`,
    // `trit + t1`, `null == 0`, etc. fail with ImplicitCoercionForbidden).
    let implicit_coercion_cases: &[(&str, &str)] = &[
        (
            "trit_ratio_plus_trit",
            "dec main() -> trit:\n    let _x = 1/3tr + 1\n    0\n",
        ),
        (
            "trit_plus_t1",
            "dec main() -> trit:\n    let _x = 1 + 1t\n    0\n",
        ),
        (
            "trit_eq_bool",
            "dec main() -> trit:\n    let _x = (1 == true)\n    0\n",
        ),
        (
            "null_eq_trit",
            "dec main() -> trit:\n    let _x = (null == 0)\n    0\n",
        ),
    ];

    for (tag, src) in implicit_coercion_cases {
        let err = check_source(src).unwrap_err();
        assert_eq!(
            err.code,
            DiagnosticCode::ImplicitCoercionForbidden,
            "{tag}: expected ImplicitCoercionForbidden, got {err}"
        );
    }

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn pure_trit_and_trit_ratio_6mode_parity_including_bigtrit_spill_and_jit_ssa_promotion() {
    let root = repo_root();
    let tmp = temp_dir("trit_6mode");

    // 1. Repository fixtures using pure balanced-ternary `trit` and `trit_ratio`
    for rel in [
        "tests/fixtures/v2_smoke/trit_layer_separation.dec",
        "examples/first_principles/00_primitives.dec",
    ] {
        let p = root.join(rel);
        let expected = fs::read_to_string(p.with_extension("stdout")).unwrap();
        let stem = p.file_stem().unwrap().to_string_lossy().to_string();
        assert_6mode_file_parity(&p, &expected, &tmp, &stem);
    }

    // 2. Inline stress test: >32-trit BigTrit spill on `trit` & `trit_ratio`, rank lifting,
    //    sum/dot, map keys, and one-way `qext_from_trit_ratio` quarantine.
    let src = r#"##! Stress test for pure balanced-ternary `trit` and `trit_ratio` across inline SWAR and `BigTrit` spill.

use aod::qext:
    qext_from_trit_ratio, qext_render, qext_format_fixed

## Pair of pure balanced-ternary values.
struct TritPair:
    ## Balanced-ternary coordinate.
    x: trit
    ## Balanced-ternary rational weight.
    w: trit_ratio

dec main() -> trit:
    let max_t32: trit = 926510094425920
    let spilled: trit = (max_t32 + 5) * 3 - 15
    assert spilled // 3 == max_t32
    assert (spilled <=> max_t32) == 1t

    let big_q: trit_ratio = trit_ratio(spilled, 9)
    assert big_q.den == 3
    assert big_q.num == max_t32

    let vs: [trit; 3] = [1, -2, 4]
    let ws: [trit; 3] = [3, 5, 2]
    assert sum(vs) == 3
    assert dot(vs, ws) == 1
    assert ((vs + ws) |> +/) == 13

    let qs: [trit_ratio; 2] = [1/3tr, 1/6tr]
    assert sum(qs) == 1/2tr
    assert dot(qs, [3/1tr, 6/1tr]) == 2/1tr

    let m: map[trit, trit_ratio] = map[(1, 1/3tr), (2, 2/3tr)]
    assert m[1] + m[2] == 1/1tr

    let p = TritPair(13, 23/50tr)
    assert trit_ratio(46, 100) == p.w

    quarantine Q_ext:
        let qx = qext_from_trit_ratio(p.w)
        emit qext_render(qx)
        emit qext_format_fixed(qx, 3)

    emit spilled // 3
    emit big_q.den
    emit p.x
    emit p.w
    0
"#;
    let src_path = tmp.join("trit_spill_stress.dec");
    fs::write(&src_path, src).unwrap();
    let expected =
        "Q_ext(b\"23/50\")\nQ_ext(b\"0.460\")\n926510094425920\n3\n13\n23/50\n0\n";
    assert_6mode_file_parity(&src_path, expected, &tmp, "trit_spill_stress");

    // 3. Verify compiler-internal multi-bit SSA promotion (`trit_ssa_promotion = true`)
    //    continues to optimize and preserve exact VM==JIT parity on pure `trit` loops.
    let loop_src = r#"use aod::core::walk

dec step_trit(acc: trit) -> trit:
    (acc * 3 + 7) % 999983

dec main() -> trit:
    let fin = walk(1, 500, step_trit)
    emit fin
    0
"#;
    let vm_out = run_source(loop_src).unwrap().to_stdout_string();
    let base_plan = CodegenPlan::baseline_o2();
    let mut ssa_plan = CodegenPlan::baseline_o2();
    ssa_plan.trit_ssa_promotion = true;
    ssa_plan.branchless_select = true;
    let ir_ssa = emit_llvm_source_with_plan(loop_src, &ssa_plan).unwrap();
    assert!(!ir_ssa.is_empty());
    let (jit_base, r_base) =
        jit_source_with_plan_captured(loop_src, &base_plan, DEFAULT_FUEL, DEFAULT_MAX_DEPTH)
            .unwrap();
    r_base.unwrap();
    let (jit_ssa, r_ssa) =
        jit_source_with_plan_captured(loop_src, &ssa_plan, DEFAULT_FUEL, DEFAULT_MAX_DEPTH)
            .unwrap();
    r_ssa.unwrap();
    assert_eq!(jit_base, vm_out);
    assert_eq!(jit_ssa, vm_out);

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn fmt_preserves_doc_comments_idempotently_and_aodc_doc_checks_drift() {
    let root = repo_root();
    let tmp = temp_dir("fmt_and_doc");

    // 1. `format_source` preserves `##!` and `##` doc comments on module, struct, fields,
    //    enum, variants, constants, and functions idempotently!
    let doc_src = r#"##! Module-level documentation line 1.
##! Module-level documentation line 2.

## Exact scaling constant.
const SCALE: trit = 3

## Tagged ternary route.
enum RouteKind:
    ## Closed phase route.
    Closed
    ## Open route with signed shift.
    Shifted(trit)

## Balanced-ternary state record.
struct StateRec:
    ## Current ternary scalar.
    val: trit
    ## Exact rational ratio.
    frac: trit_ratio

## Advance state by one balanced-ternary step.
dec step_state:
    (s: StateRec) -> StateRec:
        return StateRec(s.val + SCALE, s.frac + 1/3tr)

## Entrypoint verifying doc-comment round-trip.
dec main:
    () -> trit:
        let s = step_state(StateRec(0, 0/1tr))
        assert s.val == 3 and s.frac == 1/3tr
        return 0
"#;
    let f1 = format_source(doc_src).unwrap();
    let f2 = format_source(&f1).unwrap();
    assert_eq!(f1, f2, "formatted doc-commented source must be idempotent");
    for needle in [
        "##! Module-level documentation line 1.",
        "##! Module-level documentation line 2.",
        "## Exact scaling constant.",
        "## Tagged ternary route.",
        "## Closed phase route.",
        "## Open route with signed shift.",
        "## Balanced-ternary state record.",
        "## Current ternary scalar.",
        "## Exact rational ratio.",
        "## Advance state by one balanced-ternary step.",
        "## Entrypoint verifying doc-comment round-trip.",
    ] {
        assert!(f1.contains(needle), "missing preserved doc comment `{needle}`:\n{f1}");
    }

    // 2. Generated `docs/manual/chapters/07_api_reference.typ` has zero drift vs `aodc doc --check`
    let api_typ = root.join("docs/manual/chapters/07_api_reference.typ");
    let cli_ok = Command::new(aodc_bin())
        .current_dir(&root)
        .args([
            "doc",
            "--check",
            "-o",
            "docs/manual/chapters/07_api_reference.typ",
            "stdlib/aod",
            "examples/first_principles",
        ])
        .output()
        .unwrap();
    assert!(
        cli_ok.status.success(),
        "aodc doc --check failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&cli_ok.stdout),
        String::from_utf8_lossy(&cli_ok.stderr)
    );

    // 3. Library API produces byte-identical Typst output containing documented pure-ternary structs/fns
    let rendered = generate_typst_docs_for_paths(
        &[
            root.join("stdlib/aod"),
            root.join("examples/first_principles"),
        ],
        Some(root.as_path()),
        &DocGenOptions::default(),
    )
    .unwrap();
    let on_disk = fs::read_to_string(&api_typ).unwrap();
    assert_eq!(rendered, on_disk, "library docgen must match 07_api_reference.typ byte-for-byte");
    for expected_item in [
        "= Native Dec API Reference (Structs, Enums, and Functions) <sec:api-reference>",
        "`stdlib::aod::trit`",
        "=== Struct `TritDelta3`",
        "=== Struct `TritKernelFour`",
        "=== Struct `TritSadarPair`",
        "=== Struct `TritQuadranceSpread`",
        "`trit_spread`",
        "`flip_trit_phase`",
        "`examples::first_principles::00_primitives`",
        "=== Struct `Delta3`",
    ] {
        assert!(
            on_disk.contains(expected_item),
            "07_api_reference.typ missing expected item `{expected_item}`"
        );
    }

    // 4. Negative drift check: modifying one byte causes `aodc doc --check` to exit non-zero
    let drifted = tmp.join("drifted_api.typ");
    fs::write(&drifted, format!("{on_disk}\n// drift\n")).unwrap();
    let cli_drift = Command::new(aodc_bin())
        .current_dir(&root)
        .args(["doc", "--check", "-o"])
        .arg(&drifted)
        .args(["stdlib/aod", "examples/first_principles"])
        .output()
        .unwrap();
    assert!(
        !cli_drift.status.success(),
        "aodc doc --check must fail when output drifts"
    );

    let _ = fs::remove_dir_all(&tmp);
}
