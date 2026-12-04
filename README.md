# `rpoyau/aod-dec` — Self-Hosted Pure-`num` 2-to-1 Balanced-Ternary Dec Compiler & Transparent Simulation Suite

> **Experimental Reference Engine & Scope Disclosure (`P0-2`):**
> `rpoyau/aod-dec` is an **experimental downstream reference compiler and transparent D.E.C. simulation suite**
> for Alpha-Omega Dynamics ($\mathrm{A}\Omega\mathrm{D}$) and Declared Edge Computation (D.E.C.), maintained
> independently until promoted by upstream $\mathrm{A}\Omega\mathrm{D}$ integration review. Every chamber
> simulation record carries the explicit status tag:
>
> `model_status: "DECLARED_SANDBOX_DEC_MODEL_NOT_S3_AUTHENTICATED"`
>
> All apparatus setups, spatial simulations, passive zero-back-reaction observers, Markovian stochastic kernels,
> and `RC-047..RC-052` cluster SADAR / heavy-metal FRG engines live transparently in pure `num`-only `.dec`
> (`stdlib/num/`, `examples/selfhost_num/`, `manual_examples/`, `tools/selfhost/`) and compile directly to
> standalone static libc-free Linux x86-64 ELF64 executables via the self-hosted `stage2` compiler with **zero**
> edits to upstream `rpoyau/aod`.

## Foundational Surface Law — Dec ONLY Has `num`

1. **Rust Exists Exclusively in `stage0_bootstrap/` (`#![forbid(unsafe_code)]`, Zero External Deps, Zero LLVM):**
   - Legacy `crates/{aod-core,aod-rt,aod-llvm,aodc}` (~75.6k lines of Rust) are retired.
   - `stage0_bootstrap/` (~1.9k lines of `std`-only Rust) has **one sole job**: evaluate `self_host/aodc_self.dec`
     to emit `stage1`, after which `stage1 -> stage2 -> stage3` natively proves `SHA256(stage2) == SHA256(stage3)`.
   - Zero domain physics, zero chamber simulations, zero Markovian kernels, zero `unsafe`, zero floats, and zero
     Python exist in Rust or anywhere else in the bootstrap layer (enforced permanently by
     `phase_s3_rust_stage0_bootstrap_only_guard`).
2. **Sole Scalar Primitive `num` (`self_host/aodc_self.dec`):**
   - Dec exposes **one sole scalar primitive `num`** structured exclusively via `[T]`, `struct`, and `enum`,
     eliminating `bool`, `true`, `false`, `bytes`, `str`, `b"..."`, `trit`, `t1`, `trit_ratio`, `int`, `ratio`,
     `b8`, `b64`, `addr8`, and `float` across 100% of active `.dec` sources (including `self_host/aodc_self.dec`).
   - Indicator predicates (`==`, `!=`, `<`, `<=`, `>`, `>=`, `has_hinge`, `structural_eq`) return strict `{0, 1}`
     `num` values, and `and`, `or`, `not`, `select`, `where`, and `assert` enforce `cond in {0, 1}` fail-closed.
   - Four uniform 64-bit tagged representations managed invisibly by the compiler:
     - `00`: inline 31-trit barrier-free exact integer (`den == 1`, `|v| <= 308,836,698,141,973`, auto-unboxed).
     - `01`: inline 31-trit `0_H`-bearing structural word (`0_H != 0_D`, fail-closed arithmetic/ordering/indexing trap).
     - `10`: heap 16-byte canonical 31-trit reduced ratio `[p31, q31]` (`q > 1`, `gcd(|p|, q) == 1`).
     - `11`: heap 24-byte canonical arbitrary-precision multi-limb `BigNum` ratio `[sign, p_mag, q_mag]` with automatic unboxing.
   - Double-quoted literals `"..."` lex directly to `[num]`; all host OS octet, ELF64, subprocess, and `AF_UNIX`
     encoding/decoding lives strictly inside `aod::sys` (`cli_args`, `read_file`, `write_file`, `write_stdout`,
     `read_stdin`, `write_executable_elf`, `num_to_text`, `sha256_hex`, `exec_capture`, `exec_status`,
     `u16_le_nums`..`i64_le_nums`, `arena_mark`, `arena_used`, `arena_reset`).

## Quickstart (Zero LLVM, 100% Offline)

