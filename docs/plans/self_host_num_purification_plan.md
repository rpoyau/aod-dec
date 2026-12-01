# `aod-dec` Self-Host Bootstrap-Only & `num`-Only 2-to-1 Purification Plan (`S0 -> S3`)

## Architectural Law

1. **Rust in `rpoyau/aod-dec` is strictly for Stage-0 self-hosting bootstrap only** (compiling `self_host/aodc_self.dec` into `stage1`, after which `stage2` compiles `aodc_self.dec` into `stage3` with `SHA256(stage2) == SHA256(stage3)`).
2. **Zero new domain physics, chamber simulation logic, or Markovian stochastic kernels may be added in Rust.** All transparent D.E.C. apparatus setups, spatial simulations, and Markovian stochastics live strictly in pure `.dec`.
3. **Simplified Ternary-on-Binary Core (`num`-only):** Collapse all lower numeric primitives (`int`, `t1`, `trit`, `ratio`, `trit_ratio`, `b8`, `b64`, coercions, and literal suffixes) into **one unified `num` primitive**: an exact ratio `(p, q)` backed by 2-to-1 balanced-ternary words (`00 = 0_D`, `01 = +1`, `10 = -1`, `11 = 0_H`), optimized invisibly by the self-hosted compiler/JIT.

## `num`-Only 2-to-1 Representation & Invariants

- **2-bit-per-trit word (`64-bit` inline + spill tag `[63:62]`):**
  - `00`: inline 31-trit barrier-free word (`±(3^31 - 1)/2 ≈ ±3.08 × 10^14 < 2^49`).
  - `01`: inline 31-trit word containing `0_H` (`11`) structural hinge / carry-barrier lanes.
  - `11`: heap-spilled arbitrary-precision multi-limb `BigTrit` word.
- **Unified `num` (`16 bytes` = two x86-64 registers `rax:rdx` = `(p, q)`):**
  - Exact reduced rational (`q > 0`, `gcd(|p|, q) == 1`); integers are `q == 1`.
  - **Static `den == 1` unboxing:** Compile-time analysis collapses integer-only loops to a single register with zero GCD/cross-multiply.
  - **Dynamic fast-path:** 2-instruction check (`q == 1 && tag == 0`) stays on the inline integer path; fractional ratios use inline 31-trit cross-multiply (fitting in 128-bit before reduction) and division-free balanced-ternary Stein GCD (`>> 2` = divide by 3), auto-spilling to multi-limb `BigTrit`.
  - **`0_H` vs `0_D` firewall:** `0_D = (00, 01)`, `+1 = (01, 01)`, `-1 = (10, 01)`, `0_H = (11, 01)`. Denominator `0_H` or `0_D` fails closed; SWAR negation flips `01 <-> 10` while preserving `00` and `11`; `has_hinge`, `structural_eq`, and `barrier_add` preserve `0_H` lanes.
  - **Integer-domain guards:** Indexing `xs[i]`, `range_seq`, `//`, `%`, and `aod::sys` octet packing require `den == 1 && no_hinge`. `/` is always exact rational division; zero IEEE-754 float ops anywhere.

## Staged Roadmap

| Phase | Scope | Exit Gate |
|---|---|---|
| **Phase S0** *(PR `#15`)* | Revert all PR `#15` Rust domain/simulation additions (`aod-core/src/{ternary,wavelet}.rs`, `aod-rt/src/sim.rs`) back to PR `#14`; implement `ChiralPair`, `DuonWaveletPacket`, non-backtracking `Q_4` Markovian walker, and exact 108-trajectory step-4 ensemble strictly in pure `.dec`; add `TK_RETURN` in `self_host/aodc_self.dec`; run `02_selfhost_markov_q4_chamber.dec` directly on `stage2` ELF64; add permanent `rust_stage0_bootstrap_only_no_new_domain_code_guard`. | Zero new Rust lines in `crates/{aod-core,aod-rt,aodc}/src`; `stage2` compiles & executes `02_selfhost_markov_q4_chamber.dec` byte-identically; all CI gates green. |
| **Phase S1** | Implement unified `num`-only 2-to-1 trit-backed ratio primitive (`31`-trit inline SWAR + `0_H` tag + `BigTrit` spill + `den == 1` specialization + Stein GCD), `enum`, and multi-file `use` directly inside `self_host/aodc_self.dec`. | `SHA256(stage2) == SHA256(stage3)` AND `stage2` compiles & executes `stdlib/aod/*.dec` + `examples/fractal_shells/*.dec` with zero Rust execution. |
| **Phase S2** | Implement the transparent pure-`.dec` spatial chamber + Markovian stochastic engine (`stdlib/aod/{q4,support,chamber,markov}.dec`) with passive zero-back-reaction observers and empirical-vs-exact $\delta_3$ Markov convergence audits compiled by `stage2`; bind verbatim `.dec` setups + witness tables into the Manual. | Live `stage2` ELF64 simulation backs Manual witness CSV/JSON tables with zero hidden Rust `sim.rs`. |
| **Phase S3** | Port remaining Rust tools (`dec_audit`, `manual_data`, `manual_verify`, `fmt`, `docgen`) into pure `.dec` compiled by `stage2`; mount `aod-net` stream I/O under `aod::sys`; remove `sim.rs`, domain kernels, `v1_compat.rs`, `migrate.rs`, and LLVM backend, leaving only a minimal frozen `stage0_bootstrap/` Rust crate. | Entire toolchain & simulation suite executes on self-hosted `stage2`; Rust exists exclusively in `stage0_bootstrap/`. |
