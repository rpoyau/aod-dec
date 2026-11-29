#import "/bindings/aod/aod_schema.typ": *
#import "/docs/manual/figures/fig_architecture_firewalls.typ": fig-architecture-firewalls

= Quickstart and System Architecture <sec:quickstart>

#aod-paragraph("Setup.")
The `rpoyau/aod-dec` workspace provides a `std`-only four-crate Rust compiler, runtime, and fixed-point
self-hosting toolchain for the pure balanced-ternary Dec programming language, bound read-only to Alpha-Omega
Dynamics (AOD) canonical release `v41.02` (#mainsection("main:sec:introduction"), #mainsection("main:sec:afc-basis"),
#aod-cite("aod-main-v41, afc-foundation")). Its design enforces four non-negotiable engineering boundaries:
zero external `crates.io` dependencies, zero binary hardware numeric primitives (`int`, `b8`, `b64`, fixed
widths, or IEEE-754 floats) exposed in Dec proper, `#![forbid(unsafe_code)]` on `aod-core` and `aodc`, and
strict confinement of `unsafe` blocks to the five C ABI, LLVM 18 FFI, and hardware-probe interface files.

#figure(
  kind: table,
  caption: [Four-crate acyclic workspace layout and safety boundaries of `rpoyau/aod-dec`.],
  table(
    columns: (auto, auto, 1fr),
    align: (left, left, left),
    toprule,
    [*Crate*], [*Safety Policy*], [*Declared Role*],
    midrule,
    [`aod-core`], [`#![forbid(unsafe_code)]`], [2-bit balanced-ternary `BigTrit`/`TritInt`, Division-Free Ternary Stein GCD `TritRatio` (plus internal exact `Ratio` for frozen v1 replay and S2/S4 tables), quarantined `QExtRatio`, checked `T1`/`Q4`/`Addr8`, FIPS 180-4 SHA-256, strict float-free JSON, M3 wavelets, Manual ledger primitives, S2/S4 exact operations, and `aod.s4.rust.report.v1` builder.],
    [`aod-rt`], [`unsafe` only in `abi.rs`], [Shared deterministic sandbox chamber with optional parallel read-only observer execution (`aod_rt_sim_run_ex`), Trit-Boxed `0xD000...` spill arena with entry cap, copy-on-write container and `seq_buf` helpers, `aod::sys` ELF64 bootstrap I/O and target octet serializers, and panic-safe C ABI (`libaod_rt.a`).],
    [`aod-llvm`], [`unsafe` only in `ffi`/`aot`/`jit`/`hw_probe`], [`dlopen`-loaded LLVM 18 verifier and optimizer, PIC AOT ELF linker, ORC LLJIT session, CPU discovery, 6 live JIT micro-probes, and zero-float paired bootstrap learner (`CodegenPlan` with multi-bit `trit_ssa_promotion`, `PROFILE_VERSION = 2`).],
    [`aodc`], [`#![forbid(unsafe_code)]`], [Pure balanced-ternary Dec frontend (rank-polymorphic arrays, adverbs, `|>` pipelines, `walk`/`settle`), 5 compile-time firewalls (including `HardwarePrimitiveForbidden`), hermetic `DecIR v3` verifier, Exact VM, compiler-internal Trit-Boxed & multi-bit SSA LLVM 18 lowering, pure-ternary `bootstrap-verify`, zero-LLVM `manual-data`, `manual-verify`, `verify-s2 --s4-report`, `eval-op`, `std`-only `audit-pdf`, and CLI.],
    bottomrule,
  ),
)<tab:crate-boundaries>

#aod-paragraph("Derivation.")
Compilation flows strictly top-down as shown in #figref("fig:arch-firewalls") and summarized in
#tabref("tab:crate-boundaries"). Every Dec source program passes exhaustive lexing, indentation-structured
parsing, module resolution (including `use stdlib::aod::*` and built-in `aod::*`), static shape checking,
and all five compile-time firewalls before reaching either the Exact Reference VM or LLVM 18 IR emission.
Because `aod-core` is the single mathematical oracle for both the VM and the cold `BigTrit` spills of
`aod-rt`, native AOT ELF binaries and ORC LLJIT sessions maintain byte-for-byte output parity with the Exact
Reference VM across every admissible execution path.

#figure(
  fig-architecture-firewalls(),
  caption: [Four-crate compiler pipeline from pure balanced-ternary Dec source and native standard library through all five compile-time firewalls to Exact VM, standalone AOT ELF, and ORC LLJIT execution.],
)<fig:arch-firewalls>

The inline program below verifies Trit-Boxed inline-to-`BigTrit` spill arithmetic and canonical 2-word
balanced-ternary rational reduction across Exact VM, AOT `-O2`, and ORC LLJIT `-O2` during `aodc manual-verify`:

```dec
use aod::core:
    trit_ratio

dec main() -> trit:
    let big = 926510094425920 + 1
    let r = trit_ratio(6, 8) + 1/4tr
    emit big
    emit r
    0
```

```dec-expect
926510094425921
1/1
0
```

#aod-paragraph("Falsification.")
Any introduction of an external `crates.io` dependency, a binary hardware type (`int`, `ratio`, `b8`, `b64`)
or IEEE-754 float token in Dec proper, an `unsafe` block outside the five allowlisted interface files, or a
divergence between Exact VM, AOT, and ORC LLJIT output causes the workspace static audit and parity suites to
fail immediately (#mainappendix("main:app:glossary")).
