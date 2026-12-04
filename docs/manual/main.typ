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
  #text(size: 11.5pt)[Sole-Primitive 2-to-1 Balanced-Ternary `num` Surface, 3-Stage Fixed Point (`stage2 == stage3`), Scale-Invariant Cluster SADAR, and Live Verification Suite] \
  #v(0.4em)
  #text(size: 10.5pt)[#AODDocumentAuthor --- Self-Hosted Pure-`num` Line (Bound to AOD `v41.02` & `dev` `P16@3a00ddf`)]
]

#v(0.5em)

#aod-noteblock("Scope")[
  This manual documents the downstream executable reference compiler `rpoyau/aod-dec`
  (#aod-cite("aod-main-v41, aod-manual-v41, aod-dev-p9, aod-dev-p10, aod-dev-p11, aod-dev-p12, aod-dev-p13, aod-dev-p14, aod-dev-p15, aod-dev-p16, afc-foundation, general-mechanics-style")).
  Under the pure-`num` foundational surface law, Dec exposes *one sole scalar primitive*: `num`, backed by exact
  2-to-1 balanced-ternary lanes (`00 = 0_D`, `01 = +1`, `10 = -1`, `11 = 0_H` carry-barrier firewall) and lowered
  across four 64-bit word tags (`00` inline 31-trit integer, `01` `0_H`-bearing structural word, `10` reduced
  rational, `11` arbitrary-precision `BigNum` rational), composed exclusively via `[T]`, `struct`, and `enum`.
  Dec eliminates *all* binary or secondary scalar primitives (`bool`, `true`, `false`, `bytes`, `str`, `trit`,
  `t1`, `trit_ratio`, `int`, `ratio`, `b8`, `b64`, `addr8`, `float`) across every active `.dec` source---including
  `self_host/aodc_self.dec` itself. Indicator predicates return strict `{0, 1}` `num` values; text and stream
  buffers are `[num]` sequences, with all host OS octet, ELF64, and `AF_UNIX` encoding/decoding isolated strictly
  inside `aod::sys`. Rust exists exclusively inside the frozen, zero-dependency `#![forbid(unsafe_code)]` Stage-0
  bootstrap crate (`stage0_bootstrap/`) whose sole purpose is compiling `self_host/aodc_self.dec` to `stage1`;
  from `stage2 == stage3` onward, the compiler, all eight pure-`num` standard library modules (`stdlib/num/`),
  transparent chamber and Markovian stochastic engines, scale-invariant cluster SADAR + heavy-metal FRG
  (`RC-047..RC-052`), `aod-net` stream daemon, all twelve Manual fixtures (`manual_examples/01..12`), and all
  verification/audit tools (`tools/selfhost/`) compile and run as standalone static libc-free Linux x86-64 ELF64
  binaries. All chamber apparatus models remain explicitly tagged `DECLARED_SANDBOX_DEC_MODEL_NOT_S3_AUTHENTICATED`,
  and compiler optimization policies remain explicitly tagged `COMPILER_EXECUTION_POLICY_NOT_PHYSICAL_AOD_LAW`.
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
  (PR `#68`), Phase 11 `dev` head `P15@942104c` (PR `#69`), and Phase 12 promotion-remediated `dev` head
  `P16@3a00ddf` (PR `#70`, ordered `Outbound -> 0_H -> Reflected` `RC-047` return certification, per-step
  `was_inside` continuity, explicit reclosure-origin scope, structural-`0_H`-safe `cs_is_int`, and matched-arm
  `WitnessedWalkKickAudit` consistency across `60` golden vectors, `18` sectors, and `161` `manual/data/` files).
  Zero upstream mutations are permitted in `rpoyau/aod`.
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
