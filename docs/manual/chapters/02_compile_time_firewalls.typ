#import "/bindings/aod/aod_schema.typ": *

= Self-Hosted Firewalls and Fail-Closed Negative Controls <sec:firewalls>

#aod-paragraph("Setup.")
Ontology separation and exact-arithmetic hygiene are enforced by five independent self-hosted firewalls
running natively as static libc-free `stage2` ELF64 executables (#mainappendix("main:app:closure-role-separation"),
#mainappendix("main:app:path-complexity-quarantine")):
1. *6-Hook `aod_audit strict_num` & `pure_math` Static Firewalls:* every active `.dec` file in the repository
   ---including `self_host/aodc_self.dec`, `stdlib/num/*.dec`, `examples/selfhost_num/*.dec`, `tools/selfhost/*.dec`,
   `manual_examples/*.dec`, and `manual_examples/negative_controls/*.dec` (`42` files total)---passes all six
   hooks of `tools/selfhost/aod_audit.dec` (`strict_num`: spine presence, zero floats / zero imperative keywords,
   balanced cycle delimiters, zero non-`num` primitive tokens `bool`/`true`/`false`/`bytes`/`str`/`b"`/`trit`/`t1`/`trit_ratio`/`int`/`ratio`/`b8`/`b64`/`addr8`/`float`/`00_8`,
   zero tab indentation, and declared crossing count) with FIPS 180-4 SHA-256 attestation; in addition, all six
   mathematical stdlib modules (`q4`, `wavelet`, `support`, `chamber`, `markov`, `cluster_sadar`) pass `pure_math`
   (`0` `aod::sys` and `0` `stdlib::num::text` imports).
2. *2-to-1 `0_H` / `0_D` & Strict `{0, 1}` Indicator Runtime Firewall:* `stage2` traps every invalid operation
   on the structural hinge `0_H`, duon zero `0_D`, non-`{0, 1}` indicator conditions (`not 2`, `assert 2`,
   `select(0_H, 1, 0)`), fractional floor-division, fractional indexing, or out-of-bounds `BigNum` indexing
   fail-closed (`exec_status != 0`).
3. *Zero Observer Back-Reaction Firewall:* passive concentric shell sensors in `stdlib/num/chamber.dec` read
   immutable `ChamberState` values without mutating carrier state, verified by exact BigTrit state-digest
   identity across `0`, `1`, `2`, and `4` observers (`0` drift).
4. *`Q_ext` Quarantine and `HoldGate` Provenance Firewall:* external SI constants (`DELTA_NU_CS = 9192631770`,
   Hellwig 1970 Protium maser, Wineland & Ramsey 1972 H-referenced Deuterium maser, CMS/ATLAS LHC targets, and
   NIST-F2 budgets) stay strictly downstream in explicit one-way comparison sinks (#mainequation("main:eq:m3-observation-map"),
   #mainequation("main:eq:m3-conditional-si-anchor"), #mainequation("main:eq:m3-cs133-tau-interface")). Untranscribed
   Tritium hyperfine measurements remain behind `HoldGate::HoldPrimarySource`, uncalibrated spin-multiplet
   mappings behind `HoldGate::HoldSpinMultiplet`, and Solar O0 benchmarks behind `HoldGate::SolarO0Separate`.
5. *Canonical Formatting & Zero-Raster Document Firewall:* `aod_fmt check` enforces idempotent canonical source
   formatting; `aod_manual_verify` and `aod_audit_pdf` enforce zero embedded rasters (no Typst raster image
   calls, zero `/Subtype /Image` XObjects, `pdfimages -list == 0`) and byte-identical deterministic Typst `0.15.1` PDF builds.

#aod-paragraph("Derivation.")
All `17` inline `stage2` core runtime negative controls, all `7` repository negative controls under
`manual_examples/negative_controls/nc01..nc07.dec`, and all `13` `cluster_sadar` walk/hinge/matched-arm controls
(`37` total) are compiled and executed live by `tools/selfhost/aod_manual_verify.dec`
(#tabref("tab:negative-controls")). Every control compiles cleanly under `stage2` and MUST exit nonzero; any
zero exit code immediately fails `aod_manual_verify` and aborts CI.

#figure(
  kind: table,
  caption: [Self-hosted `stage2` fail-closed negative control matrix (`37` controls) verified live by `tools/selfhost/aod_manual_verify.dec`.],
  block(width: 100%)[
    #set text(size: 8.4pt)
    #set par(justify: false)
    #table(
      columns: (31%, 8%, 61%),
      align: (left, center, left),
      toprule,
      [*Control Group*], [*Count*], [*Fail-Closed Conditions Verified Live on `stage2` ELF64*],
      midrule,
      [Inline `0_H`, `0_D`, Fractional & `{0,1}` Indicator Traps], [`10`], [`1 / 0_H`, `1 / 0_D`, `1 + 0_H`, `0_H < 1`, `(1 / 2) // 1`, `xs[1 / 2]`, `xs[0_H]`, `not 2`, `assert 2`, and `select(0_H, 1, 0)` all trap with `exec_status != 0`.],
      [Inline `BigNum` ($3^(50)$) Spill Traps], [`7`], [`(1 / b) // 1`, `b / 0_D`, `b / 0_H`, `b + 0_H`, `b < 0_H`, `xs[b]` out-of-bounds, and `b % 0` all trap across multi-limb `BigNum` values.],
      [Repository `nc01..nc07` Fixtures], [`7`], [`nc01` (`1 / 0_H`), `nc02` (`1 / 0_D`), `nc03` (odd `Yro` $C_7$ claimed seated), `nc04` (reversed moving-boundary sweep sign), `nc05` (origin $j = 0$ counted as beat), `nc06` (`SeatedDuad` dropping `0_H` hinge), and `nc07` (off-resonant `1:2` up-kick mismatch).],
      [`cluster_sadar` Walk, Hinge & Arm Traps], [`13`], [Open-duon missing `0_D`, off-resonant reflect on resonant down-kick, mismatched pre-history / `q_sadar`, under-3-tick or unclosed sensor window, fractional bip/crossing/`cs_gcd` inputs, broken `was_inside` step continuity, unreflected `(+1, 0_H, +1, +1)` loop claimed closed, forged `has_observed_after = 1` with `post_bips = 0` in `eval_matched_walk_pair`, and adjacent period-4 `BipVisit` cuts `24, 25`.],
      bottomrule,
    )
  ],
)<tab:negative-controls>

#aod-paragraph("Falsification.")
If any negative control in #tabref("tab:negative-controls") exits with status `0`, or if any `.dec` source file
introduces a floating-point literal, non-`num` primitive token, math-module I/O import, or formatting drift,
`aod_manual_verify`, `aod_audit`, or `aod_fmt` terminates nonzero inside `cargo test --workspace --offline`:

```dec
# Example from manual_examples/negative_controls/nc07_display_quarantine_leak.dec
use stdlib::num::cluster_sadar:
    eval_up_kick

dec main() -> num:
    let _bad = eval_up_kick(1, 2, 1 / 10, 1, 6, 1) # MUST fail: 1/10 != 3/4
    0
```
