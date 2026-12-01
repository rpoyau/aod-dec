#import "/bindings/aod/aod_schema.typ": *
#import "/docs/manual/figures/fig_double_slit_delta3.typ": fig-double-slit-delta3
#import "/docs/manual/figures/fig_disk_enclosure.typ": fig-disk-enclosure

= Native Dec Standard Library and Executable Manual Fixtures <sec:stdlib>

#aod-paragraph("Setup.")
Eight pure balanced-ternary Dec modules under `stdlib/aod/` expose executable Manual calculations through
the `use stdlib::aod::*` namespace, resolved with strict root precedence (`--stdlib <dir>`, then
`AOD_STDLIB_DIR`, then automatic upward discovery, with zero silent fallback on explicit override) and
bundled hermetically into `DecIR v3`. Complete struct, enum, constant, and function API signatures extracted
from every module's `##!`/`##` doc comments are tabulated in #secref("sec:api-reference") (#tabref("tab:api-module-index")).
Module constants initialize in post-order DFS topological dependency order so intra-stdlib dependencies
(such as `stdlib::aod::boundary` importing `stdlib::aod::ledger`) evaluate identically across Exact VM,
AOT, and ORC LLJIT.

#figure(
  kind: table,
  caption: [Pure balanced-ternary Dec standard library modules (`stdlib/aod/*.dec`) and bound executable Manual fixtures.],
  table(
    columns: (auto, auto, 1fr),
    align: (left, left, left),
    toprule,
    [*Stdlib Module*], [*Fixture*], [*Verified AOD Manual Scope*],
    midrule,
    [`stdlib::aod::trit`], [`trit_layer_separation.dec`, `00_primitives.dec`], [Pure balanced-ternary algebra (`t1`, `trit`, `trit_ratio`): signed `TritDelta3`, exact quadrance/spread (`trit_quadrance`, `trit_spread`, `TritQuadranceSpread`), 4-channel `TritKernelFour` & `TritRoleSums`, `TritSadarPair`, phase negation (`flip_trit_phase`, lowered internally to 2-bit SWAR), and canonical Stein GCD reduction (`trit_ratio_canonical`).],
    [`stdlib::aod::ledger`], [`01_dec_ledger.dec`], [Isotropic `(1/4)^4`, anisotropic `(1,1,4,2)`, blocked dwell hinge slide `(3,3,1)`, field tunnelling `6/7`, ADAR/SADAR `+-4`, `1:2:9_yro` surplus `3`, Tau `31/50`, `R02` gap `1/100`.],
    [`stdlib::aod::wavelet`], [`02_closure_wavelets.dec`, `01_fractal_shell_wavelets.dec`, `02_selfhost_markov_q4_chamber.dec`], [12 Duon variants, same-current Duad seating, half-open window dedup `(0,6] U (4,8] -> 3 vs 4`, opposing cancellation, 6 recipient stages, exact cyclotomic $ZZ_(12)$ DFT over $QQ[x]/(x^4 - x^2 + 1)$, and pure-Dec concentric shell wavelets (`61/52` vs `137/76` Coord-0 beats, computed step-$N$ non-backtracking $Q_4$ occupancy, genuine pure-Dec Markov $Q_4$ walker & 108-path ensemble, Balmer ladder, `ChiralPair` / `DuonWaveletPacket` superposition, and discrete odd-window shedding vs seated `0_H` retention).],
    [`stdlib::aod::boundary`], [`03_short_window_boundary.dec`], [11-bin Dimonhexon double-slit cross-return $delta_3$, short-window clipping (`1:2:7_yro`, `1:2:9_yro`, `1:2:10`), purely native `3:3:7_yro` saddle (`+3/-3`), moving boundary `7`, Stokes cancellation `0/1`.],
    [`stdlib::aod::cells`], [`04_cell_measures_tesseract.dec`], [4-cube `(16,32,24,8,1)`, `V_4=81/16` & `B_3=27`, quarter-symmetry disk enclosures `n=1..16`, rectangle swap `10->8->10`, exact discrete-law moments (`T`, `F`, `Rf`, `U`), affine covariance, 16-step `q4` tesseract transport.],
    [`stdlib::aod::metrology`], [`05_conditional_si_metrology.dec`, `09_s2_higgs_and_quarantined_lensing.dec`], [Native turn advances, `prop:m3-atomic-gain` (`lambda=0` vs `1`), quarantined `SiMetrology` (`1/4596315885`, Hellwig midpoint, separate NIST-F2 budgets), and quarantined `DisplayQuarantine` (post-freeze Higgs GeV map, LHC 6-dp half-even display/residuals, half-ULP enclosure).],
    [`stdlib::aod::sectors`], [`07_s2_sparc_and_shedding.dec`, `08_s2_awareness_stokes_octants.dec`, `09_s2_higgs_and_quarantined_lensing.dec`, `10_s4_cycle_shedding_90tick.dec`], [Strictly native parameterized S2/S4 sectors: SPARC G0 bins (`RC-015`/`RC-016`), cycle shedding (`RC-014`) and full 90-tick `S4@e013401` trace (`102`-digit exact denominator), awareness/mindfulness (`RC-009`/`RC-010`), Stokes cut (`RC-008`), MSB-x vs LSB-x octants (`RC-012`/`RC-013`), dimensionless Higgs scoring (`RC-011`), SWELLS/Tau `UNRESOLVED_PROVENANCE_QUARANTINED` guard (`RC-020`), and MAP-21 18-digit exact variance (`RC-024`).],
    [`stdlib::aod::apparatus`], [`11_apparatus_opposing_sensors.dec`], [Strictly pure native unbiased apparatus builders (`chamber_box`, `concentric_shell_box`, `symmetric_opposing_336`), passive `ReadOnly<ChamberView>` snapshot projection (`read_passive_snapshot`), blind summary (`summarize_blind_run`), and 0/1/2/4-observer SHA-256 invariance verifier (`verify_multi_observer_invariance`), with zero `Q_ext` and zero hardcoded physical targets.],
    bottomrule,
  ),
)<tab:stdlib-modules>

