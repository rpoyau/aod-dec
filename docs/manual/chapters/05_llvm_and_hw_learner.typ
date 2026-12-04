#import "/bindings/aod/aod_schema.typ": *
#import "/docs/manual/figures/fig_unboxed_pipeline_vs_spill.typ": fig-unboxed-pipeline-vs-spill

= Native x86-64 Self-Hosted Codegen, Phase S4 Optimizations, and Memory Reclamation <sec:llvm-learner>

#aod-paragraph("Setup.")
Self-hosted native execution compiles pure-`num` Dec source directly inside `self_host/aodc_self.dec` into
standalone static libc-free Linux x86-64 ELF64 executables without LLVM, C toolchains, `libc.so`, or `libgmp`.
Once `stage0_bootstrap` emits `stage1`, `stage1` compiles `self_host/aodc_self.dec` to `stage2`, and `stage2`
recompiles `self_host/aodc_self.dec` to `stage3` with byte-identical SHA-256 verification
(`SHA256(stage1) == SHA256(stage2) == SHA256(stage3)`).

#aod-noteblock("Execution Policy Scope")[
  Compiler codegen strategies (inline tag fast paths, constant folding, self-tail-call `jmp` lowering, and
  bump-arena reclamation checkpoints) remain explicitly tagged `COMPILER_EXECUTION_POLICY_NOT_PHYSICAL_AOD_LAW`
  and are strictly forbidden from altering exact rational `num` or `0_H` carry-barrier semantics.
]

#aod-paragraph("Derivation.")
As illustrated in #figref("fig:unboxed-pipeline"), every `num` value carries a low-2-bit tag distinguishing
inline 31-trit balanced-ternary integers (`00`), structural `0_H`-bearing words (`01`), reduced 31-trit
rationals (`10`), and heap-allocated multi-limb `BigNum` rationals (`11`).
1. *Inline Fast Path and Transparent `BigNum` Spill:* 31-trit integers and small rationals execute inline in
   x86-64 general-purpose registers with inline equality checks and Stein GCD reduction. Whenever an exact
   numerator or denominator overflows 31 trits (such as `3^90`, step-40 $Q_4$ denominator `3^38 = 1350851717672992089`,
   or the 18-digit MAP-21 variance denominator `999998000001000000`), `stage2` spills seamlessly to `BigNum`
   (`11` tag) and automatically unboxes back to `00` whenever cancellation restores inline integer range.
2. *Phase S4 Self-Tail-Call `jmp` Optimization (TCO):* self-recursive tail calls compile to direct x86-64
   `jmp` loops in $O(1)$ stack space, verified live by a `1,000,000`-iteration sum (`500000500000`) in
   `examples/selfhost_num/06_phase_s4_opt_tco_and_arity.dec`.
3. *Arbitrary $>6$-Parameter ABI and Constant Folding:* functions accepting more than six parameters pass
   arguments `6..N` cleanly on the x86-64 stack (verified by 10-parameter `sum10`, 11-parameter
   `eval_all_scale_packet`, and 10-parameter `eval_walk_bip_visits` in `stdlib/num/cluster_sadar.dec`), while
   pure constant expressions fold at compile time.
4. *Deterministic Bump-Arena Reclamation:* `aod::sys::{arena_mark, arena_used, arena_reset}` allow
   long-running pure-`num` loops and daemons (`aod_net_daemon.dec`) to reclaim scratch allocations deterministically
   with zero garbage-collector pauses (verified reclaiming `>= 102,400` units across 200 turns with exact
   `used_after == used_before`).

#figure(
  kind: image,
  supplement: [Figure],
  fig-unboxed-pipeline-vs-spill(),
  caption: [Self-hosted `stage2` 2-to-1 tagged `num` lowering (`00` inline int, `01` `0_H` barrier word, `10` reduced rational, `11` `BigNum` spill), Phase S4 TCO / stack-ABI / arena optimizations, and static libc-free ELF64 output.],
)<fig:unboxed-pipeline>

Lazy `select(cond, then_expr, else_expr)` lowering enforces `cond in {0, 1}` and ensures the untaken branch is
never evaluated, preventing division by `0_D` or `0_H` on guarded paths:

```dec
dec main() -> num:
    let x = 0_D
    let safe_val = select(x != 0, 10 // x, 42)
    assert safe_val == 42
    emit safe_val
    0
```

#aod-paragraph("Falsification.")
Any divergence between `stage1`, `stage2`, and `stage3` ELF64 SHA-256 digests, any dynamic library entry
reported by `ldd` (`libc.so`, `libLLVM`, `libgmp`), any stack overflow during the `1,000,000`-iteration TCO
witness, any arena leak (`used_after != used_before`), or any bypassed `0_H`/`0_D` trap immediately fails
`cargo test --workspace --offline` (#secref("sec:firewalls"), #secref("sec:validation")).