```bash
# 1. Run frozen Stage-0 fixed-point bootstrap + ALL 8 self-hosted tools + architectural guards (debug & release)
RUSTFLAGS="-D warnings" cargo test --workspace --offline
RUSTFLAGS="-D warnings" cargo test --release --workspace --offline

# 2. Emit the standalone static libc-free self-hosted `stage2` ELF64 compiler
cargo run --release -p stage0_bootstrap -- bootstrap-verify --emit-stage2 /tmp/aodc_stage2 --json

# 3. Compile and run any pure-`num` Dec program or self-hosted tool directly via `stage2` (ZERO Rust!)
/tmp/aodc_stage2 examples/selfhost_num/04_transparent_chamber_and_observers.dec /tmp/chamber_witness
/tmp/chamber_witness

/tmp/aodc_stage2 manual_examples/12_cluster_sadar_packets_shells.dec /tmp/cluster_sadar_witness
/tmp/cluster_sadar_witness

# 4. Compile & run self-hosted toolchain binaries directly via `stage2`
for t in aod_fmt aod_audit aod_docgen aod_manual_data aod_manual_verify aod_net_daemon aod_audit_pdf; do
  /tmp/aodc_stage2 "tools/selfhost/${t}.dec" "/tmp/${t}"
done
/tmp/aod_fmt check self_host/aodc_self.dec stdlib/num/*.dec examples/selfhost_num/*.dec manual_examples/*.dec manual_examples/negative_controls/*.dec tools/selfhost/*.dec
/tmp/aod_audit self_host/aodc_self.dec strict_num
/tmp/aod_docgen check docs/manual/chapters/08_selfhost_num_api.typ stdlib/num/{q4,wavelet,support,chamber,markov,text,net}.dec
/tmp/aod_manual_data check docs/manual/data/selfhost_num_witnesses.json
/tmp/aod_manual_verify /tmp/aodc_stage2 /tmp/manual_work

# 5. Double-build deterministic Typst Manual PDF & audit with self-hosted `aod_audit_pdf`
SOURCE_DATE_EPOCH=0 typst compile --root . --creation-timestamp 0 docs/manual/main.typ /tmp/manual-1.pdf
SOURCE_DATE_EPOCH=0 typst compile --root . --creation-timestamp 0 docs/manual/main.typ /tmp/manual-2.pdf
/tmp/aod_audit_pdf /tmp/manual-1.pdf /tmp/manual-2.pdf
```

## Repository Map

- **`stage0_bootstrap/`:** Minimal frozen `#![forbid(unsafe_code)]`, zero-dependency `std`-only Rust Stage-0 bootstrap evaluator + integration test suite (`tests/self_host_toolchain.rs`).
- **`self_host/aodc_self.dec`:** Self-hosting pure-`num` Dec compiler emitting standalone static libc-free Linux x86-64 ELF64 binaries (`SHA256(stage1) == SHA256(stage2) == SHA256(stage3)`).
- **`stdlib/num/`:** Eight pure `num`-only standard library modules (`q4.dec`, `wavelet.dec`, `support.dec`, `chamber.dec`, `markov.dec`, `text.dec`, `net.dec`, `cluster_sadar.dec`), with the six math modules verified under `aod_audit ... pure_math`.
- **`examples/selfhost_num/` & `manual_examples/`:** Six S1–S4 standalone witnesses (`01..06`), twelve AOD Manual fixtures (`01..12`), and seven repository negative controls (`nc01..nc07`).
- **`tools/selfhost/`:** Eight self-hosted pure-`num` toolchain & verification binaries compiled by `stage2`:
  `test_sys_primitives.dec`, `aod_fmt.dec`, `aod_audit.dec`, `aod_docgen.dec`, `aod_manual_data.dec`, `aod_manual_verify.dec`, `aod_net_daemon.dec`, and `aod_audit_pdf.dec`.
- **`docs/manual/`:** M4-aligned Typst reference manual verified for deterministic double-build PDF parity, zero embedded rasters (`aod_audit_pdf` + `pdfimages`), and 100% strict `rpoyau/aod-lint` compliance (`[11111111]`).

## Provenance & Upstream Bindings

All upstream AOD commit/tree hashes, equation numbers (`S0@98ddfa0` resolved against vendored read-only `bindings/aod/main_registry.json` from `S1b@cea71a7`), `S2@3122c94`, `S4@e013401`, `P8@ec9568b` through `P16@3a00ddf`, verbatim historical v1 `v40.01r10` provenance, and the 10 frozen `tests/fixtures/v1_examples/` SHA-256 hashes are preserved byte-for-byte in [`SOURCE_BINDING.json`](SOURCE_BINDING.json).
