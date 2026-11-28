use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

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
    x: int
    y: int

dec scale_role:
    (v: int) where v > 10 -> int:
        v * 2
    (0: int) -> int:
        99
    (v: int) -> int:
        -v + 3

dec add_sq(acc: int, k: int) -> int:
    acc + (k * k)

dec triple(k: int) -> int:
    k * 3

dec main() -> int:
    let anchor = 00_8
    assert anchor != 0_8
    let pt = Vec2(15, -7)
    let packed = b64(-123456789)
    let unpacked = int(packed)
    assert unpacked == -123456789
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

    // 1. Verify 4-stage fixed-point bootstrap, JSON schema, and custom Trit-Boxed sample 3-way parity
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
    std::fs::write(&bad_sample, "const ONLY_CONST: int = 42\n").unwrap();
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

    // 4. Multi-file imported struct as field (minimal control + nontrivial computed VM parity)
    let mf_dir = tmp_dir.join("multi_file");
    std::fs::create_dir_all(&mf_dir).unwrap();
    let net_src = "struct Net:\n    x: int\n";
    std::fs::write(mf_dir.join("net.dec"), net_src).unwrap();
    let minimal_imported = mf_dir.join("minimal_imported.dec");
    let minimal_local = mf_dir.join("minimal_local.dec");
    let minimal_body = "\
struct Teaching:
    n: Net
    labels: [[int]]

dec main() -> int:
    0
