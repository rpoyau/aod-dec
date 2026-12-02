// Pure-vector schematic of the 4-crate aod-dec v2 architecture and 5 compile-time firewalls.
#import "/bindings/aod/aod_schema.typ": *

#let fig-architecture-firewalls() = {
  aod-flowchart(
    (
      (id: "src", x: 7.25cm, y: 0.7cm, w: 7.4cm, h: 1.0cm, body: [*Pure Dec Source + `stdlib/aod/*.dec` (`##!`/`##` docs)* \ Only `t1`/`trit`/`trit_ratio` + `q4`/`addr8`/`bytes`]),
      (id: "chk", x: 7.25cm, y: 2.3cm, w: 8.6cm, h: 1.1cm, body: [*`aodc` Frontend, 5 Firewalls, & `aodc doc` Typst Gen* \ `ReadOnly` | `Q_ext` | `_yro` | Zero HW Primitives | `DecIR`]),
      (id: "vm", x: 2.5cm, y: 4.3cm, w: 4.4cm, h: 1.1cm, body: [*Exact Reference VM* \ `aod-core` `BigTrit`/`TritRatio`]),
      (id: "ir", x: 7.25cm, y: 4.3cm, w: 4.4cm, h: 1.1cm, body: [*LLVM 18 IR Lowering* \ 2+-bit SWAR/SSA + `CodegenPlan`]),
      (id: "rt", x: 12.0cm, y: 4.3cm, w: 4.4cm, h: 1.1cm, body: [*`aod-rt` (`libaod_rt.a`)* \ Safe arena + cold `BigTrit` spills]),
      (id: "aot", x: 4.6cm, y: 6.3cm, w: 4.6cm, h: 1.05cm, body: [*Standalone AOT ELF* \ Zero `libLLVM`/`libpython`/`libgmp`]),
      (id: "jit", x: 9.9cm, y: 6.3cm, w: 4.8cm, h: 1.05cm, body: [*ORC LLJIT + HW Learner* \ 6 live probes + rollback-safe profiles]),
    ),
    (
      (from: "src", to: "chk"),
      (from: "chk", to: "vm"),
      (from: "chk", to: "ir"),
      (from: "ir", to: "rt"),
      (from: "ir", to: "aot"),
      (from: "ir", to: "jit"),
      (from: "rt", to: "aot"),
      (from: "rt", to: "jit"),
    ),
    width: 14.5cm,
    height: 7.2cm,
  )
}
