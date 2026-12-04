// Pure-vector schematic of self-hosted stage2 2-to-1 tagged num lowering, BigNum spill, TCO, and bump-arena reclamation.
#import "/bindings/aod/aod_schema.typ": *

#let fig-unboxed-pipeline-vs-spill() = {
  set text(size: 7.4pt)
  set par(justify: false, leading: 0.45em)
  aod-flowchart(
    (
      (id: "op", x: 7.35cm, y: 0.8cm, w: 11.4cm, h: 1.35cm, body: [*Sole-Primitive 2-to-1 Balanced-Ternary `num` (`aodc_self.dec`)* \ Low-2-bit tag dispatch: `00` inline int | `01` `0_H` word | `10` reduced ratio | `11` heap `BigNum`]),
      (id: "fast", x: 3.5cm, y: 2.95cm, w: 6.5cm, h: 1.5cm, body: [*Unboxed 31-Trit Fast Path (`00` / `10`)* \ Inline x86-64 GPR arithmetic, `{0,1}` checks, \ constant folding, & Stein GCD reduction]),
      (id: "spill", x: 11.2cm, y: 2.95cm, w: 6.5cm, h: 1.5cm, body: [*Transparent `BigNum` Spill & `0_H` Barrier* \ Seamless promotion (`3^90`, `3^38` Q4) & \ auto-unboxing; fail-closed `0_H` (`01`) traps]),
      (id: "opt", x: 7.35cm, y: 5.15cm, w: 11.6cm, h: 1.4cm, body: [*Phase S4 Native x86-64 Backend Optimizations* \ Self-tail-call `jmp` TCO (`10^6` turns, $O(1)$ stack) | $>6$-arg stack ABI | `arena_mark`/`arena_reset`]),
      (id: "elf", x: 7.35cm, y: 7.25cm, w: 11.6cm, h: 1.35cm, body: [*Static Libc-Free ELF64 Binary (`ldd`: not a dynamic executable)* \ Zero LLVM, zero `libc.so`, zero `libgmp`, zero floats; `SHA256(stage2) == SHA256(stage3)`]),
    ),
    (
      (from: "op", to: "fast"),
      (from: "op", to: "spill"),
      (from: "fast", to: "opt"),
      (from: "spill", to: "opt"),
      (from: "opt", to: "elf"),
    ),
    width: 14.7cm,
    height: 8.15cm,
  )
}