";
    std::fs::write(&minimal_imported, format!("use net:\n    Net\n\n{minimal_body}")).unwrap();
    std::fs::write(&minimal_local, format!("{net_src}\n{minimal_body}")).unwrap();
    for (label, src_path) in [("imported_min", &minimal_imported), ("local_min", &minimal_local)] {
        let elf = mf_dir.join(format!("{label}.elf"));
        let vm = Command::new(aodc_bin())
            .args(["run", &src_path.to_string_lossy()])
            .output()
            .expect("vm minimal");
        assert!(vm.status.success(), "{label} vm failed: {}", String::from_utf8_lossy(&vm.stderr));
        let comp = Command::new(&stage2_bin)
            .args([src_path, &elf])
            .output()
            .expect("stage2 minimal");
        assert!(comp.status.success(), "{label} stage2 failed: {}", String::from_utf8_lossy(&comp.stderr));
        let run = Command::new(&elf).output().expect("run minimal elf");
        assert!(run.status.success());
        assert_eq!(run.stdout, vm.stdout);
    }

    let nontrivial_imported = mf_dir.join("nontrivial_imported.dec");
    let nontrivial_elf = mf_dir.join("nontrivial_imported.elf");
    std::fs::write(
        &nontrivial_imported,
        "\
use net:
    Net

struct Teaching:
    n: Net
    labels: [[int]]

dec main() -> int:
    let t = Teaching(Net(42), [[1, 2], [3, 4]])
    t.n.x + t.labels[1][1]
",
    )
    .unwrap();
    let vm_nt = Command::new(aodc_bin())
        .args(["run", &nontrivial_imported.to_string_lossy()])
        .output()
        .expect("vm nontrivial");
    assert!(vm_nt.status.success());
    let s2_nt = Command::new(&stage2_bin)
        .args([&nontrivial_imported, &nontrivial_elf])
        .output()
        .expect("stage2 nontrivial");
    assert!(s2_nt.status.success(), "stage2 nontrivial failed");
    let run_nt = Command::new(&nontrivial_elf).output().expect("run nontrivial elf");
    assert!(run_nt.status.success());
    assert_eq!(String::from_utf8_lossy(&run_nt.stdout).trim(), "46");
    assert_eq!(run_nt.stdout, vm_nt.stdout);

    // 5. Separate 6-argument (21) and 7-argument (28) function calls with VM parity
    for (arity, want) in [(6usize, "21"), (7usize, "28")] {
        let names = ["a", "b", "c", "d", "e", "f", "g"];
        let params: String = names[..arity]
            .iter()
            .map(|n| format!("{n}: int"))
            .collect::<Vec<_>>()
            .join(", ");
        let sum_expr = names[..arity].join(" + ");
        let args: String = (1..=arity)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let src_path = mf_dir.join(format!("arity_{arity}.dec"));
        let elf_path = mf_dir.join(format!("arity_{arity}.elf"));
        std::fs::write(
            &src_path,
            format!("dec example({params}) -> int:\n    {sum_expr}\n\ndec main() -> int:\n    example({args})\n"),
        )
        .unwrap();
        let vm_ar = Command::new(aodc_bin())
            .args(["run", &src_path.to_string_lossy()])
            .output()
            .expect("vm arity");
        assert!(vm_ar.status.success());
        assert_eq!(String::from_utf8_lossy(&vm_ar.stdout).trim(), want);
        let s2_ar = Command::new(&stage2_bin)
            .args([&src_path, &elf_path])
            .output()
            .expect("stage2 arity");
        assert!(s2_ar.status.success(), "stage2 arity {arity} failed");
        let run_ar = Command::new(&elf_path).output().expect("run arity elf");
        assert!(run_ar.status.success());
        assert_eq!(String::from_utf8_lossy(&run_ar.stdout).trim(), want);
        assert_eq!(run_ar.stdout, vm_ar.stdout);
    }

    // 6. PR #12 nominal package identity: diamond sharing passes; same-name cross-module impostor rejected
    std::fs::write(
        mf_dir.join("pkg_a.dec"),
        "struct Token:\n    v: int\n\ndec consume_a(t: Token) -> int:\n    return t.v + 10\n",
    )
    .unwrap();
    std::fs::write(
        mf_dir.join("pkg_b.dec"),
        "struct Token:\n    v: int\n\ndec make_b(x: int) -> Token:\n    return Token(x)\n",
    )
    .unwrap();
    let nominal_bad = mf_dir.join("nominal_impostor.dec");
    let nominal_bad_elf = mf_dir.join("nominal_impostor.elf");
    std::fs::write(
        &nominal_bad,
        "use pkg_a:\n    consume_a\nuse pkg_b:\n    make_b\n\ndec main() -> int:\n    return consume_a(make_b(5))\n",
    )
    .unwrap();
    let s2_imp = Command::new(&stage2_bin)
        .args([&nominal_bad, &nominal_bad_elf])
        .output()
        .expect("stage2 impostor");
    assert!(
        !s2_imp.status.success() && !nominal_bad_elf.exists(),
        "stage2 must reject cross-package nominal struct impostor"
    );

    std::fs::write(
        mf_dir.join("mid_a.dec"),
        "use net:\n    Net\n\ndec make_net(v: int) -> Net:\n    return Net(v)\n",
    )
    .unwrap();
    std::fs::write(
        mf_dir.join("mid_b.dec"),
        "use net:\n    Net\n\ndec read_net(n: Net) -> int:\n    return n.x * 3\n",
    )
    .unwrap();
    let diamond_src = mf_dir.join("diamond.dec");
    let diamond_elf = mf_dir.join("diamond.elf");
    std::fs::write(
        &diamond_src,
        "use mid_a:\n    make_net\nuse mid_b:\n    read_net\n\ndec main() -> int:\n    return read_net(make_net(11))\n",
    )
    .unwrap();
    let s2_dia = Command::new(&stage2_bin)
        .args([&diamond_src, &diamond_elf])
        .output()
        .expect("stage2 diamond");
    assert!(s2_dia.status.success(), "diamond nominal sharing must pass on stage2");
    let run_dia = Command::new(&diamond_elf).output().expect("run diamond elf");
    assert!(run_dia.status.success());
    assert_eq!(String::from_utf8_lossy(&run_dia.stdout).trim(), "33");

    // 7. Representative multi-file typed request-struct application entry (Stage 2 ELF == VM parity)
    std::fs::write(
        mf_dir.join("route_model.dec"),
        "\
struct RouteEntry:
    key: int
    weight: int

struct RouteReq:
    route: RouteEntry
    cap: int
    pulse: t1
    bias: int

dec apply_req(req: RouteReq) -> RouteEntry:
    let delta = mux(req.pulse, -2, 0, 3)
    let next_w = select((req.cap > 0), (req.route.weight + delta + req.bias), req.route.weight)
    return RouteEntry(req.route.key, next_w)
",
    )
    .unwrap();
    let app_src = mf_dir.join("route_app_entry.dec");
    let app_elf = mf_dir.join("route_app_entry.elf");
    std::fs::write(
        &app_src,
        "\
use route_model:
    RouteEntry, RouteReq, apply_req

dec score7(a: int, b: int, c: int, d: int, e: int, f: int, g: int) -> int:
    return a + b + c + d + e + f + g

dec main() -> int:
    let anchor = 00_8
    assert anchor != 0_8
    let r0 = RouteEntry(8192, -1)
    let pulse = 1 <=> 0
    let req = RouteReq(r0, 4096, pulse, 4)
    let r1 = apply_req(req)
    emit r1.key
    emit r1.weight
    return score7(r1.weight, 1, 2, 3, 4, 5, 6)
",
    )
    .unwrap();
    let vm_app = Command::new(aodc_bin())
        .args(["run", &app_src.to_string_lossy()])
        .output()
        .expect("vm route app");
    assert!(vm_app.status.success(), "vm route app failed: {}", String::from_utf8_lossy(&vm_app.stderr));
    let s2_app = Command::new(&stage2_bin)
        .args([&app_src, &app_elf])
        .output()
        .expect("stage2 route app");
    assert!(s2_app.status.success(), "stage2 route app failed");
    let run_app = Command::new(&app_elf).output().expect("run route app elf");
    assert!(run_app.status.success());
    assert_eq!(String::from_utf8_lossy(&run_app.stdout), "8192\n6\n27\n");
    assert_eq!(run_app.stdout, vm_app.stdout);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[derive(Clone, Copy, Debug)]
