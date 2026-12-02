#import "/bindings/aod/aod_schema.typ": *
#import "/docs/manual/figures/fig_double_slit_delta3.typ": fig-double-slit-delta3
#import "/docs/manual/figures/fig_disk_enclosure.typ": fig-disk-enclosure
#import "/docs/manual/figures/fig_cluster_sadar_shells.typ": fig-cluster-sadar-shells

#let _w = json("/docs/manual/data/selfhost_num_witnesses.json")
#let _cs = _w.cluster_sadar_rc047_to_rc051
#let _wrap-gate(s) = raw(s.replace("_", "_\u{200b}"))

= Pure-`num` Standard Library, Executable Manual Fixtures, and Scale-Invariant Cluster SADAR <sec:stdlib>

#aod-paragraph("Setup.")
Eight pure-`num` modules under `stdlib/num/` expose executable AOD Manual calculations through `use stdlib::num::*`,
compiled directly into static libc-free ELF64 executables by `stage2` (#tabref("tab:stdlib-modules")).
Complete symbol tables extracted automatically by self-hosted `aod_docgen` appear in #secref("sec:selfhost-num-api")
(the seven core modules `q4`..`net`) and #secref("sec:api-reference") (`cluster_sadar.dec`, the eight self-hosted
tools, and all twelve migrated `manual_examples/01..12`).

#figure(
  kind: table,
  caption: [Pure-`num` standard library modules (`stdlib/num/*.dec`) and live-verified `stage2` Manual fixtures (`ex/*` = `examples/selfhost_num/`, `man/*` = `manual_examples/`).],
  block(width: 100%)[
    #set text(size: 8.2pt)
    #set par(justify: false)
    #table(
      columns: (29%, 19%, 52%),
      align: (left, left, left),
      toprule,
      [*Stdlib Module*], [*Bound Fixtures*], [*Verified Exact Rational & AOD Manual Scope*],
      midrule,
      [`stdlib::num::q4`], [`ex/01..03, 05`], [Exact $Q_4$ 4-cube vertex parity, non-backtracking axis selection, and exact rational step-$N$ Markov occupancy (`step 4`: `1/9`, `2/3`, `2/9`; `step 40` den `3^38`).],
      [`stdlib::num::wavelet`], [`ex/01`, `man/02`], [Coord-0 beats (`61/52`, `137/76`), same-current `DuadSeat` requiring `0_H`, Balmer ladder (`27/20`, `189/125`, `8/5`), opposing duon superposition retaining standing pressure, and ring shedding surplus.],
      [`stdlib::num::support`], [`man/01, 03, 06`], [Canonical `proton_336` (`Pi=30, RD=61`), `neutron_346` (`Pi=68, RD=137`), `dimon_126` (`Pi=4, RD=9`), counter/co-chiral beats, odd-window shedding audit (`0_H`), and conservative `moving_boundary_step`.],
      [`stdlib::num::chamber`], [`ex/04`, `man/06, 11`], [Transparent spatial chamber (`Open` / `Reflective`), `0_H` chiral reversals, 0/1/2/4 concentric passive sensors, BigTrit state digest invariance, and `MODEL_STATUS_TAG`.],
      [`stdlib::num::markov`], [`ex/05`], [Exact 108-trajectory step-4 ensemble identity (`tv = 0`), analytical mixing contraction, and live 4,800-tick non-backtracking $Q_4$ walker (`0` backtracks).],
      [`stdlib::num::text`], [`tools/selfhost/*`, `man/10`], [Zero-float byte/line splitting, comment stripping, substring search, and canonical JSON emitters powering all self-hosted tools.],
      [`stdlib::num::net`], [`ex/06`, `aod_net_daemon`], [Wire parser (`parse_num_bytes`, `parse_num_csv`), `DuonicPulse` admission, and sharded `ShardNumTable` over `/net/bus` and `AF_UNIX`.],
      [`stdlib::num::cluster_sadar`], [`man/10, 12`], [Full `RC-047..RC-051` exact parity: two-channel shed Duad/Duon Wavelet Packets ($r = 0..3$), 10-event `1:2` shell kick/reflect/`0_H` flip/open-duon pass, H/D/T shell ladders, `3:4 -> 3:3` decay & `(19/50, 31/50)` partition, conditional Ditrion `RD=21` rings/orbits, and live decimal CSV parsing.],
      bottomrule,
    )
  ],
)<tab:stdlib-modules>

