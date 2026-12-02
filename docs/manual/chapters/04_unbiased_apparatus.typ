#import "/bindings/aod/aod_schema.typ": *
#import "/docs/manual/figures/fig_sandbox_chamber_schematic.typ": fig-sandbox-chamber-schematic

= Unbiased Chamber Sandbox Apparatus <sec:apparatus>

#aod-paragraph("Setup.")
Dec provides first-class declarative apparatus blocks (`chamber`, `prepare`, `observe`, `simulate`)
backed by a shared deterministic sandbox engine in `crates/aod-rt/src/sim.rs`. Both the Exact Reference VM
and compiled native binaries invoke the exact same sandbox stepper so tick transitions, moving-boundary
flux (`boundary_step`, #mainequation("main:eq:moving-boundary")), contact-window expiry (`contact_ttl`),
carrier shedding, resonant routing, composite outer fusion (`fuse_on_resonance`), hinge saturation
(#mainsection("main:sec:afc-stokes-seed"), #mainequation("main:eq:hinge-saturation")), pending overhang
(#mainequation("main:eq:burden-overhang")), closure residual (#mainequation("main:eq:closure-residual")),
and witness-complete final state hashing (#aod-cite("nist-fips-180-4")) stay byte-identical across all
six execution paths (`VM`, `DecIR v3`, `AOT -O0/-O2`, `JIT -O0/-O2`).

#aod-noteblock("Model Provenance")[
  `rpoyau/aod-dec` is an experimental downstream reference engine maintained independently until upstream
  integration sign-off. Every `SimResult` emitted by the sandbox engine carries the explicit status string
  `DECLARED_SANDBOX_DEC_MODEL_NOT_S3_AUTHENTICATED` and hashes every individual `ShedWitness` field (route,
  cut coordinate, emit boundary, burden ratio, and post-shed parent `Trace` SHA-256 digests) alongside
  retained carrier traces, couplings, resonances, expired contact windows, and fusions in `state_json`
  (#mainsection("main:sec:awareness-learning")). It makes zero unproven physical claims and contains zero
  hardcoded physical outcome targets.
]

#aod-paragraph("Derivation.")
In `06_unbiased_chamber_sandbox.dec`, two opposing `3:3:6` supports (`proton_support()`) are injected inside
`box([0..64, 0..64, 0..64])` with open walls and stepped across `12` ticks under three observer configurations:
zero observers (`r0`), one declarative sensor (`r1`), and combined declarative plus procedural read-only
observers (`r2`). As illustrated in #figref("fig:sandbox-chamber"), the read-only firewall ensures all
three runs produce identical SHA-256 final state hashes (`0` bytes of observer back-reaction).

#figure(
  fig-sandbox-chamber-schematic(),
  caption: [Opposing `3:3:6` sandbox chamber geometry and one-way `ReadOnly<ChamberView>` observer wall, populated live from `/docs/manual/data/sandbox_chamber_summary.json`.],
)<fig:sandbox-chamber>

The inline apparatus check below confirms deterministic provenance tagging and zero observer back-reaction
across Exact VM, AOT `-O2`, and ORC LLJIT `-O2`:

```dec
use aod::sim::ModelStatus

chamber MiniBox:
    space = box([0..32, 0..32, 0..32])
    walls = open

prepare SingleCarrier in MiniBox:
    inject 3:3:6 at (8, 16, 16) dir +X orient +1t shells 1

observe PassiveEye:
    tracer count_eye(view):
        let _k = view.carrier_count

dec main() -> trit:
    let a = simulate SingleCarrier over 4 ticks
    let b = simulate SingleCarrier over 4 ticks with PassiveEye
    assert a.model_status == ModelStatus::DeclaredSandboxNotS3Authenticated
    assert a.model_status_bytes == b"DECLARED_SANDBOX_DEC_MODEL_NOT_S3_AUTHENTICATED"
    assert a.final_state_hash == b.final_state_hash
    emit a.model_status
    emit a.ticks
    emit a.carrier_count
    0
```

```dec-expect
ModelStatus::DeclaredSandboxNotS3Authenticated
4
1
0
```

*Transparent Self-Hosted `num`-Only Chamber and Markovian Stochastics.*
To eliminate hidden Rust execution paths beyond frozen Stage-0 bootstrap (`stage0_bootstrap/` compiling
`self_host/aodc_self.dec`), the transparent pure-`num` reference suite under
`stdlib/num/{q4,wavelet,support,chamber,markov,text,net}.dec` pairs directly with upstream `P8@ec9568b`
(`RC-046` scale-invariant fractal shell and duon-wavelet atlas) and implements the complete spatial chamber
stepper, 2-to-1 `0_H` chiral lane reversals, moving-boundary shedding, passive zero-back-reaction observers,
BigTrit state digest, non-backtracking $Q_4$ Markovian stochastic convergence auditor, and `aod-net` wire
and sharded table primitives strictly in pure `.dec` compiled directly to static libc-free Linux x86-64
ELF64 by `stage2` (`SHA256(stage1) == SHA256(stage2) == SHA256(stage3)`, zero Rust runtime execution,
zero lower numeric coercions). Every witness in #tabref("tab:selfhost-num-witnesses") executes live inside
`cargo test --workspace --offline` via self-hosted `aod_manual_verify`.

#figure(
  kind: table,
  caption: [Self-hosted `stage2` ELF64 pure-`num` witnesses backing transparent chamber simulation, Markovian stochastic convergence, and Phase S4 compiler optimizations.],
  table(
    columns: (auto, auto, 1fr),
    align: (left, left, left),
    toprule,
    [*Witness (`examples/selfhost_num/`)*], [*Modules Imported*], [*Verified Exact Rational / Zero-Back-Reaction Invariants*],
    midrule,
    [`01_num_only_markov_q4_wavelets.dec`], [Standalone pure `num`], [Coord-0 beats (`61/52`, `137/76`), `0_H` vs `0_D` carry-barrier firewall, Balmer ladder (`27/20`, `189/125`, `8/5`), step-4/5/12 $Q_4$ Markov recurrence, 108-trajectory ensemble, and 240-tick walker (`0` backtracks).],
    [`02_num_bigtrit_stress_and_deep_q4.dec`], [Standalone pure `num`], [Seamless 31-trit overflow spill (`00 -> 11`) and auto-unboxing (`11 -> 00`/`10`) across 3-limb `3^90`, multi-limb negative floor-div/rem, `1103515245` LCG, and exact step-40 $Q_4$ Markov law (`den = 3^38 = 1350851717672992089`).],
    [`03_multifile_enum_and_biglit.dec`], [`stdlib::num::{q4,wavelet}`], [Diamond multi-file `use` DAG deduplication, first-class `enum` (`DuadSeat`, `Q4Parity`) + `Enum::Variant` pattern matching, and >31-trit `num` constants checked against step-40 $Q_4$.],
    [`04_transparent_chamber_and_observers.dec`], [`stdlib::num::{support,chamber}`], [Transparent opposing `3:3:6` chamber (`Open` 24-tick & `Reflective` 48-tick cavities) with 0/1/2/4 concentric passive sensors proving exact BigTrit digest invariance (`664094811815258491`, `87402033755607018`), `0` backtracks, intact `0_H` lanes, and 1-tick digest sensitivity.],
    [`05_markov_stochastic_convergence.dec`], [`stdlib::num::{q4,markov}`], [Exact 108-trajectory step-4 identity (`tv = 0`), strict analytical mixing contraction (`tv_4 = 25/432 > tv_10 = 871/314928 > tv_20 > tv_40`), and live 4,800-tick non-backtracking walker (`tv = 7/4800`, `p_0 = 301/4800`, `p_2 = 1801/4800`, `0` backtracks).],
    [`06_phase_s4_opt_tco_and_arity.dec`], [`stdlib::num::net`], [True x86-64 self-tail-call `jmp` optimization (`1,000,000`-iteration sum `500000500000` in $O(1)$ stack), 10-parameter stack-arg call (`50`), inline `00`/`01` equality & constant folding (`121`), deterministic `arena_mark`/`arena_reset` reclamation (`>= 102,400` bytes), and pure-`num` `DuonicPulse` + `ShardNumTable` (`key = 131073`).],
    bottomrule,
  ),
)<tab:selfhost-num-witnesses>

#aod-paragraph("Falsification.")
Any observer side effect that alters carrier positions, counts, shedding events, or the final SHA-256
digest immediately breaks `r0.final_state_hash == r1.final_state_hash == r2.final_state_hash` in
`06_unbiased_chamber_sandbox.dec` (verified live by `aodc manual-data --check` and `aodc manual-verify` Pass 6),
breaks the four-observer concentric shell invariance check in `11_apparatus_opposing_sensors.dec` (built
from pure native helpers in `stdlib::aod::apparatus` and verified byte-identical across sequential and
`--parallel-observers` execution), and breaks the pure-`num` BigTrit state-digest identity
`r0.digest == r1.digest == r2.digest == r4.digest` alongside the 14 fail-closed `0_H`/`0_D`/BigTrit negative
controls executed directly on self-hosted `stage2` ELF64:

// @dec-file: manual_examples/06_unbiased_chamber_sandbox.dec
// @dec-file: manual_examples/11_apparatus_opposing_sensors.dec
