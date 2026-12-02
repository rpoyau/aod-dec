// Pure-vector schematic of the Phase S1-S4 self-hosted pure-num aod-dec architecture and firewalls.
#import "/bindings/aod/aod_schema.typ": *

#let fig-architecture-firewalls() = {
  set text(size: 7.4pt)
  set par(justify: false, leading: 0.45em)
  aod-flowchart(
    (
      (id: "src", x: 7.35cm, y: 0.8cm, w: 10.2cm, h: 1.35cm, body: [*Pure-`num` Dec Source + `stdlib/num/*.dec` (8 modules)* \ Unified 2-to-1 balanced-ternary `num` (`0_D`, `+1`, `-1`, `0_H`); zero lower primitives]),
      (id: "boot", x: 3.35cm, y: 2.95cm, w: 6.2cm, h: 1.55cm, body: [*Frozen `stage0_bootstrap`* \ `std`-only `#![forbid(unsafe_code)]` Rust \ Compiles `aodc_self.dec` $->$ `stage1`]),
      (id: "self", x: 11.35cm, y: 2.95cm, w: 6.4cm, h: 1.55cm, body: [*3-Stage Fixed Point (`aodc_self.dec`)* \ `stage1` $->$ `stage2` $==$ `stage3` (SHA-256) \ Static libc-free Linux x86-64 ELF64]),
      (id: "aud", x: 3.35cm, y: 5.3cm, w: 6.2cm, h: 1.55cm, body: [*Self-Hosted Firewalls (`tools/selfhost/`)* \ `aod_fmt` | `aod_audit strict_num` \ `aod_docgen` | `aod_audit_pdf`]),
      (id: "sim", x: 11.35cm, y: 5.3cm, w: 6.4cm, h: 1.55cm, body: [*Pure-`num` Engines & Witnesses* \ `chamber` | `markov` | `net` | `cluster_sadar` \ `6` S1--S4 witnesses + `12` Manual fixtures]),
      (id: "out", x: 7.35cm, y: 7.55cm, w: 11.6cm, h: 1.35cm, body: [*Deterministic Typst `0.15.1` Manual + Live `stage2` JSON Witnesses* \ `selfhost_num_witnesses.json` | Zero rasters (`pdfimages == 0`) | `aod-lint --strict`]),
    ),
    (
      (from: "src", to: "boot"),
      (from: "src", to: "self"),
      (from: "boot", to: "self"),
      (from: "self", to: "aud"),
      (from: "self", to: "sim"),
      (from: "aud", to: "out"),
      (from: "sim", to: "out"),
    ),
    width: 14.7cm,
    height: 8.45cm,
  )
}
