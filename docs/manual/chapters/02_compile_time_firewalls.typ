#import "/bindings/aod/aod_schema.typ": *

= Self-Hosted Firewalls and Fail-Closed Negative Controls <sec:firewalls>

#aod-paragraph("Setup.")
Ontology separation and exact-arithmetic hygiene are enforced by five independent self-hosted firewalls
running natively as static libc-free `stage2` ELF64 executables (#mainappendix("main:app:closure-role-separation"),
#mainappendix("main:app:path-complexity-quarantine")):
1. *6-Hook `aod_audit strict_num` Static Firewall:* every pure-`num` module under `stdlib/num/`,
   `examples/selfhost_num/`, `tools/selfhost/`, and `manual_examples/` passes all six hooks of
   `tools/selfhost/aod_audit.dec` (spine presence, zero floats / zero binary hardware types / zero imperative
   keywords, balanced cycle delimiters, zero retired `trit`/`t1`/`trit_ratio` lower types, zero tab indentation,
   and declared crossing count) with FIPS 180-4 SHA-256 attestation.
2. *2-to-1 `0_H` / `0_D` Carry-Barrier Runtime Firewall:* `stage2` traps every invalid operation on the
   structural hinge `0_H`, duon zero `0_D`, fractional floor-division, fractional indexing, or out-of-bounds
   `BigNum` indexing fail-closed (`exec_status != 0`).
3. *Zero Observer Back-Reaction Firewall:* passive concentric shell sensors in `stdlib/num/chamber.dec` read
   immutable `ChamberState` values without mutating carrier state, verified by exact BigTrit state-digest
   identity across `0`, `1`, `2`, and `4` observers (`0` bytes drift).
4. *`Q_ext` Quarantine and `HOLD_*` Provenance Firewall:* external SI constants (`DELTA_NU_CS = 9192631770`,
   Hellwig 1970 Protium maser, Wineland & Ramsey 1972 H-referenced Deuterium maser, CMS/ATLAS LHC targets, and
   NIST-F2 budgets) stay strictly downstream in explicit one-way comparison sinks (#mainequation("main:eq:m3-observation-map"),
   #mainequation("main:eq:m3-conditional-si-anchor"), #mainequation("main:eq:m3-cs133-tau-interface")). Untranscribed
   Tritium hyperfine measurements remain behind `HOLD_PRIMARY_SOURCE_TRANSCRIPTION`, uncalibrated spin-multiplet
   mappings behind `HOLD_UNCALIBRATED_Q4_SPIN_MULTIPLET_MAP`, and Solar O0 benchmarks behind `PRESERVED_SEPARATE_IN_RC040`.
5. *Canonical Formatting & Zero-Raster Document Firewall:* `aod_fmt check` enforces idempotent canonical source
   formatting; `aod_manual_verify` and `aod_audit_pdf` enforce zero embedded rasters (no Typst raster image
   calls, zero `/Subtype /Image` XObjects, `pdfimages -list == 0`) and byte-identical deterministic Typst `0.15.1` PDF builds.

#aod-paragraph("Derivation.")
All `14` inline `stage2` runtime negative controls plus all `7` repository negative controls under
`manual_examples/negative_controls/nc01..nc07.dec` are compiled and executed live by `tools/selfhost/aod_manual_verify.dec`
(#tabref("tab:negative-controls")). Every control compiles cleanly under `stage2` and MUST exit nonzero; any
zero exit code immediately fails `aod_manual_verify` and aborts CI.

#figure(
  kind: table,
  caption: [Self-hosted `stage2` fail-closed negative control matrix verified live by `tools/selfhost/aod_manual_verify.dec`.],
  block(width: 100%)[
    #set text(size: 8.6pt)
    #set par(justify: false)
    #table(
      columns: (30%, 9%, 61%),
      align: (left, center, left),
      toprule,
      [*Control Group*], [*Count*], [*Fail-Closed Conditions Verified Live on `stage2` ELF64*],
      midrule,
      [Inline `0_H` / `0_D` & Fractional Traps], [`7`], [`1 / 0_H`, `1 / 0_D`, `1 + 0_H`, `0_H < 1`, `(1 / 2) // 1`, `xs[1 / 2]`, and `xs[0_H]` all trap with `exec_status != 0`.],
      [Inline `BigNum` ($3^(50)$) Spill Traps], [`7`], [`(1 / b) // 1`, `b / 0_D`, `b / 0_H`, `b + 0_H`, `b < 0_H`, `xs[b]` out-of-bounds, and `b % 0` all trap across multi-limb `BigNum` values.],
      [Repository `nc01..nc07` Fixtures], [`7`], [`nc01` (`1 / 0_H`), `nc02` (`1 / 0_D`), `nc03` (odd `Yro` $C_7$ claimed seated), `nc04` (reversed moving-boundary sweep sign), `nc05` (origin $j = 0$ counted as beat), `nc06` (`SeatedDuad` dropping `0_H` hinge), and `nc07` (off-resonant `1:2` up-kick mismatch).],
      bottomrule,
    )
  ],
)<tab:negative-controls>

#aod-paragraph("Falsification.")
If any negative control in #tabref("tab:negative-controls") exits with status `0`, or if any pure-`num` source
file introduces a floating-point literal, lower numeric type, or formatting drift, `aod_manual_verify`,
`aod_audit`, or `aod_fmt` terminates nonzero inside `cargo test --workspace --offline`:

```dec
# Example from manual_examples/negative_controls/nc07_display_quarantine_leak.dec
use stdlib::num::cluster_sadar:
    eval_up_kick

dec main() -> num:
    let _bad = eval_up_kick(1, 2, 1 / 10, true, 6, 1) # MUST fail: 1/10 != 3/4
    0
```
