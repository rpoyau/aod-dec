#import "/bindings/aod/aod_schema.typ": *
#import "/docs/manual/figures/fig_architecture_firewalls.typ": fig-architecture-firewalls

= Quickstart and Self-Hosted System Architecture <sec:quickstart>

#aod-paragraph("Setup.")
The `rpoyau/aod-dec` workspace implements a self-hosted, pure-`num` balanced-ternary compiler, standard library,
and verification toolchain bound read-only to Alpha-Omega Dynamics (AOD) canonical release `v41.02` and `dev`
integration bindings (#mainsection("main:sec:introduction"), #aod-cite("aod-main-v41, afc-foundation")). Under
the pure-`num` foundational surface contract, the architecture enforces four permanent boundaries:
1. *Rust Strictly Stage-0 Bootstrap Only:* Rust exists exclusively inside the frozen, zero-dependency,
   `#![forbid(unsafe_code)]` bootstrap crate `stage0_bootstrap/` whose sole function is compiling
   `self_host/aodc_self.dec` to `stage1`.
2. *3-Stage Self-Hosting Fixed Point:* `stage1` compiles `self_host/aodc_self.dec` to `stage2`, and `stage2`
   compiles `self_host/aodc_self.dec` to `stage3`, proving `SHA256(stage1) == SHA256(stage2) == SHA256(stage3)`
   as standalone static libc-free Linux x86-64 ELF64 executables (`ldd`: not a dynamic executable).
3. *Sole Scalar Primitive `num` (Zero `bool`, Zero `bytes`, Zero Mixing):* Dec exposes a single scalar primitive
   `num` (`00` inline 31-trit integer / `0_D`, `01` structural `0_H`-bearing word, `10` inline reduced rational,
   `11` arbitrary-precision `BigNum` heap spill) structured exclusively via `[T]`, `struct`, and `enum`, with
   host OS octet/ELF/stream encoding and decoding confined strictly inside `aod::sys`.
4. *Zero Hardcoding in Manual Tables and Figures:* live `stage2` binaries (`aod_manual_data`, `aod_docgen`,
   `aod_manual_verify`) generate and verify `/docs/manual/data/selfhost_num_witnesses.json`, every API chapter,
   and all `12` executable Manual fixtures (`manual_examples/01..12`) directly without Rust runtime execution.

#figure(
  kind: table,
  caption: [Self-hosted workspace tiers and permanent safety boundaries of `rpoyau/aod-dec`.],
  block(width: 100%)[
    #set text(size: 8.6pt)
    #set par(justify: false)
    #table(
      columns: (27%, 27%, 46%),
      align: (left, left, left),
      toprule,
      [*Workspace Tier*], [*Execution & Safety Policy*], [*Declared Role*],
      midrule,
      [`stage0_bootstrap/`], [Frozen `#![forbid(unsafe_code)]`, zero deps], [Minimal `std`-only Rust Stage-0 bootstrap compiler compiling `self_host/aodc_self.dec` to `stage1` and verifying the 3-stage SHA-256 fixed point.],
      [`self_host/aodc_self.dec`], [Static libc-free ELF64 (`stage2 == stage3`, `strict_num` 6/6)], [Self-hosted pure-`num` Dec compiler with native Linux x86-64 ELF64 codegen, Phase S4 self-tail-call `jmp` TCO, arbitrary $>6$-arg ABI, constant folding, and deterministic bump-arena reclamation.],
      [`stdlib/num/*.dec` (8 modules)], [Pure `num` (`strict_num` 8/8, `pure_math` 6/6)], [Exact $Q_4$ Markovian geometry (`q4`), shell wavelets (`wavelet`), support forms (`support`), transparent chamber (`chamber`), stochastic convergence (`markov`), `[num]` text/CSV/JSON (`text`), `aod-net` wire/sharded tables (`net`), and scale-invariant cluster SADAR + heavy-metal FRG (`cluster_sadar`, `RC-047..RC-052`).],
      [`tools/selfhost/*.dec` (8 tools)], [Static libc-free ELF64 (`stage2` compiled)], [Zero-Rust self-hosted formatter (`aod_fmt`), 6-hook lexical auditor (`aod_audit`), Typst API docgen (`aod_docgen`), live witness data generator (`aod_manual_data`), end-to-end verifier (`aod_manual_verify`), stream daemon (`aod_net_daemon`), syscall tester (`test_sys_primitives`), and PDF zero-raster auditor (`aod_audit_pdf`).],
      bottomrule,
    )
  ],
)<tab:crate-boundaries>

#aod-paragraph("Derivation.")
Execution flows top-down as shown in #figref("fig:arch-firewalls") and #tabref("tab:crate-boundaries").
Running `cargo test --release --workspace --offline` proves `stage0_bootstrap`-only Rust isolation, establishes
the 3-stage fixed point `stage1 -> stage2 == stage3`, compiles all eight self-hosted tools directly via `stage2`,
checks canonical formatting and 6-hook `strict_num` compliance across all `42` active `.dec` files (including
`self_host/aodc_self.dec`) plus `pure_math` isolation across all `6` math stdlib modules, verifies live JSON
witness parity (`aod_manual_data check`), and executes all six Phase S1--S4 witnesses, all twelve Manual fixtures
(`manual_examples/01..12`), and all thirty-seven fail-closed negative controls natively on `stage2`.

#figure(
  kind: image,
  supplement: [Figure],
  fig-architecture-firewalls(),
  caption: [Self-hosted pipeline from pure-`num` Dec source and `stdlib/num/*.dec` through frozen `stage0_bootstrap` and `stage2 == stage3` static libc-free ELF64 compilation to live verified Manual outputs.],
)<fig:arch-firewalls>

The pure-`num` quickstart program below compiles directly with `aodc_stage2` into a static libc-free ELF64
executable, exercising exact rational reduction and transparent 31-trit-to-`BigNum` spill arithmetic:

```dec
dec main() -> num:
    let big = 926510094425920 + 1
    let r = (6 / 8) + (1 / 4)
    assert big == 926510094425921 and r == 1
    emit big
    emit r
    0
```

#aod-paragraph("Falsification.")
Any Rust source file placed outside `stage0_bootstrap/`, any external `crates.io` dependency, any Python file,
any `unsafe` block, any non-`num` scalar primitive token (`bool`, `true`, `false`, `bytes`, `trit`, `int`,
`float`), any mismatch between `SHA256(stage1)`, `SHA256(stage2)`, and `SHA256(stage3)`, or any dynamic library
link (`libc.so`, `libLLVM`, `libgmp`) causes `phase_s3_rust_stage0_bootstrap_only_guard` and
`stage0_bootstrap_fixed_point_and_full_selfhost_toolchain_suite` to fail immediately
(#mainappendix("main:app:glossary")).
