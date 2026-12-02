#import "/bindings/aod/aod_schema.typ": *

= Verification Contract, Audit Pipeline, and Declared Limits <sec:validation>

#aod-paragraph("Setup.")
Every artifact across #secref("sec:quickstart"), #secref("sec:types"), #secref("sec:firewalls"),
#secref("sec:stdlib"), #secref("sec:apparatus"), #secref("sec:llvm-learner"), #secref("sec:api-reference"),
and #secref("sec:selfhost-num-api") is verified by an automated, zero-dependency self-hosted toolchain.
Rust exists exclusively inside the frozen, `#![forbid(unsafe_code)]`, `std`-only `stage0_bootstrap/`
crate whose sole purpose is compiling `self_host/aodc_self.dec` to `stage1`. From `stage2 == stage3`
onward, the compiler, pure-`num` standard library (`stdlib/num/`), transparent chamber and Markovian
stochastic engines, `aod-net` stream daemon, and every verification/audit binary under `tools/selfhost/`
compile directly to standalone static libc-free Linux x86-64 ELF64 executables and execute without Rust
under `.github/workflows/ci.yml`.

#figure(
  kind: table,
  caption: [Phase S3 verification matrix separating offline self-hosted checks from CI Typst PDF and strict linter jobs.],
  table(
    columns: (auto, auto, 1fr),
    align: (left, left, left),
    toprule,
    [*Gate*], [*Environment*], [*Enforced Invariants*],
    midrule,
    [`stage0_bootstrap` (`stage1 -> stage2 == stage3`)], [Offline + CI], [Minimal frozen `#![forbid(unsafe_code)]` zero-dependency Rust bootstrap crate (no LLVM, no `crates/`, no domain physics) emits `stage1`, proves `SHA256(stage2) == SHA256(stage3)`, and verifies static libc-free ELF64 isolation via `ldd`.],
    [`aod_fmt check` (`tools/selfhost/aod_fmt.dec`)], [Offline + CI], [Self-hosted `stage2` canonical formatter checks idempotent formatting across all pure-`num` modules under `stdlib/num/`, `examples/selfhost_num/`, and `tools/selfhost/`.],
    [`aod_audit ... strict_num` (`tools/selfhost/aod_audit.dec`)], [Offline + CI], [Self-hosted 6-hook D.E.C. + FIPS 180-4 SHA-256 auditor enforces zero lower numeric primitives (`trit`/`t1`/`trit_ratio`/`int`/`ratio`/`b8`/`b64`/`float`) across all pure-`num` files and audits `self_host/aodc_self.dec`.],
    [`aod_docgen check` (`tools/selfhost/aod_docgen.dec`)], [Offline + CI], [Self-hosted pure-`num` API extractor verifies zero drift between all 7 `stdlib/num/*.dec` modules (including `net.dec`) and `docs/manual/chapters/08_selfhost_num_api.typ`.],
    [`aod_manual_data check` (`tools/selfhost/aod_manual_data.dec`)], [Offline + CI], [Self-hosted pure-`num` simulator runs live opposing `3:3:6` chambers (`Open` 24t + `Reflective` 48t, `0`/`4` passive observers) and live 108-path / 4,800-tick $Q_4$ Markov convergence, verifying byte-for-byte parity with `docs/manual/data/selfhost_num_witnesses.json`.],
    [`aod_manual_verify` (`tools/selfhost/aod_manual_verify.dec`)], [Offline + CI], [Self-hosted verifier compiles and runs all 6 pure-`num` witnesses (`examples/selfhost_num/01..06`, including 1M-iteration TCO, 10-param arity, and arena reclamation) via `stage2`, confirms all 14 fail-closed negative controls exit nonzero, checks zero rasters across Manual `.typ` chapters, and hashes `selfhost_num_witnesses.json`.],
    [`aod_net_daemon` + `test_sys_primitives`], [Offline + CI], [Self-hosted `aod::sys` stream & syscall verification: FIPS 180-4 NIST SHA-256 vectors, all 4 tagged `num` formats, `exec_capture`/`exec_status`, `/net/bus` stdio protocol, and live `AF_UNIX` client-server line and framed streaming.],
    [`aod_audit_pdf` (`tools/selfhost/aod_audit_pdf.dec`)], [Offline + CI], [Self-hosted deterministic double-build SHA-256 matcher and zero-raster PDF auditor rejecting `/Subtype /Image`, truncated PDFs, and digest drift; paired in CI with `pdfimages -list` == `0`.],
    [`cargo test --workspace --offline`], [Offline + CI], [Debug and release builds (`-D warnings`) enforcing the permanent Phase S3 Rust-in-`stage0_bootstrap`-only guard (`crates/` retired, zero `.rs` outside `stage0_bootstrap/`, zero `unsafe`, zero external deps, zero floats, zero Python files).],
    [`aod-lint check --strict`], [CI], [External `rpoyau/aod-lint` AST verification across every `.typ` chapter and figure under `docs/manual/`.],
    bottomrule,
  ),
)<tab:verification-matrix>

