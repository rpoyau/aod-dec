#import "/bindings/aod/aod_schema.typ": *

= Verification Contract, Audit Pipeline, and Declared Limits <sec:validation>

#aod-paragraph("Setup.")
Every artifact across #secref("sec:quickstart"), #secref("sec:types"), #secref("sec:firewalls"),
#secref("sec:stdlib"), #secref("sec:apparatus"), #secref("sec:llvm-learner"), #secref("sec:api-reference"),
and #secref("sec:selfhost-num-api") is verified by an automated, zero-dependency self-hosted toolchain.
Rust exists exclusively inside the frozen, `#![forbid(unsafe_code)]`, `std`-only `stage0_bootstrap/`
crate whose sole purpose is compiling `self_host/aodc_self.dec` to `stage1`. From `stage2 == stage3`
onward, the compiler, all eight pure-`num` standard library modules (`stdlib/num/`), transparent chamber and
Markovian stochastic engines, scale-invariant cluster SADAR + heavy-metal FRG (`RC-047..RC-052`), `aod-net` stream daemon,
all twelve Manual fixtures (`manual_examples/01..12`), and every verification/audit binary under
`tools/selfhost/` compile directly to standalone static libc-free Linux x86-64 ELF64 executables and execute
without Rust under `.github/workflows/ci.yml`.

