// Alpha-Omega Dynamics (AOD) — Dec v2 Reference Engine & Manual (M4-Aligned Typst Source)
// Compile from repository root via:
//   typst compile --root . --creation-timestamp 0 docs/manual/main.typ docs/manual/aod-dec-v2-manual.pdf

#import "/bindings/aod/aod_schema.typ": *

#show: aod-document.with(
  title: "AOD-DEC v2: Native Reference Engine, Standard Library, and Verification Manual",
  author: AODDocumentAuthor,
  subject: "Exact pure balanced-ternary Dec compiler, std-only Rust core, LLVM 18 AOT/ORC LLJIT backend, native AOD standard library, and hardware-informed policy learner",
  keywords: ("AOD", "Dec", "AFC", "exact arithmetic", "balanced ternary", "LLVM 18", "ORC LLJIT", "Typst"),
  bib-path: "/docs/manual/refs.bib",
  is-manual: true,
  main-registry-path: "/bindings/aod/main_registry.json",
  expected-main-digest: "a05a787d75633c95e09c3b15fa9900a270d4a4bb31418a2423c7e8121fac9289",
)

#align(center)[
  #text(size: 17pt, weight: "bold")[AOD-DEC v2 Reference Engine and Verification Manual] \
  #v(0.35em)
  #text(size: 11.5pt)[Pure Balanced-Ternary Dec Language, Compile-Time Firewalls, Native Standard Library, LLVM 18 Backend, and Hardware Policy Learner] \
  #v(0.4em)
  #text(size: 10.5pt)[#AODDocumentAuthor --- Release Line `v2/native-reference-engine` (Bound to AOD `v41.02`)]
]

#v(0.5em)

#aod-noteblock("Scope")[
  This manual documents the downstream executable reference compiler `rpoyau/aod-dec`
  (#aod-cite("aod-main-v41, aod-manual-v41, afc-foundation, general-mechanics-style")).
  Under the Phase S1--S3 self-hosting purification contract, the unified `num`-only Dec core exposes *zero*
  binary hardware primitives (`int`, `ratio`, `b8`, `b64`, fixed-width integers, or IEEE-754 floats) and
  collapses lower numeric primitives into a single exact 2-to-1 balanced-ternary rational `num`
  (`00 = 0_D`, `01 = +1`, `10 = -1`, `11 = 0_H` carry-barrier firewall, with automatic arbitrary-precision
  `BigNum` spill and transparent unboxed 31-trit fast paths). Rust exists strictly inside the frozen,
  zero-dependency `#![forbid(unsafe_code)]` Stage-0 bootstrap crate (`stage0_bootstrap/`) whose sole purpose
  is compiling `self_host/aodc_self.dec` to `stage1`; from `stage2 == stage3` onward, the compiler, pure-`num`
  standard library (`stdlib/num/`), transparent chamber & Markovian stochastic engines, `aod-net` stream
  daemon, and all verification/audit tools (`tools/selfhost/`) compile and run as standalone static libc-free
  Linux x86-64 ELF64 binaries. All target byte and stream I/O primitives reside strictly behind `aod::sys`.
  All chamber apparatus models remain explicitly tagged `DECLARED_SANDBOX_DEC_MODEL_NOT_S3_AUTHENTICATED`,
  and compiler optimization policies remain explicitly tagged `COMPILER_EXECUTION_POLICY_NOT_PHYSICAL_AOD_LAW`.
]

#aod-provenance[
  Upstream read-only bindings verified against `SOURCE_BINDING.json`: AOD Main `S0@98ddfa0` (`v41.02`),
  M4 Typst registry `S1b@cea71a7` (`455` Main labels, digest `a05a787d75633c95e09c3b15fa9900a270d4a4bb31418a2423c7e8121fac9289`),
  Stage 2 golden vectors `S2@3122c94` (`30` vendored vectors, status `DRAFT_CANDIDATE_UNDER_S2_REVIEW`, PR `#51`),
  Stage 4 Rust exact-core convergence `S4@e013401` (`90`-tick `wavelet_shedding_simulation.csv`, status
  `DRAFT_CANDIDATE_UNDER_S4_REVIEW`, PR `#53`), and consolidated `dev` integration head `P8@ec9568b`
  (`status: DEV_UNSTABLE_INTEGRATION_HEAD`, PRs `#56`--`#57`, including `RC-046` scale-invariant fractal
  shell and duon-wavelet atlas). Zero upstream mutations are permitted in `rpoyau/aod`.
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