#aod-paragraph("Derivation.")
Running `cargo test --release --workspace --offline` invokes the frozen `stage0_bootstrap` crate exclusively
to produce `stage1` from `self_host/aodc_self.dec`, runs `stage1 -> stage2 -> stage3` natively on Linux x86-64
to prove `SHA256(stage2) == SHA256(stage3)`, compiles all eight pure-`num` self-hosted tools under
`tools/selfhost/` directly via `stage2` into static libc-free ELF64 executables, and executes every
verification, formatting, auditing, documentation, simulation, `aod-net` streaming, and synthetic hostile-PDF
gate natively without Rust runtime involvement. In `.github/workflows/ci.yml`, the Typst job installs
SHA-256-verified Typst `0.15.1` (`a6d077d0a95eed5a2eba715b2dae06be954f624ccbf85758a03f389ded33118c`),
`fonts-lmodern`, and `fonts-dejavu-core` (with zero LLVM dependency anywhere in CI), performs double-build
deterministic PDF compilation (`--root . --creation-timestamp 0` with `SOURCE_DATE_EPOCH=0`), and runs the
self-hosted `aod_audit_pdf` static ELF64 alongside `pdfimages -list` against the compiled Manual PDFs.

#aod-paragraph("Falsification and Declared Limits.")
Five explicit limits remain permanently enforced and auditable (#tabref("tab:verification-matrix")):
1. *No Universal Seconds-Per-Bip Constant:* native AOD cadence ratios stay dimensionless exact rationals;
   all SI frequencies, post-freeze Higgs energy maps, and rounding displays remain quarantined behind
   `quarantine Q_ext` (`R01`/`R02`).
2. *No Unauthenticated Physical Inference:* sandbox chamber models carry `DECLARED_SANDBOX_DEC_MODEL_NOT_S3_AUTHENTICATED`,
   and compiler execution policies carry `COMPILER_EXECUTION_POLICY_NOT_PHYSICAL_AOD_LAW`.
3. *Explicit Draft S2/S4 Provenance and Quarantine Preservation:* `S2@3122c94` (#aod-cite("aod-s2-candidate"))
   is tracked explicitly as `DRAFT_CANDIDATE_UNDER_S2_REVIEW` (upstream PR `#51`), `S4@e013401`
   (#aod-cite("aod-s4-candidate")) is tracked explicitly as `DRAFT_CANDIDATE_UNDER_S4_REVIEW` (upstream PR `#53`),
   and `RC-020` permanently preserves `UNRESOLVED_PROVENANCE_QUARANTINED` orthogonal to `status: "PASS"`.
4. *No Fabricated Local PDF Claims:* offline Rust integration tests validate `aod_audit_pdf` against synthetic
   valid and hostile PDF byte streams; full Typst Manual PDF determinism and `pdfimages` zero-raster checks are
   gated directly in CI whenever `typst` executes.
5. *Rust Strictly Stage-0 Self-Host Bootstrap Only:* non-bootstrap Rust crates (`crates/{aod-core,aod-rt,aod-llvm,aodc}`)
   are retired; Rust exists exclusively inside `stage0_bootstrap/` (`#![forbid(unsafe_code)]`, zero external deps),
   while all pure-`num` libraries (`stdlib/num/`), witnesses (`examples/selfhost_num/`), and toolchain binaries
   (`tools/selfhost/`) compile and run natively via self-hosted `stage2` ELF64, enforced permanently by
   `phase_s3_rust_stage0_bootstrap_only_guard`.