#aod-paragraph("Derivation.")
Each module in #tabref("tab:stdlib-modules") binds directly to canonical Main equations (#aod-cite("aod-manual-v41")):
1. *D.E.C. Ledger (`01_dec_ledger.dec`):* Implements normalized kernels, blocked hinge slide, window-clipped
   tunnelling (#mainequation("main:eq:window-clipped-rho")), SADAR orientation antisymmetry
   (#mainequation("main:eq:sadar-orientation-antisymmetry")), and shedding surplus (#mainequation("main:eq:shedding-excess")).
2. *Closure Wavelets and Exact Cyclotomic DFT (`02_closure_wavelets.dec`):* Instantiates return identity
   (#mainequation("main:eq:return-identity")), beat reclosure (#mainequation("main:eq:beat-reclosure")),
   phase windows (#mainequation("main:eq:closure-phase-window")), wave identity (#mainequation("main:eq:wave-identity")),
   duon current (#mainequation("main:eq:duon-current")), branch-hinge RD (#mainequation("main:eq:branch-hinge-rd")),
   same-current duad seating (#mainequation("main:eq:duad-same-current")), continuation and overlap dedup
   (#mainequation("main:eq:aod-wavelet-continuation"), #mainequation("main:eq:wavelet-overlap-dedup")),
   cancellation retention (#mainequation("main:eq:wavelet-cancellation-retention")), cadence ratio and
   reference timing (#mainequation("main:eq:cadence-ratio"), #mainequation("main:eq:wavelet-reference-timing")),
   and recipient event lattice (#mainequation("main:eq:recipient-event-lattice")). Its exact $ZZ_(12)$ DFT
   computes in $QQ[x]/(x^4 - x^2 + 1)$ without floats, yielding $hat(v)(3) = 1/4$ and Parseval sum $1/4$
   on pulse `{0, 4, 8}`. Scale-invariant concentric shell extensions in `examples/fractal_shells/01_fractal_shell_wavelets.dec`
   and the standalone self-hosted fixture `examples/fractal_shells/02_selfhost_markov_q4_chamber.dec` (compiled directly by
   the libc-free `stage2` ELF64 compiler with zero Rust execution) pair `coord0_counter_chiral_beats` (`61/52` vs `137/76`),
   computed step-$N$ non-backtracking $Q_4$ occupancy (`q4_nonbacktracking_shell_dist`, recovering `1/9`, `0`, `2/3`, `0`, `2/9`
   at step 4 and `0`, `13/27`, `0`, `14/27`, `0` at step 5), the genuine pure-Dec Markov $Q_4$ walker (`run_q4_markov_walk`) and
   exact 108-trajectory step-4 ensemble (`run_q4_markov_ensemble_step4`), normalized Balmer transitions (`balmer_normalized_ratio`),
   `ChiralPair` / `DuonWaveletPacket` opposing superposition (`superpose_two_wavelets`), and fail-closed discrete odd-window
   shedding versus seated `0_H` retention (`audit_ring_wavelet_shedding`).
3. *Boundary Currents and Double-Slit Cross-Return (`03_short_window_boundary.dec`):* Computes the 11-bin
   ring-gate tally (#mainequation("main:eq:frg-cross-return-contribution"), #mainequation("main:eq:frg-identity"))
   rendered in #figref("fig:double-slit-delta3"), alongside moving-boundary flux (#mainequation("main:eq:moving-boundary"))
   and scoped Stokes cancellation (#mainequation("main:eq:b-scoped-stokes")). The `3:3:7_yro` saddle fixture
   (`Pi=30`, `RD=61`, `P^D=21`, `Q^D=162`, `+3/-3`) stays strictly native with zero external mass assignment.

#figure(
  fig-double-slit-delta3(),
  caption: [Pure-vector plot of the 11-bin Dimonhexon double-slit cross-return fixture loaded directly from `/docs/manual/data/double_slit_delta3.json` and live-verified against `03_short_window_boundary.dec`.],
)<fig:double-slit-delta3>

4. *Cell Measures and Discrete-Law Moments (`04_cell_measures_tesseract.dec`):* Instantiates the M3 cubical
   complex (#mainsection("main:sec:m3-cells"), #mainequation("main:eq:m3-support-measure"),
   #mainequation("main:eq:m3-cubical-boundary")), computing quarter-symmetry unit-disk enclosures at
   $n in \{1, 2, 4, 8, 16\}$ (#figref("fig:disk-enclosure")) where axial perimeter $C_n = 8$ remains fixed
   while $[A_n^-, A_n^+]$ tightens to $[183/64, 107/32]$. Exact finite-law moments (#mainequation("main:eq:m3-finite-law"))
   and linear covariance diagnostics (#mainequation("main:eq:m3-linear-covariance")) confirm exact rational
   means and variances for $T$, $F$, $R f$, and $U$.

#figure(
  fig-disk-enclosure(),
  caption: [Pure-vector convergence of exact rational unit-disk enclosures $[A_n^-, A_n^+]$ against constant axial perimeter $C_n = 8$, rendered from `/docs/manual/data/disk_enclosure.json`.],
)<fig:disk-enclosure>

5. *Conditional SI Metrology (`05_conditional_si_metrology.dec`):* Keeps native turn advances and the
   atomic-gain identifiability family (#mainsection("main:prop:m3-atomic-gain")) separate from the quarantined
   `SiMetrology` submodule holding $Delta nu_"Cs" = 9192631770$, Hellwig H-maser reductions
   (#aod-cite("hellwig-hydrogen-1970")), and separate NIST-F2 Aug 2013 vs Table 1 uncertainty budgets
   (#aod-cite("heavner-nist-f2-2014, bipm-si-2019")).
6. *Stage 2/Stage 4 Native Sectors and Quarantined Display (`07`..`10`):* `stdlib::aod::sectors` implements strictly
   native, parameterized S2 and S4 reference operations (#aod-cite("aod-s2-candidate, aod-s4-candidate")): exact SPARC G0 radial bins
   (`07_s2_sparc_and_shedding.dec`, including negative $V_"gas"$ absolute-value handling), exact cycle
   shedding and the full 90-tick `wavelet_shedding_simulation.csv` exact balanced-ternary rational trace (`10_s4_cycle_shedding_90tick.dec`,
   verifying exact zero-residual conservation across all 90 ticks, active shedding strictly on ticks `29`..`39`,
   and `102`-digit exact `BigTrit` denominator growth without floats), MAP-21 18-digit exact rational variance
   (`1/999998000001000000`), awareness updates, delayed mindfulness recurrence, oriented Stokes cut balance,
   Brownian MSB-$x$ versus Run-Tumble LSB-$x$ octants (`08_s2_awareness_stokes_octants.dec`), purely dimensionless
   Higgs candidate scoring (`09_s2_higgs_and_quarantined_lensing.dec`), and the SWELLS K1 / Tau `1/100`
   non-conflation audit preserving `UNRESOLVED_PROVENANCE_QUARANTINED`. All post-freeze Higgs energy maps
   (`MeV`/`GeV`), CMS/ATLAS LHC 6-dp banker's rounding displays and exact residuals, and printed-token half-ULP
   enclosures execute strictly inside `quarantine Q_ext DisplayQuarantine:` in `stdlib/aod/metrology.dec`.
7. *Pure Balanced-Ternary Standard Library (`stdlib::aod::trit`):* Provides pure balanced-ternary algebra
   (`t1`, `trit`, `trit_ratio`) with zero exposed hardware primitives, including signed `TritDelta3`, exact
   balanced-ternary quadrance and spread (`trit_quadrance`, `trit_spread`, `TritQuadranceSpread`), 4-channel
   normalized `TritKernelFour` and `TritRoleSums`, `TritSadarPair`, phase negation (`flip_trit_phase`), and
   canonical Stein GCD reduction (`trit_ratio_canonical`). Full struct and function signatures across all
   eight stdlib modules and all seven first-principles modules are generated into #secref("sec:api-reference").

An inline check against `stdlib::aod::ledger` confirms exact tunnelling clip preservation:

```dec
use stdlib::aod::ledger:
    block_dwell_slide, tunnel_clip

dec main() -> trit:
    let slide = block_dwell_slide(3, 3, 1)
    let tun = tunnel_clip(5, 2, 3, slide.tunnel_prob)
    emit tun.rd_unclipped
    emit tun.tunnel_contrib
    0
```

```dec-expect
5
6/7
0
```

#aod-paragraph("Falsification.")
All nine non-chamber executable Manual fixtures (`01`..`05`, `07`..`10`) are live-verified across Exact VM,
AOT `-O2`, and ORC LLJIT `-O2` against their frozen `.stdout` files and live JSON data invariants:

// @dec-file: manual_examples/01_dec_ledger.dec
// @dec-file: manual_examples/02_closure_wavelets.dec
// @dec-file: manual_examples/03_short_window_boundary.dec
// @dec-file: manual_examples/04_cell_measures_tesseract.dec
// @dec-file: manual_examples/05_conditional_si_metrology.dec
// @dec-file: manual_examples/07_s2_sparc_and_shedding.dec
// @dec-file: manual_examples/08_s2_awareness_stokes_octants.dec
// @dec-file: manual_examples/09_s2_higgs_and_quarantined_lensing.dec
// @dec-file: manual_examples/10_s4_cycle_shedding_90tick.dec
