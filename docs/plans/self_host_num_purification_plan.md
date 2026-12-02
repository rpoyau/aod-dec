# `aod-dec` Self-Host Bootstrap-Only & `num`-Only 2-to-1 Purification Plan (`S0 -> S3`)

## Architectural Law

1. **Rust in `rpoyau/aod-dec` is strictly for Stage-0 self-hosting bootstrap only** (compiling `self_host/aodc_self.dec` into `stage1`, after which `stage2` compiles `aodc_self.dec` into `stage3` with `SHA256(stage2) == SHA256(stage3)`).
2. **Zero new domain physics, chamber simulation logic, or Markovian stochastic kernels may be added in Rust.** All transparent D.E.C. apparatus setups, spatial simulations, and Markovian stochastics live strictly in pure `.dec`.
3. **Simplified Ternary-on-Binary Core (`num`-only):** Collapse all lower numeric primitives (`int`, `t1`, `trit`, `ratio`, `trit_ratio`, `b8`, `b64`, coercions, and literal suffixes) into **one unified `num` primitive**: an exact ratio `(p, q)` backed by 2-to-1 balanced-ternary words (`00 = 0_D`, `01 = +1`, `10 = -1`, `11 = 0_H`), optimized invisibly by the self-hosted compiler/JIT.

## `num`-Only 2-to-1 Representation & Invariants (Implemented in `self_host/aodc_self.dec`)

- **Uniform 64-bit tagged `num` value (`[63:62]` tag):**
  - `00`: inline 31-trit barrier-free exact integer (`den == 1`, `|v| <= (3^31 - 1)/2 = 308,836,698,141,973`, `0_D = 0`, `+1 = 1`, `-1 = 2`).
  - `01`: inline 31-trit `0_H`-bearing structural word (`11` carry-barrier lane, `0_H = 0x4000_0000_0000_0003`).
  - `10`: heap 16-byte canonical 31-trit reduced ratio `[p31, q31]` (`q > 1`, `gcd(|p|, q) == 1`, `|p|, q <= 308,836,698,141,973`; auto-unboxes to `00` whenever `q == 1`).
  - `11`: heap 24-byte canonical arbitrary-precision multi-limb `BigNum` ratio `[sign, p_mag_ptr, q_mag_ptr]` (`|p| > TRIT31_BIAS || q > TRIT31_BIAS`; auto-unboxes back to `00` or `10` whenever reduced `(p, q)` fits in 31 trits).
- **`0_H` vs `0_D` firewall & 2-to-1 SWAR:**
  - `0_D` (`00`) and `0_H` (`11`) never silently collapse (`0_H != 0_D`, `not structural_eq(0_H, 0_D)`).
  - 7-instruction branchless SWAR negation swaps `01 <-> 10` across all 31 lanes while preserving `00` (`0_D`) and `11` (`0_H`).
  - Arithmetic (`+`, `-`, `*`, `/`, `//`, `%`), ordering (`<`, `<=`, `>`, `>=`, `<=>`), and indexing trap fail-closed on `0_H`; `barrier_add`, `trit_shift`, `trit_lane`, `has_hinge`, and `structural_eq` operate explicitly on `0_H`-bearing words.
  - Integer-domain guards (`xs[i]`, `range_seq`, `//`, `%`) enforce `den == 1 && !has_hinge` across all tags (`00`/`01`/`10`/`11`). `/` is always exact rational division; zero IEEE-754 float ops anywhere.

## Staged Roadmap

| Phase | Status | Scope | Exit Gate |
|---|---|---|---|
| **Phase S0** *(PR `#15`)* | **DONE** | Revert all PR `#15` Rust domain/simulation additions (`aod-core/src/{ternary,wavelet}.rs`, `aod-rt/src/sim.rs`) back to PR `#14`; implement `ChiralPair`, `DuonWaveletPacket`, non-backtracking `Q_4` Markovian walker, and exact 108-trajectory step-4 ensemble strictly in pure `.dec`; add `TK_RETURN` in `self_host/aodc_self.dec`; run `02_selfhost_markov_q4_chamber.dec` directly on `stage2` ELF64; add permanent `rust_stage0_bootstrap_only_no_new_domain_code_guard`. | Zero new Rust lines in `crates/{aod-core,aod-rt,aodc}/src`; `stage2` compiles & executes `02_selfhost_markov_q4_chamber.dec` byte-identically; 6/6 CI green. |
| **Phase S1** | **DONE** | Implement unified `num`-only 2-to-1 trit-backed ratio primitive (`00`/`01`/`10`/`11` tags, 31-trit inline SWAR, `0_H` carry-barrier firewall, 15-helper arbitrary-precision `BigTrit`/`BigNum` spill & auto-unboxing, >31-trit `num` literals/consts), first-class `enum` + `Enum::Variant` pattern matching, and recursive diamond/local multi-file `use` resolution directly inside `self_host/aodc_self.dec` with ZERO edits to `crates/*/src/`. | `SHA256(stage2) == SHA256(stage3)` AND `stage2` compiles & executes `examples/selfhost_num/01..03` + `local::` multi-file test + 14 fail-closed negative controls with zero Rust execution. |
| **Phase S2** | **DONE** | Implement the transparent pure-`num` spatial chamber + passive zero-back-reaction multi-observer engine + Markovian stochastic convergence auditor (`stdlib/num/{q4,wavelet,support,chamber,markov}.dec`) compiled directly by `stage2` ELF64; verify `0`/`1`/`2`/`4`-observer BigTrit state-digest invariance (`Open` & `Reflective` cavities), exact 108-trajectory step-4 identity, step-40 analytical BigTrit mixing contraction, and live 4,800-tick stochastic convergence (`tv = 7/4800`, `0` backtracks) in `examples/selfhost_num/04..05`; document in Manual Chapters 4 & 6. | Live `stage2` ELF64 execution of `examples/selfhost_num/04..05` wired into `self_host_bootstrap.rs` with zero hidden Rust `sim.rs`, zero Rust `src/` edits, and clean `manual-verify` + `aod-lint`. |
| **Phase S3** | **DONE** | Expanded `aod::sys` in `self_host/aodc_self.dec` (file/stdout/stdin I/O, `num_to_bytes`, native x86-64 FIPS 180-4 `sha256_hex`, `exec_capture`/`exec_status`, and `aod-net` `/net/*` + `AF_UNIX` stream I/O); ported all toolchain binaries (`aod_fmt`, `aod_audit`, `aod_docgen`, `aod_manual_data`, `aod_manual_verify`, `aod_net_daemon`, `aod_audit_pdf`, `test_sys_primitives`) into pure `num`-only `.dec` under `tools/selfhost/`; retired `crates/{aod-core,aod-rt,aod-llvm,aodc}` (~75.6k lines of Rust) into the minimal frozen `#![forbid(unsafe_code)]`, zero-dependency `stage0_bootstrap/` crate. | `stage0_bootstrap -> stage1 -> stage2 == stage3` (bit-identical SHA-256); entire toolchain & simulation suite runs on static libc-free `stage2` ELF64; Rust exists exclusively in `stage0_bootstrap/`. |
