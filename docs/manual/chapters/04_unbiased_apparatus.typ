#import "/bindings/aod/aod_schema.typ": *
#import "/docs/manual/figures/fig_sandbox_chamber_schematic.typ": fig-sandbox-chamber-schematic

#let _w = json("/docs/manual/data/selfhost_num_witnesses.json")
#let _op = _w.chamber_open_24
#let _rf = _w.chamber_reflective_48
#let _mk = _w.markov_q4

= Transparent Pure-`num` Chamber Apparatus and Markovian Convergence <sec:apparatus>

#aod-paragraph("Setup.")
To eliminate every hidden Rust simulation path outside the frozen Stage-0 bootstrap (`stage0_bootstrap/`),
the entire spatial chamber stepper, 2-to-1 `0_H` chiral reversal engine, moving-boundary shedding law
(#mainequation("main:eq:moving-boundary")), passive zero-back-reaction observer suite, BigTrit state digest,
and non-backtracking $Q_4$ Markovian convergence auditor are implemented transparently in pure-`num` Dec
(`stdlib/num/chamber.dec` and `stdlib/num/markov.dec`) and compiled directly to static libc-free Linux x86-64
ELF64 executables by `stage2` (#mainsection("main:sec:afc-stokes-seed"), #mainequation("main:eq:hinge-saturation"),
#mainequation("main:eq:burden-overhang"), #mainequation("main:eq:closure-residual"), #aod-cite("nist-fips-180-4")).

#aod-noteblock("Model Provenance")[
  Every `ChamberState` executed by `stdlib::num::chamber` carries the explicit tag
  #raw(_w.model_status) and runs strictly in pure-`num` immutable value semantics with zero hardcoded physical
  outcome targets (#mainsection("main:sec:awareness-learning")).
]

#aod-paragraph("Derivation.")
The transparent chamber fixtures (`examples/selfhost_num/04_transparent_chamber_and_observers.dec`,
`manual_examples/06_unbiased_chamber_sandbox.dec`, and `manual_examples/11_apparatus_opposing_sensors.dec`)
evolve two opposing `3:3:6` supports (`proton_336()`) across `Open` (#_op.ticks ticks in `Box3(0..64)^3`)
and `Reflective` (#_rf.ticks ticks in `Box3(20..44)^3`) cavities under `0`, `1`, `2`, and `4` concentric
passive `SensorRegion` observers (#figref("fig:sandbox-chamber")). Replaying the exact same walk in
`run_chamber_committed_edges` with inline boundary-crossing tracing enabled versus disabled (`F4`) yields
byte-for-byte identical committed carrier edges and identical BigTrit digests (#_op.observer_back_reaction_bytes
bytes of drift), while exporting ordered `crossing_events` and `bip_certificates` traces (`in`=#_op.inward_crossings,
`out`=#_op.outward_crossings, `net`=#_op.signed_net_crossings, and `bips`=#_op.certified_bips across `s_core`,
with `0` crossings and `0` bips on unvisited sensors, `F1`).

#figure(
  kind: image,
  supplement: [Figure],
  fig-sandbox-chamber-schematic(),
  caption: [Transparent pure-`num` opposing `3:3:6` spatial chamber and concentric passive observer boundary, populated live from `/docs/manual/data/selfhost_num_witnesses.json`.],
)<fig:sandbox-chamber>

#figure(
  kind: table,
  caption: [Live `stage2`-generated chamber, committed-edge passivity, and $Q_4$ Markovian convergence metrics read directly from `/docs/manual/data/selfhost_num_witnesses.json`.],
  block(width: 100%)[
    #set text(size: 8.0pt)
    #set par(justify: false)
    #table(
      columns: (23%, 43%, 34%),
      align: (left, left, left),
      toprule,
      [*Witness Run (`stage2`)*], [*Live Exact Value*], [*Verified Invariant*],
      midrule,
      [`Open` cavity (#_op.ticks ticks)], [xings (#_op.inward_crossings in, #_op.outward_crossings out, net #_op.signed_net_crossings, bips #_op.certified_bips), digest=#raw(_op.state_digest)], [Byte-identical committed edges (`trace_on == trace_off`), #_op.observer_back_reaction_bytes bytes drift, #_op.backtrack_violations backtracks.],
      [`Reflective` cavity (#_rf.ticks ticks)], [returns=#_rf.returns, hinges=#_rf.hinges, xings (#_rf.inward_crossings in, #_rf.outward_crossings out, bips #_rf.certified_bips), digest=#raw(_rf.state_digest)], [Byte-identical committed edges (`trace_on == trace_off`), `0_H` hinges intact, #_rf.backtrack_violations backtracks.],
      [$Q_4$ exact step-4 & step-40], [`p0`=#raw(_mk.step4_p0), `p2`=#raw(_mk.step4_p2), `p4`=#raw(_mk.step4_p4); `tv_4`=#raw(_mk.analytical_tv_step4), `tv_10`=#raw(_mk.analytical_tv_step10)], [108-trajectory step-4 ensemble matches analytical distribution identically (`tv = 0`); step-40 denominator $= 3^(38)$.],
      [$Q_4$ stochastic (#_mk.stochastic_steps ticks)], [closures=#_mk.stochastic_closures, `tv`=#raw(_mk.stochastic_tv_4800), `p0`=#raw(_mk.stochastic_p0_4800), `p2`=#raw(_mk.stochastic_p2_4800), `p4`=#raw(_mk.stochastic_p4_4800)], [Zero backtracks (#_mk.stochastic_backtracks) with monotonic mixing toward exact stationary distribution.],
      bottomrule,
    )
  ],
)<tab:selfhost-num-witnesses>

All six Phase S1--S4 standalone witnesses under `examples/selfhost_num/01..06.dec` (covering Coord-0 beats
#raw(_w.coord0_alpha_beat) and #raw(_w.coord0_mu_beat), Balmer ladder #raw(_w.balmer_4_to_2) and
#raw(_w.balmer_5_to_2), multi-limb `BigNum` `3^90` spill/unbox, multi-file diamond `use` DAGs, transparent
chambers, Markov convergence, and Phase S4 TCO / bump-arena reclamation) are live-verified on every test run.

#aod-paragraph("Falsification.")
Any observer side effect altering committed carrier edges (`e_on.committed_edges != e_off.committed_edges`),
carrier coordinates, shedding counts, `0_H` lanes, or BigTrit digests, or any non-zero backtrack count in
`stdlib::num::chamber` or `stdlib::num::markov`, immediately fails `aod_manual_data check` and `aod_manual_verify`.