enum Backend {
    Vm,
    IrExec,
    JitO2,
    AotO2,
    Stage2,
    Stage3,
}

impl Backend {
    fn tag(self) -> &'static str {
        match self {
            Backend::Vm => "vm",
            Backend::IrExec => "ir_exec",
            Backend::JitO2 => "jit_o2",
            Backend::AotO2 => "aot_o2",
            Backend::Stage2 => "stage2",
            Backend::Stage3 => "stage3",
        }
    }
}

struct SharedStages {
    work_dir: PathBuf,
    stage2_bin: PathBuf,
    stage3_bin: PathBuf,
    probe_src: PathBuf,
}

static SHARED_STAGES: OnceLock<SharedStages> = OnceLock::new();

const PROBE_SUITE_SRC: &str = "\
use stdlib::aod::net:
    ShardIntTable, empty_shard_int_table, shard_int_add, shard_int_get_or, shard_int_len, shard_int_nonzero_count, shard_int_put
use stdlib::aod::sectors::awareness_mindfulness_eval

struct Wrap:
    tag: bytes
    xs: [[int]]
    flag: bool
    trit: t1

dec make_pair(x: int) -> (int, [int]):
    (x * 3, [x, x + 1, x + 2])

dec classify_typed:
    (b\"\": bytes) -> int:
        111
    (b\"abc\": bytes) -> int:
        222
    (_s: bytes) -> int:
        333

dec classify_untyped:
    (b\"\") -> int:
        444
    (b\"xy\") -> int:
        555
    (_s: bytes) -> int:
        666

dec classify_pair:
    (b\"\": bytes, 0: int) -> int:
        10
    (b\"\": bytes, n: int) -> int:
        20 + n
    (b\"hi\": bytes, n: int) -> int:
        30 + n
    (_s: bytes, n: int) -> int:
        40 + n

dec make_empty() -> bytes:
    slice_bytes(b\"abc\", 1, 1)

dec main() -> ():
    let empty_list: [int] = []
    let r1: [int] = [1, 2]
    let r3: [int] = [3]
    let nested: [[int]] = [r1, empty_list, r3]
    let p = make_pair(7)
    let (v, xs) = make_pair(10)
    let (_, ys) = make_pair(4)
    assert xs == [10, 11, 12]
    assert xs != [10, 11, 13]
    assert p == make_pair(7)
    assert p != make_pair(8)
    let w = Wrap(b\"ok\", nested, true, t1(-1))
    assert w == Wrap(b\"ok\", [r1, empty_list, r3], true, t1(-1))
    assert w != Wrap(b\"no\", [r1, empty_list, r3], true, t1(-1))
    let dyn_empty = make_empty()
    let t0 = empty_shard_int_table(0)
    let (new1, t1_tbl) = shard_int_put(t0, 42, 7)
    let (new2, v2, t2_tbl) = shard_int_add(t1_tbl, 42, -7)
    let (new3, v3, t3_tbl) = shard_int_add(t2_tbl, 99, 13)
    emit empty_list
    emit nested
    emit p
    emit v
    emit xs
    emit ys
    emit w
    emit b\"raw\"
    emit classify_typed(b\"\")
    emit classify_typed(dyn_empty)
    emit classify_typed(b\"abc\")
    emit classify_typed(b\"other\")
    emit classify_untyped(b\"\")
    emit classify_untyped(dyn_empty)
    emit classify_untyped(b\"xy\")
    emit classify_untyped(b\"z\")
    emit classify_pair(dyn_empty, 0)
    emit classify_pair(dyn_empty, 5)
    emit classify_pair(b\"hi\", 7)
    emit classify_pair(b\"no\", 9)
    emit [shard_int_len(t3_tbl), shard_int_nonzero_count(t3_tbl), shard_int_get_or(t3_tbl, 42, -1), shard_int_get_or(t3_tbl, 99, -1), v2, v3]
    emit (new1, new2, new3)
";

const EXPECTED_PROBE_STDOUT: &str = "\
[]
[[1, 2], [], [3]]
(21, [7, 8, 9])
30
[10, 11, 12]
[4, 5, 6]
Wrap { flag: true, tag: b\"ok\", trit: t1(-1), xs: [[1, 2], [], [3]] }
b\"raw\"
111
111
222
333
444
444
555
666
10
25
37
49
[2, 1, 0, 13, 7, 0]
(true, false, true)
";

const EXPECTED_R01_BYTES: usize = 638;
const EXPECTED_R01_SHA256: &str = "d75f37c0f4409dd3813714a01dc051ea99b9f3df5e12613062eb81d81b84a6f2";

fn shared_stages() -> &'static SharedStages {
    SHARED_STAGES.get_or_init(|| {
        let root = repo_root();
        let work_dir = std::env::temp_dir().join(format!("aodc_sh_backends_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&work_dir);
        std::fs::create_dir_all(&work_dir).unwrap();
        let stage2_bin = work_dir.join("aodc_stage2");
        let stage3_bin = work_dir.join("aodc_stage3");
        let self_src = root.join("self_host/aodc_self.dec");

        let boot = Command::new(aodc_bin())
            .current_dir(&root)
            .args([
                "bootstrap-verify",
                "--source",
                &self_src.to_string_lossy(),
                "--emit-stage2",
                &stage2_bin.to_string_lossy(),
                "--json",
            ])
            .output()
            .expect("spawn bootstrap-verify for shared stages");
        assert!(
            boot.status.success(),
            "shared bootstrap-verify failed: {}",
            String::from_utf8_lossy(&boot.stderr)
        );
        let s3 = Command::new(&stage2_bin)
            .args([&self_src, &stage3_bin])
            .output()
            .expect("stage2 -> stage3");
        assert!(s3.status.success(), "stage2 -> stage3 compile failed");
        assert_eq!(
            std::fs::read(&stage2_bin).unwrap(),
            std::fs::read(&stage3_bin).unwrap(),
            "stage2 and stage3 ELF64 binaries must be byte-identical"
        );
        let probe_src = work_dir.join("probes_all.dec");
        std::fs::write(&probe_src, PROBE_SUITE_SRC).unwrap();
        SharedStages {
            work_dir,
            stage2_bin,
            stage3_bin,
            probe_src,
        }
    })
}

fn run_on_backend(backend: Backend, suite_tag: &str, src: &Path) -> (Vec<u8>, Option<PathBuf>) {
    let stages = shared_stages();
    let stdlib_dir = repo_root().join("stdlib");
    let fuel = "150000000";
    let max_depth = "2048";
    match backend {
        Backend::Vm => {
            let out = Command::new(aodc_bin())
                .args([
                    "run",
                    "--stdlib",
                    &stdlib_dir.to_string_lossy(),
                    "--fuel",
                    fuel,
                    "--max-depth",
                    max_depth,
                    &src.to_string_lossy(),
                ])
                .output()
                .expect("vm run");
            assert!(
                out.status.success(),
                "[{suite_tag} / vm] failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            (out.stdout, None)
        }
        Backend::IrExec => {
            let ir_path = stages.work_dir.join(format!("{suite_tag}_ir.json"));
            let c = Command::new(aodc_bin())
                .args([
                    "compile",
                    "--stdlib",
                    &stdlib_dir.to_string_lossy(),
                    &src.to_string_lossy(),
                    "-o",
                    &ir_path.to_string_lossy(),
                ])
                .output()
                .expect("ir compile");
            assert!(
                c.status.success(),
                "[{suite_tag} / ir_exec] compile failed: {}",
                String::from_utf8_lossy(&c.stderr)
            );
            let out = Command::new(aodc_bin())
                .args([
                    "exec",
                    "--fuel",
                    fuel,
                    "--max-depth",
                    max_depth,
                    &ir_path.to_string_lossy(),
                ])
                .output()
                .expect("ir exec");
            assert!(
                out.status.success(),
                "[{suite_tag} / ir_exec] exec failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            (out.stdout, None)
        }
        Backend::JitO2 => {
            let out = Command::new(aodc_bin())
                .args([
                    "jit",
                    "--stdlib",
                    &stdlib_dir.to_string_lossy(),
                    "-O",
                    "2",
                    "--fuel",
                    fuel,
                    "--max-depth",
                    max_depth,
                    &src.to_string_lossy(),
                ])
                .output()
                .expect("jit -O2");
            assert!(
                out.status.success(),
                "[{suite_tag} / jit_o2] failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            (out.stdout, None)
        }
        Backend::AotO2 => {
            let elf = stages.work_dir.join(format!("{suite_tag}_aot.elf"));
            let c = Command::new(aodc_bin())
                .args([
                    "build",
                    "--stdlib",
                    &stdlib_dir.to_string_lossy(),
                    "-O",
                    "2",
                    &src.to_string_lossy(),
                    "-o",
                    &elf.to_string_lossy(),
                ])
                .output()
                .expect("aot build");
            assert!(
                c.status.success(),
                "[{suite_tag} / aot_o2] build failed: {}",
                String::from_utf8_lossy(&c.stderr)
            );
            let out = Command::new(&elf)
                .args(["--fuel", fuel, "--max-depth", max_depth])
                .output()
                .expect("aot run");
            assert!(
                out.status.success(),
                "[{suite_tag} / aot_o2] run failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            (out.stdout, Some(elf))
        }
        Backend::Stage2 | Backend::Stage3 => {
            let compiler = match backend {
                Backend::Stage2 => &stages.stage2_bin,
                Backend::Stage3 => &stages.stage3_bin,
                _ => unreachable!(),
            };
            let elf = stages.work_dir.join(format!("{suite_tag}_{}.elf", backend.tag()));
            let c = Command::new(compiler)
                .args([src, &elf, &stdlib_dir])
                .output()
                .expect("stage2/3 compile");
            assert!(
                c.status.success(),
                "[{suite_tag} / {}] compile failed: {}",
                backend.tag(),
                String::from_utf8_lossy(&c.stderr)
            );
            let out = Command::new(&elf).output().expect("stage2/3 elf run");
            assert!(
                out.status.success(),
                "[{suite_tag} / {}] elf run failed: {}",
                backend.tag(),
                String::from_utf8_lossy(&out.stderr)
            );
            (out.stdout, Some(elf))
        }
    }
}

fn check_probe_backend(backend: Backend) {
    let stages = shared_stages();
    let (stdout, _elf) = run_on_backend(backend, "probes", &stages.probe_src);
    assert_eq!(
        String::from_utf8_lossy(&stdout),
        EXPECTED_PROBE_STDOUT,
        "[probes / {}] stdout mismatch",
        backend.tag()
    );
}

fn resolve_r01_witness_work_src(tag: &str) -> Option<PathBuf> {
    let net_root = std::env::var_os("AOD_NET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root().parent().unwrap().join("aod-net"));
    let witness_src = net_root.join("tests/fixtures/SADAR_Chain_Witness.dec");
    let unified_src = net_root.join("kernel/unified.dec");
    if !witness_src.is_file() || !unified_src.is_file() {
        return None;
    }
    let stages = shared_stages();
    let dir = stages.work_dir.join(format!("r01_{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dst_witness = dir.join("SADAR_Chain_Witness.dec");
    std::fs::copy(&witness_src, &dst_witness).unwrap();
    std::fs::copy(&unified_src, dir.join("unified.dec")).unwrap();
    Some(dst_witness)
}

fn check_r01_witness_backend(backend: Backend) {
    let Some(src) = resolve_r01_witness_work_src(backend.tag()) else {
        eprintln!(
            "[r01_638b / {}] skipped: sibling aod-net fixture not present (set AOD_NET_DIR to enable)",
            backend.tag()
        );
        return;
    };
    let (stdout, elf) = run_on_backend(backend, "r01_638b", &src);
    let sha = Sha256::digest_hex(&stdout);
    assert_eq!(
        stdout.len(),
        EXPECTED_R01_BYTES,
        "[r01_638b / {}] byte length mismatch (sha256={sha})",
        backend.tag()
    );
    assert_eq!(
        sha,
        EXPECTED_R01_SHA256,
        "[r01_638b / {}] SHA-256 mismatch",
        backend.tag()
    );
    if let (Backend::Stage2, Some(elf_path)) = (backend, elf) {
        let ldd = Command::new("ldd").arg(&elf_path).output().expect("ldd on stage2 R01 elf");
        let combined = format!(
            "{}{}",
            String::from_utf8_lossy(&ldd.stdout),
            String::from_utf8_lossy(&ldd.stderr)
        );
        assert!(
            combined.contains("not a dynamic executable") || combined.contains("statically linked"),
            "[r01_638b / stage2] expected static libc-free ELF64, got: {combined}"
        );
    }
}

#[test]
fn backend_vm_compound_empty_bytes_and_stdlib_probes() {
    check_probe_backend(Backend::Vm);
}

#[test]
fn backend_ir_exec_compound_empty_bytes_and_stdlib_probes() {
    check_probe_backend(Backend::IrExec);
}

#[test]
fn backend_jit_o2_compound_empty_bytes_and_stdlib_probes() {
    check_probe_backend(Backend::JitO2);
}

#[test]
fn backend_aot_o2_compound_empty_bytes_and_stdlib_probes() {
    check_probe_backend(Backend::AotO2);
}

#[test]
fn backend_stage2_compound_empty_bytes_and_stdlib_probes() {
    check_probe_backend(Backend::Stage2);
}

#[test]
fn backend_stage3_compound_empty_bytes_and_stdlib_probes() {
    check_probe_backend(Backend::Stage3);
}

#[test]
fn r01_witness_638b_backend_vm() {
    check_r01_witness_backend(Backend::Vm);
}

#[test]
fn r01_witness_638b_backend_ir_exec() {
    check_r01_witness_backend(Backend::IrExec);
}

#[test]
fn r01_witness_638b_backend_jit_o2() {
    check_r01_witness_backend(Backend::JitO2);
}

#[test]
fn r01_witness_638b_backend_aot_o2() {
    check_r01_witness_backend(Backend::AotO2);
}

#[test]
fn r01_witness_638b_backend_stage2() {
    check_r01_witness_backend(Backend::Stage2);
}

#[test]
fn r01_witness_638b_backend_stage3() {
    check_r01_witness_backend(Backend::Stage3);
}
