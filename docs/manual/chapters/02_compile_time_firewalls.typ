#import "/bindings/aod/aod_schema.typ": *

= Compile-Time Firewalls and Negative Controls <sec:firewalls>

#aod-paragraph("Setup.")
Five compile-time firewalls enforce AOD ontology separation statically before any IR, native object file,
or JIT machine code is emitted (#mainappendix("main:app:closure-role-separation"),
#mainappendix("main:app:path-complexity-quarantine")):
1. *Transitive Read-Only Observer Firewall:* every `observe` block and every `dec` function transitively
   called inside a probe checks under `Effect::ReadOnlyObserver` with `ReadOnly<ChamberView>`. Calling
   copy-on-write mutators (`set_at`, `push`, `map_put`) on `ReadOnly<T>`, stripping `ReadOnly<T>` via
   non-`ReadOnly` parameters or constructors (`Struct(ro)` / `Enum::Var(ro)`), invoking `aod::sys` I/O or
   target serializers, or invoking `simulate` fails with `ObserverMutationForbidden`.
2. *One-Way `quarantine Q_ext` Firewall:* external decimal parsers, SI constants, post-freeze energy maps,
   and half-to-even rounding/display helpers (`qext_round_half_even`, `qext_format_fixed`) reside exclusively
   in `aod::qext` or `quarantine Q_ext` submodules (#mainequation("main:eq:m3-observation-map"),
   #mainequation("main:eq:m3-conditional-si-anchor"), #mainequation("main:eq:m3-cs133-tau-interface")).
   A `quarantine Q_ext:` sink block may read immutable native values, emit quarantined renderings, and
   perform comparisons, yet can never return outward or leak `QExt<T>` back into native AOD code.
3. *Odd-Length `_yro` Support Firewall:* odd support lengths without `_yro` (such as `3:3:7`) and even
   support lengths carrying `_yro` (such as `3:3:6_yro`) fail at compile time with `OddSupportRequiresYro`.
4. *Zero Hardware Primitives, Zero Implicit Coercions, Static Shape Agreement, and Zero Floats Firewall:*
   binary hardware primitives (`int`, `ratio`, `b8`, `b64`, fixed-width integers, `1/3r`, `b64_bits`, `u64_int`,
   `pack`/`unpack`, bitwise shifts `<<`/`>>`, and bitwise masks outside exact 4-cube `q4`) fail statically
   with `HardwarePrimitiveForbidden`; mixed-type arithmetic (`trit + trit_ratio`, `null == 0`), mismatched
   fixed-array ranks (`[trit; 3] + [trit; 4]` -> `ShapeMismatch`), and float literals (`1.5`) fail statically
   with `ImplicitCoercionForbidden`, `ShapeMismatch`, or `FloatLiteralForbidden`.
5. *Exhaustive Checking and Hermetic `DecIR v3` Verification:* unreachable arms and dead functions are still
   exhaustively checked, and `aodc exec` rebuilds and verifies embedded source SHA-256 digests without
   consulting the ambient filesystem or `AOD_STDLIB_DIR`.

#aod-paragraph("Derivation.")
Both 2-segment (`SiMetrology::DELTA_NU_CS`) and 3-segment (`metrology::SiMetrology::DELTA_NU_CS`)
cross-module `quarantine Q_ext` paths resolve under identical effect checks across `checker.rs`, `eval.rs`,
and `codegen.rs`. Attempting to read any quarantined SI constant outside `Effect::QExt` fails statically:

```dec-fail QExtLeakageForbidden
use stdlib::aod::metrology

dec main() -> trit:
    let leaked = metrology::SiMetrology::DELTA_NU_CS
    emit leaked
    0
```

Likewise, passing a `ReadOnly<ChamberView>` snapshot into a non-`ReadOnly` parameter, calling `set_at` on
`view.carriers`, omitting `_yro` on an odd support, or using bitwise shifts on `trit` fails statically:

```dec-fail ObserverMutationForbidden
observe HostileProbe:
    sensor mutate_view(view) -> trit:
        let xs = set_at(view.carriers, 0, 1)
        xs[0]

dec main() -> trit:
    0
```

```dec-fail OddSupportRequiresYro
dec main() -> trit:
    let bad = 1:2:9
    emit bad
    0
```

```dec-fail HardwarePrimitiveForbidden
dec main() -> trit:
    let bad = 1 << 2
    bad
```

Runtime invariant audits also preserve deterministic failure across Exact VM, AOT `-O2`, and ORC LLJIT `-O2`:

```dec-fail AssertionFailed
use stdlib::aod::wavelet:
    require_seated_duad

dec main() -> trit:
    let _bad = require_seated_duad(1, 1, false)
    0
```

#aod-paragraph("Falsification.")
All seven repository negative controls (`nc01`..`nc07`) are directly bound to this chapter and live-verified
by `aodc manual-verify` across compile-time rejection (`nc01`..`nc03`, `nc07`) and 3-mode runtime failure
(`nc04`..`nc06`):

// @dec-file: manual_examples/negative_controls/nc01_qext_delta_nu_leak.dec
// @dec-file: manual_examples/negative_controls/nc02_observer_mutates_chamber.dec
// @dec-file: manual_examples/negative_controls/nc03_odd_support_missing_yro.dec
// @dec-file: manual_examples/negative_controls/nc04_reversed_sweep_sign.dec
// @dec-file: manual_examples/negative_controls/nc05_origin_j0_as_beat.dec
// @dec-file: manual_examples/negative_controls/nc06_duad_drops_hinge_0h.dec
// @dec-file: manual_examples/negative_controls/nc07_display_quarantine_leak.dec
