// Alpha-Omega Dynamics (AOD) — Self-Hosted Pure-`num` Dec Compiler & Verification Manual (Typst Source)
// Compile from repository root via:
//   typst compile --root . --creation-timestamp 0 docs/manual/main.typ /tmp/aod-dec-manual.pdf

#import "/bindings/aod/aod_schema.typ": *

#show: aod-document.with(
  title: "AOD-DEC: Self-Hosted Pure-num Compiler, Standard Library, and Verification Manual",
  author: AODDocumentAuthor,
  subject: "Self-hosted pure-num 2-to-1 balanced-ternary Dec compiler, frozen Stage-0 bootstrap fixed point, static libc-free ELF64 codegen, scale-invariant cluster SADAR standard library, and zero-hardcoding verification manual",
  keywords: ("AOD", "Dec", "AFC", "exact arithmetic", "balanced ternary", "self-hosting", "ELF64", "Typst"),
  bib-path: "/docs/manual/refs.bib",
  is-manual: true,
  main-registry-path: "/bindings/aod/main_registry.json",
  expected-main-digest: "a05a787d75633c95e09c3b15fa9900a270d4a4bb31418a2423c7e8121fac9289",
)

#align(center)[
  #text(size: 17pt, weight: "bold")[AOD-DEC Self-Hosted Pure-`num` Compiler and Verification Manual] \
  #v(0.35em)
  #text(size: 11.5pt)[2-to-1 Balanced-Ternary `num` Core, 3-Stage Self-Hosting Fixed Point (`stage2 == stage3`), Scale-Invariant Cluster SADAR, and Live Verification Suite] \
  #v(0.4em)
  #text(size: 10.5pt)[#AODDocumentAuthor --- Self-Hosted Pure-`num` Line (Bound to AOD `v41.02` & `dev` `P15@942104c`)]
]

#v(0.5em)

#aod-noteblock("Scope")[
  This manual documents the downstream executable reference compiler `rpoyau/aod-dec`
  (#aod-cite("aod-main-v41, aod-manual-v41, aod-dev-p9, aod-dev-p10, aod-dev-p11, aod-dev-p12, aod-dev-p13, aod-dev-p14, aod-dev-p15, afc-foundation, general-mechanics-style")).
  Under the Phase S1--S4 self-hosting purification contract, the unified `num`-only Dec core exposes *zero*
  binary hardware primitives (`int`, `ratio`, `b8`, `b64`, fixed-width integers, or IEEE-754 floats) and
  collapses lower numeric primitives into a single exact 2-to-1 balanced-ternary rational `num`
  (`00 = 0_D`, `01 = +1`, `10 = -1`, `11 = 0_H` carry-barrier firewall, with automatic arbitrary-precision
  `BigNum` spill and transparent unboxed 31-trit fast paths). Rust exists strictly inside the frozen,
  zero-dependency `#![forbid(unsafe_code)]` Stage-0 bootstrap crate (`stage0_bootstrap/`) whose sole purpose
  is compiling `self_host/aodc_self.dec` to `stage1`; from `stage2 == stage3` onward, the compiler, all eight
  pure-`num` standard library modules (`stdlib/num/`), transparent chamber and Markovian stochastic engines,
  scale-invariant cluster SADAR + heavy-metal FRG (`RC-047..RC-052`), `aod-net` stream daemon, all twelve Manual
  fixtures (`manual_examples/01..12`), and all verification/audit tools (`tools/selfhost/`) compile and run as
  standalone static libc-free Linux x86-64 ELF64 binaries. All target byte, file, and stream I/O primitives
  reside strictly behind `aod::sys`. All chamber apparatus models remain explicitly tagged
  `DECLARED_SANDBOX_DEC_MODEL_NOT_S3_AUTHENTICATED`, and compiler optimization policies remain explicitly
  tagged `COMPILER_EXECUTION_POLICY_NOT_PHYSICAL_AOD_LAW`.
]

#aod-provenance[
  Upstream read-only bindings verified against `SOURCE_BINDING.json`: AOD Main `S0@98ddfa0` (`v41.02`),
  M4 Typst registry `S1b@cea71a7` (`455` pinned vendored Main labels, digest
  `a05a787d75633c95e09c3b15fa9900a270d4a4bb31418a2423c7e8121fac9289`), Stage 2 golden vectors `S2@3122c94`
  (`30` vendored vectors, status `DRAFT_CANDIDATE_UNDER_S2_REVIEW`, PR `#51`), Stage 4 Rust exact-core
  convergence `S4@e013401` (`90`-tick `wavelet_shedding_simulation.csv`, status
  `DRAFT_CANDIDATE_UNDER_S4_REVIEW`, PR `#53`), consolidated `dev` integration head `P8@ec9568b`
  (PRs `#56`--`#57`, `RC-046`), Phase 1--4 `dev` head `P9@dad6b8b` (PRs `#60`--`#63`), Phase 6 remediated
  `dev` head `P10@812d012` (PR `#64`), Phase 7 `dev` head `P11@793df4a` (PR `#65`), Phase 8 `dev` head
  `P12@c76eb5d` (PR `#66`), Phase 9 `dev` head `P13@ea4cca4` (PR `#67`), Phase 10 `dev` head `P14@62b1bbf`
  (PR `#68`), and Phase 11 review-hardened `dev` head `P15@942104c` (PR `#69`, in-window `RC-047` hinge
  presentation and cycle-gap reset, full `Z <= 118` IUPAC validation, total `cs_is_int` predicate, closed-window
  sensor recurrence, and `RG6`/`RG8` vs unbound `RG12` framing across `60` golden vectors, `18` sectors, `161`
  `manual/data/` files). Zero upstream mutations are permitted in `rpoyau/aod`.
]

#outline(title: "Contents", depth: 2)
#pagebreak()

#include "chapters/00_quickstart.typ"
#include "chapters/01_language_and_types.typ"
#include "chapters/02_compile_time_firewalls.typ"
#include "chapters/03_aod_stdlib_and_manual_fixtures.typ"
#include "chapters/04_unbiased_apparatus.typ"
#include "chapters/05_llvm_and_hw_learner.typ"
#include "chapters/06_validation_and_limits.typ"
#include "chapters/07_api_reference.typ"
#include "chapters/08_selfhost_num_api.typ"

#pagebreak()
#aod-render-bibliography(title: "References")