#aod-paragraph("Derivation.")
All twelve migrated pure-`num` Manual fixtures (`manual_examples/01..12.dec`) bind directly to canonical Main
equations (#aod-cite("aod-manual-v41")) and execute without Rust or floats on `stage2`:
1. *D.E.C. Ledger (`01_dec_ledger.dec`):* Normalized 4-edge kernels, blocked hinge slide `(3/7, 3/7, 1/7)`,
   window-clipped tunnelling `6/7` (#mainequation("main:eq:window-clipped-rho")), SADAR orientation antisymmetry
   `+-4` (#mainequation("main:eq:sadar-orientation-antisymmetry")), `1:2:9_yro` surplus `3`
   (#mainequation("main:eq:shedding-excess")), Tau missing-burden `31/50`, and `R02` gap `1/100`.
2. *Closure Wavelets and Exact Cyclotomic DFT (`02_closure_wavelets.dec`):* 12 Duon variants, same-current
   `0_H` Duad seating (#mainequation("main:eq:duad-same-current")), half-open window deduplication (`3` vs `4`,
   #mainequation("main:eq:wavelet-overlap-dedup")), opposing-current standing retention
   (#mainequation("main:eq:wavelet-cancellation-retention")), 6 recipient stages
   (#mainequation("main:eq:recipient-event-lattice")), and exact $ZZ_(12)$ DFT over $QQ[x]/(x^4 - x^2 + 1)$
   yielding mode `1/4` and Parseval sum `1/4`.
3. *Boundary Currents and Double-Slit Cross-Return (`03_short_window_boundary.dec`):* 11-bin Dimonhexon
   double-slit tally (#mainequation("main:eq:frg-cross-return-contribution"), #mainequation("main:eq:frg-identity"),
   #figref("fig:double-slit-delta3")), short-window clipping (`1:2:7_yro`, `1:2:9_yro`, `1:2:10`), native
   `3:3:7_yro` saddle (`Pi=30, RD=61, P^D=21, Q^D=162, +3/-3`), moving boundary `7`
   (#mainequation("main:eq:moving-boundary")), and Stokes cancellation `0` (#mainequation("main:eq:b-scoped-stokes")).

#figure(
  kind: image,
  supplement: [Figure],
  fig-double-slit-delta3(),
  caption: [Pure-vector plot of the 11-bin Dimonhexon double-slit cross-return fixture loaded directly from `/docs/manual/data/double_slit_delta3.json` and live-verified by pure-`num` `03_short_window_boundary.dec`.],
)<fig:double-slit-delta3>

4. *Cell Measures and Discrete-Law Moments (`04_cell_measures_tesseract.dec`):* 4-cube counts `(16, 32, 24, 8, 1)`,
   quarter-symmetry unit-disk enclosures (#mainsection("main:sec:m3-cells"), #mainequation("main:eq:m3-support-measure"),
   #figref("fig:disk-enclosure")), rectangle swap `10 -> 8 -> 10`, exact discrete-law moments for $T$, $F$,
   $R f$, and $U$ (`1/999998000001000000`, #mainequation("main:eq:m3-finite-law")), and 16-step $Q_4$ transport.

#figure(
  kind: image,
  supplement: [Figure],
  fig-disk-enclosure(),
  caption: [Pure-vector convergence of exact rational unit-disk enclosures $[A_n^-, A_n^+]$ against constant axial perimeter $C_n = 8$, rendered from `/docs/manual/data/disk_enclosure.json`.],
)<fig:disk-enclosure>

5. *Conditional SI Metrology, S2 Sectors, and Live 90-Tick CSV Trace (`05`, `07`--`10`):* Separates native turn
   advances and `prop:m3-atomic-gain` (#mainsection("main:prop:m3-atomic-gain")) from one-way `Q_ext` SI
   comparisons (#aod-cite("hellwig-hydrogen-1970, heavner-nist-f2-2014, bipm-si-2019")). Exercises SPARC G0
   exact bins (`RC-015`/`RC-016`), MAP-21 18-digit exact variance (`RC-024`), Stokes cut (`RC-008`), awareness
   and mindfulness (`RC-009`/`RC-010`), MSB-$x$ vs LSB-$x$ octants (`RC-012`/`RC-013`), two-phase Higgs freeze
   and SWELLS/Tau `UNRESOLVED_PROVENANCE_QUARANTINED` guard (`RC-011`/`RC-020`), and live zero-hardcoding
   ingestion of all 90 ticks from `bindings/aod/s4_fixtures/wavelet_shedding_simulation.csv` inside
   `10_s4_cycle_shedding_90tick.dec` (`ticks=90`, shedding on `29..39`, exact `19:31` outward/local balance).
6. *Two-Channel Wavelet Packets, `1:2` Kicks, H/D/T Shell Ladders, `3:4 -> 3:3` Decay, and Rank $r = 1..2$
   Shells (`12_cluster_sadar_packets_shells.dec`):* Mirrors upstream `RC-047..RC-051` directly in
   `stdlib/num/cluster_sadar.dec` and populates #tabref("tab:live-cluster-sadar") and
   #figref("fig:cluster-sadar-shells") live from `/docs/manual/data/selfhost_num_witnesses.json` (preserving
   `Q_ext` quarantine for Protium #aod-cite("hellwig-hydrogen-1970") and H-referenced Deuterium
   #aod-cite("wineland-deuterium-1972"), `HOLD_PRIMARY_SOURCE_TRANSCRIPTION` for Tritium, and
   `PRESERVED_SEPARATE_IN_RC040` for Solar O0 benchmarks).

#figure(
  kind: table,
  caption: [Live `stage2`-generated `RC-047..RC-051` witness ledger read directly from `/docs/manual/data/selfhost_num_witnesses.json` (zero hardcoded table cells).],
  block(width: 100%)[
    #set text(size: 7.5pt)
    #set par(justify: false)
    #table(
      columns: (21%, 40%, 39%),
      align: (left, left, left),
      toprule,
      [*Upstream Vector*], [*Exact `stage2` Output*], [*Scope & Provenance Gate*],
      midrule,
      [`RC-047` Two-channel packets ($r=0..3$)], [ratio #raw(_cs.rc047_ratio_r0), $P_"scaled" = #_cs.rc047_p_scaled_r0 .. #_cs.rc047_p_scaled_r3$, duad stand #_cs.rc047_standing_r2, duon stand #_cs.rc047_standing_r3], [Seated duads ($E_2^(plus.minus)$) burn optional dwell; open duons ($E_2^0$) keep single `0_D` alongside `0_H`.],
      [`RC-048` 10-event `1:2` kick & pass], [reflect #raw(_cs.rc048_reflect_sadar_out), Ly$alpha$ #raw(_cs.rc048_up_kick_ly_alpha), spont #raw(_cs.rc048_down_kick_spont), stim #raw(_cs.rc048_down_kick_stim_total), maser #raw(_cs.rc048_chiral_flip_maser_out), pass #raw(_cs.rc048_open_duon_pass)], [Zero conservation residual across seated-duad kicks, `0_H` maser flip, and open-duon sensor pass.],
      [`RC-049` H / D / T shell ladders], [H: RD=#_cs.rc049_protium_rd (Ly$alpha$ #raw(_cs.rc049_protium_ly_alpha), #_cs.rc049_protium_rotor_endo/#_cs.rc049_protium_rotor_exo); D: RD=#_cs.rc049_deuterium_rd (Ly$alpha$ #raw(_cs.rc049_deuterium_ly_alpha), #_cs.rc049_deuterium_rotor_endo/#_cs.rc049_deuterium_rotor_exo); T: RD=#_cs.rc049_tritium_rd (Ly$alpha$ #raw(_cs.rc049_tritium_ly_alpha), 2H #raw(_cs.rc049_tritium_2h_ly_alpha))], [Intra-isotope `27/20` invariant; #text(size: 6.4pt)[#_wrap-gate(_cs.tritium_qext_gate)]; #text(size: 6.4pt)[#_wrap-gate(_cs.spin_multiplet_gate)].],
      [`RC-050` `3:4 -> 3:3` decay & stability], [$Delta Pi_"duon" = #_cs.rc050_open_duon_pi$, $Delta R D_"duon" = #_cs.rc050_open_duon_rd$, rotor #raw(_cs.rc050_visible_frac) seated vs #raw(_cs.rc050_open_duon_frac) $E_2^0$, $Q_beta = $ #raw(_cs.rc050_qext_qbeta_mev)], [Matches Tau Stage 2 (`RC-027`); D (`RD=99<137`) fusion-stabilized; T (`RD=167>137`) both channels active.],
      [`RC-051` Conditional rings & orbits], [$C_6..C_(12)$ shed (#_cs.rc051_shed_c6,#_cs.rc051_shed_c7,#_cs.rc051_shed_c8,#_cs.rc051_shed_c9,#_cs.rc051_shed_c10,#_cs.rc051_shed_c11,#_cs.rc051_shed_c12); $(r_"out"/r_"in")^3$: Cassini #raw(_cs.rc051_cassini_r3), C/B #raw(_cs.rc051_saturn_cb_r3), Jup--Sat #raw(_cs.rc051_jup_sat_r3), Nep--Plu #raw(_cs.rc051_nep_plu_r3), Earth--Ven #raw(_cs.rc051_ear_ven_r3)], [Conditional Ditrion (`RD=21`) cadence-shell fixture; Solar O0 gate #text(size: 6.4pt)[#_wrap-gate(_cs.solar_o0_gate)].],
      bottomrule,
    )
  ],
)<tab:live-cluster-sadar>

#figure(
  kind: image,
  supplement: [Figure],
  fig-cluster-sadar-shells(),
  caption: [Live pure-vector summary of `RC-049..RC-051` rendered directly from `/docs/manual/data/selfhost_num_witnesses.json`: (a) H/D/T core-dressed Lyman-$alpha$ shifts and 50-microslot `Q4 x mu` rotor splits alongside `3:4 -> 3:3` decay (`19/50` seated vs `31/50` $E_2^0$); (b) conditional Ditrion (`RD=21`) enclosure sweep ($C_6..C_(12)$) and cadence-shell ratios across Rank $r=1$ rings/moons and Rank $r=2$ star-system orbits.],
)<fig:cluster-sadar-shells>

#aod-paragraph("Falsification.")
All twelve migrated pure-`num` Manual fixtures (`manual_examples/01..12.dec`) compile via `stage2` into static
libc-free ELF64 executables and are byte-compared against their golden `.stdout` witnesses on every execution
of `tools/selfhost/aod_manual_verify.dec` (`"manual_examples_verified": 12`). Any single-bit drift in
`selfhost_num_witnesses.json` immediately fails `aod_manual_data check` inside `cargo test --workspace --offline`.