#figure(
  kind: table,
  caption: [Self-hosted verification matrix separating offline `stage2` checks from CI Typst PDF and strict linter jobs.],
  block(width: 100%)[
    #set text(size: 8.2pt)
    #set par(justify: false)
    #table(
      columns: (30%, 13%, 57%),
      align: (left, left, left),
      toprule,
      [*Gate*], [*Env.*], [*Enforced Invariants*],
      midrule,
      [`stage0_bootstrap` (`stage1 -> stage2 == stage3`)], [Offline + CI], [Minimal frozen `#![forbid(unsafe_code)]` zero-dependency Rust bootstrap crate (no LLVM, no `crates/`, no domain physics) emits `stage1`, proves `SHA256(stage2) == SHA256(stage3)`, and verifies static libc-free ELF64 isolation via `ldd`.],
      [`aod_fmt check` (`tools/selfhost/aod_fmt.dec`)], [Offline + CI], [Self-hosted `stage2` canonical formatter checks idempotent formatting across all `42` active `.dec` files (`self_host/aodc_self.dec`, `stdlib/num/*.dec`, `examples/selfhost_num/*.dec`, `manual_examples/**/*.dec`, and `tools/selfhost/*.dec`).],
      [`aod_audit` (`strict_num` & `pure_math`)], [Offline + CI], [Self-hosted 6-hook lexical auditor enforces zero non-`num` primitive tokens (`bool`/`true`/`false`/`bytes`/`str`/`b"`/`trit`/`t1`/`trit_ratio`/`int`/`ratio`/`b8`/`b64`/`addr8`/`float`/`00_8`) across all `42` active `.dec` files (including `self_host/aodc_self.dec`) and enforces `pure_math` (`0` `aod::sys` / `0` `text`) across all `6` math stdlib modules.],
      [`aod_docgen check` (`aod_docgen.dec`)], [Offline + CI], [Self-hosted pure-`num` API extractor verifies zero drift for `08_selfhost_num_api.typ` and generates the SHA-256-attested symbol table of `stdlib/num/cluster_sadar.dec` in #secref("sec:api-reference").],
      [`aod_manual_data check` (`aod_manual_data.dec`)], [Offline + CI], [Self-hosted pure-`num` engine executes live opposing `3:3:6` chambers with committed-edge passivity (`trace_on == trace_off`), live $Q_4$ Markov convergence, and live `RC-047..RC-052` cluster SADAR / heavy-metal FRG calculations against `selfhost_num_witnesses.json`.],
      [`aod_manual_verify` (`aod_manual_verify.dec`)], [Offline + CI], [Self-hosted verifier compiles and runs all `6` `examples/selfhost_num/01..06` witnesses AND all `12` migrated pure-`num` `manual_examples/01..12` fixtures via `stage2`, confirms all `17` core + `7` repository `nc01..nc07` + `13` `cluster_sadar` negative controls (`37` total) fail closed, checks zero rasters across all `10` Manual `.typ` files, and hashes `selfhost_num_witnesses.json`.],
      [`aod_net_daemon` + `test_sys_primitives`], [Offline + CI], [Self-hosted `aod::sys` stream and syscall verification: FIPS 180-4 NIST SHA-256 vectors, all 4 tagged `num` formats, `exec_capture`/`exec_status`, `/net/bus` stdio protocol, and live `AF_UNIX` client-server line and framed streaming.],
      [`aod_audit_pdf` (`aod_audit_pdf.dec`)], [Offline + CI], [Self-hosted deterministic double-build SHA-256 matcher and zero-raster PDF auditor rejecting `/Subtype /Image`, truncated PDFs, and digest drift; paired in CI with `pdfimages -list` == `0`.],
      [`cargo test --workspace --offline`], [Offline + CI], [Debug and release builds (`-D warnings`) enforcing the permanent Phase S3 Rust-in-`stage0_bootstrap`-only guard (`crates/` retired, zero `.rs` outside `stage0_bootstrap/`, zero `unsafe`, zero external deps, zero floats, zero Python files).],
      [`aod-lint check --strict`], [CI], [External `rpoyau/aod-lint` AST verification across every `.typ` chapter and figure under `docs/manual/`.],
      bottomrule,
    )
  ],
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
1. *No Universal Seconds-Per-Bip Constant or Unbound Residual:* native AOD cadence ratios stay dimensionless exact rationals;
   all SI frequencies, post-freeze Higgs energy maps, and external maser/optical/decay comparators remain permanently quarantined
   behind `Q_ext` (`R01`/`R02`, #aod-cite("banerjee-yb-2003, moscatelli-pb-1982, kondev-nds-2025, basunia-nds-2014")), with Tritium held behind
   `HOLD_PRIMARY_SOURCE_TRANSCRIPTION`, spin-multiplet maps behind `HOLD_UNCALIBRATED_Q4_SPIN_MULTIPLET_MAP`, and heavy-metal
   observations behind `HOLD_MATTER_I_FULL_NUCLEAR_CHAIN_WITNESS`, `HOLD_MATTER_I_EXTERNAL_CLOCK_TRANSCRIPTION`,
   `HOLD_UNFOLDED_CORE_SHELL_MASS_OCTAVE`, and `QEXT_OBS_RECORDED_RESIDUAL_UNCOMPUTED`.
2. *No Unauthenticated Physical Inference:* sandbox chamber models carry `DECLARED_SANDBOX_DEC_MODEL_NOT_S3_AUTHENTICATED`,
   and compiler execution policies carry `COMPILER_EXECUTION_POLICY_NOT_PHYSICAL_AOD_LAW`.
3. *Explicit Upstream Provenance Preservation:* `S0@98ddfa0`, `S1b@cea71a7`, `S2@3122c94`, `S4@e013401`,
   `P8@ec9568b`, `P9@dad6b8b`, `P10@812d012`, `P11@793df4a`, `P12@c76eb5d`, `P13@ea4cca4`, `P14@62b1bbf`,
   `P15@942104c`, and `P16@3a00ddf` (`RC-047..RC-052`) are recorded append-only in `SOURCE_BINDING.json`,
   preserving `UNRESOLVED_PROVENANCE_QUARANTINED` on `RC-020` and `PRESERVED_SEPARATE_IN_RC040` on Solar O0 benchmarks.
4. *No Fabricated Local PDF Claims:* offline Rust integration tests validate `aod_audit_pdf` against synthetic
   valid and hostile PDF byte streams; full Typst Manual PDF determinism and `pdfimages` zero-raster checks are
   gated directly in CI whenever `typst` executes.
5. *Rust Strictly Stage-0 Self-Host Bootstrap Only:* retired legacy Rust crates remain absent; Rust exists
   exclusively inside frozen `stage0_bootstrap/` (`#![forbid(unsafe_code)]`, zero external deps), while all
   eight `stdlib/num/*.dec` modules, six `examples/selfhost_num/`, twelve `manual_examples/01..12`, and eight
   `tools/selfhost/*.dec` binaries compile and execute natively via self-hosted `stage2` ELF64.
