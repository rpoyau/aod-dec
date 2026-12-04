#import "/bindings/aod/aod_schema.typ": *
#import "/docs/manual/figures/fig_double_slit_delta3.typ": fig-double-slit-delta3
#import "/docs/manual/figures/fig_disk_enclosure.typ": fig-disk-enclosure
#import "/docs/manual/figures/fig_cluster_sadar_shells.typ": fig-cluster-sadar-shells

#let _w = json("/docs/manual/data/selfhost_num_witnesses.json")
#let _cs = _w.cluster_sadar_rc047_to_rc051
#let _hm = _w.heavy_metals_rc052
#let _wrap-gate(s) = raw(s.replace("_", "_\u{200b}"))

= Pure-`num` Standard Library, Executable Manual Fixtures, and Scale-Invariant Cluster SADAR <sec:stdlib>

#aod-paragraph("Setup.")
Eight pure-`num` modules under `stdlib/num/` expose executable AOD Manual calculations through `use stdlib::num::*`,
compiled directly into static libc-free ELF64 executables by `stage2` (#tabref("tab:stdlib-modules")). The six
mathematical modules (`q4`, `wavelet`, `support`, `chamber`, `markov`, `cluster_sadar`) carry zero `aod::sys` and
zero `stdlib::num::text` imports (`aod_audit ... pure_math`). Complete symbol tables extracted automatically by
self-hosted `aod_docgen` appear in #secref("sec:selfhost-num-api") (`q4`..`net`) and #secref("sec:api-reference")
(`cluster_sadar.dec`, the eight self-hosted tools, and all twelve migrated `manual_examples/01..12`).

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
      [`stdlib::num::wavelet`], [`ex/01`, `man/02`], [Coord-0 beats (`61/52`, `137/76`), single-support loop-current `DuadSeat` requiring `0_H`, Balmer ladder (`27/20`, `189/125`, `8/5`), opposing duon superposition retaining standing pressure, and ring shedding surplus.],
      [`stdlib::num::support`], [`man/01, 03, 06`], [Canonical `proton_336` (`Pi=30, RD=61`), `neutron_346` (`Pi=68, RD=137`), `dimon_126` (`Pi=4, RD=9`), counter/co-chiral beats, odd-window shedding audit (`0_H`), and conservative `moving_boundary_step`.],
      [`stdlib::num::chamber`], [`ex/04`, `man/06, 11`], [Pure-math spatial chamber (`Open` / `Reflective`), `0_H` chiral reversals, 0/1/2/4 passive sensors, committed-edge `[num]` passivity, and typed `CrossingEvent` / `BipCertificate` tallies.],
      [`stdlib::num::markov`], [`ex/05`], [Exact 108-trajectory step-4 ensemble identity (`tv = 0`), analytical mixing contraction, and live 4,800-tick non-backtracking $Q_4$ walker (`0` backtracks).],
      [`stdlib::num::text`], [`tools/selfhost/*`, `man/10`], [Float-free `[num]` line/CSV splitting, `parse_decimal_num`, comment stripping, substring search, `MODEL_STATUS_TAG`, and canonical JSON emitters.],
      [`stdlib::num::net`], [`ex/06`, `aod_net_daemon`], [Wire parser (`parse_num_text`, `parse_num_csv`), `DuonicPulse` admission, and sharded `ShardNumTable` over `/net/bus` and `AF_UNIX`.],
      [`stdlib::num::cluster_sadar`], [`man/12`], [Pure-math `RC-047..RC-052` parity: `[num]` lane packets, ordered 3-stage `WalkStep` return detector (`eval_walk_window`), 11-event `1:2` kicks, `BipVisit` & matched-arm verifier (`eval_matched_walk_pair`), H/D/T ladders, `3:4 -> 3:3` decay, Ditrion `RD=21` shells, and heavy-metal (`Xe`, `Yb`, `Pb`, `Po`) FRG + Awareness.],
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
6. *Two-Channel Wavelet Packets, Ordered Walk Return Certification, Outward-Normal `1:2` Kicks, H/D/T Shell
   Ladders, `3:4 -> 3:3` Decay, Rank $r = 1..2$ Shells, and Heavy-Metal FRG + Awareness
   (`12_cluster_sadar_packets_shells.dec`):* Mirrors upstream `RC-047..RC-052` directly in pure-math
   `stdlib/num/cluster_sadar.dec` (`0` `aod::sys`, `0` `text` imports) and populates #tabref("tab:live-cluster-sadar")
   and #figref("fig:cluster-sadar-shells") live from `/docs/manual/data/selfhost_num_witnesses.json`, enforcing
   structural-hinge-safe integer domains via `cs_is_int(x) = (not has_hinge(x)) and (den_part(x) == 1)` (`0_D -> 1`,
   `0_H -> 0`), verifying $Q_4$ Hamming-1 walks, per-step `was_inside` continuity, interval-gap resets, and ordered
   `Outbound -> 0_H -> Reflected` return closure with explicit `prior_origin_established` reclosure accounting
   (#mainequation("main:eq:beat-reclosure"), #mainequation("main:eq:closure-phase-window")) in `eval_walk_window`,
   enforcing period-spaced `BipVisit` traces (`eval_walk_bip_visits`) and full record recomputation in
   `eval_matched_walk_pair` so contradictory `has_observed_after` flags with `post_bips = 0` fail closed, deriving
   closed-window LCM coupled-rotor demos (`385/366` and `27/20`), evaluating rational recurrent FRG ring values
   (#mainequation("main:eq:frg-recurrent-ring-value"), #mainequation("main:eq:frg-identity")) for `Xe-132` (`1404/25`)
   and conditional even--even $""^(176)"Yb" - ""^(174)"Yb"$ shift `102/7129823` while holding $lambda_(cal(Y))$
   (#mainequation("main:eq:frg-value-map")) unbound, distinguishing fixed-species REOS (`eval_single_control_reos`)
   from cross-species differences (`eval_matched_reos_response`), verifying `Po-210` stoichiometric atom balance
   `(84,126,84) -> (82,124,82) + (2,2,0) + (0,0,2)`, and quarantining external `Yb`, `Pb`, and `Po` measurements
   via `HoldGate` (#aod-cite("hellwig-hydrogen-1970, wineland-deuterium-1972, banerjee-yb-2003, moscatelli-pb-1982, kondev-nds-2025, basunia-nds-2014")).

#figure(
  kind: table,
  caption: [Live `stage2`-generated `RC-047..RC-052` witness ledger read directly from `/docs/manual/data/selfhost_num_witnesses.json` (zero hardcoded table cells).],
  block(width: 100%)[
    #set text(size: 7.2pt)
    #set par(justify: false)
    #table(
      columns: (21%, 40%, 39%),
      align: (left, left, left),
      toprule,
      [*Upstream Vector*], [*Exact `stage2` Output*], [*Scope & Provenance Gate*],
      midrule,
      [`RC-047` Two-channel packets ($r=0..3$)], [ratio #raw(_cs.rc047_ratio_r0), $P_"scaled" = #_cs.rc047_p_scaled_r0 .. #_cs.rc047_p_scaled_r3$, duad stand #_cs.rc047_standing_r2, duon stand #_cs.rc047_standing_r3, xings #_cs.f1_boundary_crossings (net #_cs.f1_boundary_signed_net, flip $chi'$=#_cs.f1_hinge_flip_chi_after)], [Seated duads ($E_2^(plus.minus)$) burn optional dwell; open duons ($E_2^0$) retain `0_D`; `cs_is_int` rejects `0_H`; `eval_walk_window` enforces `Outbound -> 0_H -> Reflected`.],
      [`RC-048` 11-event outward-normal kicks], [reflect (#raw(_cs.rc048_reflect_sadar_in), +#raw(_cs.rc048_reflect_sadar_out)), Ly$alpha$ #raw(_cs.rc048_up_kick_ly_alpha), stim #raw(_cs.rc048_down_kick_stim_total), spont `0_H` (+#raw(_cs.rc048_spont_0h_sadar_out), #raw(_cs.rc048_spont_0h_shell_delta)), 2-arm `Op`=#_cs.f2_matched_two_arm_op_e], [Fixed outward normal $hat(n)_"out"$ unifies push--pull signs; `eval_walk_bip_visits` & `eval_matched_walk_pair` enforce arm-consistent `has_observed_after`.],
      [`RC-049` H / D / T shell ladders], [H: RD=#_cs.rc049_protium_rd (Ly$alpha$ #raw(_cs.rc049_protium_ly_alpha), #_cs.rc049_protium_rotor_endo/#_cs.rc049_protium_rotor_exo), D: RD=#_cs.rc049_deuterium_rd (Ly$alpha$ #raw(_cs.rc049_deuterium_ly_alpha), rotor #raw(_cs.rc049_sensor_recurrence_dh)), T: RD=#_cs.rc049_tritium_rd (Ly$alpha$ #raw(_cs.rc049_tritium_ly_alpha))], [Dynamic LCM coupled-rotor demo reduces `385/366`, #text(size: 6.2pt)[#_wrap-gate(_cs.tritium_qext_gate)], #text(size: 6.2pt)[#_wrap-gate(_cs.spin_multiplet_gate)].],
      [`RC-050` `3:4 -> 3:3` decay & stability], [$Delta Pi_"duon" = #_cs.rc050_open_duon_pi$, $Delta R D_"duon" = #_cs.rc050_open_duon_rd$, rotor #raw(_cs.rc050_visible_frac) seated vs #raw(_cs.rc050_open_duon_frac) $E_2^0$, $Q_beta = $ #raw(_cs.rc050_qext_qbeta_mev)], [Matches Tau Stage 2 (`RC-027`); D (`RD=99<137`) fusion-stabilized; T (`RD=167>137`) both channels active.],
      [`RC-051` Conditional rings & orbits], [$C_6..C_(12)$ shed (#_cs.rc051_shed_c6,#_cs.rc051_shed_c7,#_cs.rc051_shed_c8,#_cs.rc051_shed_c9,#_cs.rc051_shed_c10,#_cs.rc051_shed_c11,#_cs.rc051_shed_c12); $(r_"out"/r_"in")^3$: Cassini #raw(_cs.rc051_cassini_r3), C/B #raw(_cs.rc051_saturn_cb_r3), Jup--Sat #raw(_cs.rc051_jup_sat_r3), Nep--Plu #raw(_cs.rc051_nep_plu_r3), Earth--Ven #raw(_cs.rc051_ear_ven_r3)], [Conditional Ditrion (`RD=21`) cadence-shell fixture; Solar O0 gate #text(size: 6.2pt)[#_wrap-gate(_cs.solar_o0_gate)].],
      [`RC-052` Heavy-metal FRG & Awareness], [Xe-132 $T^times$=#raw(_hm.xe132_t_val_recurrent), Yb ($s=#_hm.yb174_outer_seats$): $sigma$=#raw(_hm.yb174_frg_screening), Yb-171 #raw(_hm.yb171_unpaired_34_contrast), Yb(176--174) #raw(_hm.yb_even_176_174_shift), Pb-207 #raw(_hm.pb207_unpaired_34_contrast), Po-210: $X_"shed"=#_hm.po210_x_shedding$, `1:2`=#_hm.po210_boundary_dimons_12], [Occupancy sensitivity `Op`=#_hm.yb174_single_edge_op, occupancy-model REOS (#raw(_hm.single_reos_xe132_l18), #raw(_hm.single_reos_yb174_l20), #raw(_hm.single_reos_pb208_l20), #raw(_hm.single_reos_po210_l20)), #text(size: 6.0pt)[#_wrap-gate(_hm.qext_heavy_observations_gate)].],
      bottomrule,
    )
  ],
)<tab:live-cluster-sadar>

#figure(
  kind: image,
  supplement: [Figure],
  fig-cluster-sadar-shells(),
  caption: [Live pure-vector summary of `RC-049..RC-052` rendered directly from `/docs/manual/data/selfhost_num_witnesses.json`: (a) H/D/T core-dressed Lyman-$alpha$ shifts and 50-microslot `Q4 x mu` rotor splits alongside `3:4 -> 3:3` decay (`19/50` seated vs `31/50` $E_2^0$); (b) conditional Ditrion (`RD=21`) $C_6..C_(12)$ sweep, $r=1..2$ cadence-shell ratios, and `RC-052` heavy-metal (`Yb`, `Pb`, `Po`) FRG screening & ceiling shedding.],
)<fig:cluster-sadar-shells>

#aod-paragraph("Falsification.")
All twelve migrated pure-`num` Manual fixtures (`manual_examples/01..12.dec`) compile via `stage2` into static
libc-free ELF64 executables and are byte-compared against their golden `.stdout` witnesses on every execution
of `tools/selfhost/aod_manual_verify.dec` (`"manual_examples_verified": 12`). Any single-bit drift in
`selfhost_num_witnesses.json` immediately fails `aod_manual_data check` inside `cargo test --workspace --offline`.
