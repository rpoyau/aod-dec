#import "/bindings/aod/aod_schema.typ": *

= Pure Balanced-Ternary Dec Language, Hidden Hardware Substrate, and Exact Types <sec:types>

#aod-paragraph("Setup.")
Clean-break Dec replaces imperative branches, loops, mutable bindings, binary integer types, raw bit-word
registers, and IEEE-754 floats with pure signature-matrix `dec` declarations, ternary `mux`/`select`/`gate`
phase gating, multi-arm pattern dispatch, J-style compile-time rank lifting on `[T; N]` and `[T]`,
fold/scan/boundary adverbs (`+/`, `+\`, `∂`, `?>`, `+:`, `*:`), `|>` stream pipelines, bounded
`walk`/`settle`/`fold`/`scan`/`each` combinators, and native sandbox apparatus declarations
(#aod-cite("aod-main-v41, general-mechanics-style")).

Because balanced-ternary arithmetic is *not* a native hardware primitive on commodity binary silicon, Dec
enforces a strict architectural boundary between the *Dec Language Proper* (pure balanced-ternary mathematics
and domain structures) and the *Hidden Compiler/Runtime Hardware Substrate* (#tabref("tab:language-vs-substrate")):
- *Sole Exposed Numeric Primitives (`t1`, `trit`, `trit_ratio`):*
  - `t1`: atomic balanced trit in `{-1t, 0t, +1t}` (`0_H`, `0_D`) returned directly by `<=>`, `sgn`, `signum`, and `superpose_cancel`.
  - `trit`: exact arbitrary-precision balanced-ternary scalar (`0`, `42`, `-9`, `0x48`, `13tr`, `926510094425920`, canonical render plain decimal `42`). All bare integer literals and `tr`-suffixed literals unify on `trit`. Under the hood, values with $|x| <= (3^(32) - 1)/2 = 926510094425920$ stay inline in 1 machine GPR (`i64` 2-bit-per-trit or promoted multi-bit SSA) while larger values spill transparently via tag `0xD000... | handle` to base-$3^(32)$ `BigTrit` limbs.
  - `trit_ratio`: canonical exact balanced-ternary rational (`1/3tr`, `23/50tr`, `p / q` on `trit`, `trit_ratio(p, q)`, canonical render plain fraction `1/100`) with $q > 0$, $gcd(|p|, q) = 1$ via Division-Free Balanced-Ternary Stein GCD, supporting `.num`/`num`, `.den`/`den`, `signum` (returning `t1`), and one-way `qext_from_trit_ratio` into `quarantine Q_ext`.
- *Exact Domain & Aggregate Primitives (`bool`, `null`, `q4`, `addr8`, `support`, `window`, `bytes`, `[T; N]`, `[T]`, `map[K, V]`):*
  - `q4`: exact mathematical 4-cube vertex $Q_4 = \{0, dots.h, 15\}$ (#mainequation("main:eq:atomic-h1")), the *only* type permitting exact 4-cube bitwise algebra (`&`, `|`, `^`, `~`, `bitnot`, `popcnt`, `popcnt_xor`, `is_hamming1`).
  - `addr8`, `support`, `window`: leading-zero-preserving octal address (`00_8 != 0_8`, #mainequation("main:eq:first-anchor")), canonical support forms (`3:3:6`, `1:2:6`, `1:2:9_yro`, `3:3:7_yro`, #mainequation("main:eq:hinge-grammar"), #mainequation("main:eq:odd-support-index"), #maintable("main:tab:cc-families")), and half-open intervals $(u, v]$ with $u < v$ (#mainequation("main:eq:closure-phase"), #mainequation("main:eq:closure-trace"), #mainequation("main:eq:closure-certificate")).
  - `bytes`: immutable opaque byte buffer (`b"..."`, `len`, `slice_bytes`, `concat_bytes`, `sha256_bytes`, `hex_bytes`) whose indexing `raw[i]` returns checked `0..=255` `trit` values.
- *Forbidden Hardware Primitives & Capability-Gated `aod::sys` Serializers:*
  - Binary integer types (`int`, `int8`..`u64`), legacy binary `ratio` (`1/3r`), raw hardware bit words (`b8`, `b64`, `b64_bits`, `u64_int`, `pack`/`unpack`/`pack_ratio`/`pack_trit_ratio`), bitwise shifts (`<<`, `>>`), non-`q4` bitwise masks, and IEEE-754 floats are *completely forbidden* in Dec proper (`HardwarePrimitiveForbidden` / `FloatLiteralForbidden`).
  - Target machine byte emission for self-hosting ELF64 compilation (`octets([trit]) -> bytes`, `push_octet(bytes, trit) -> bytes`, `u16_le_bytes`, `u32_le_bytes`, `i32_le_bytes`, `i64_le_bytes`, alongside `cli_args`, `read_file_bytes`, `write_executable_elf`) is strictly isolated under `aod::sys` (`Effect::SysIo`), allowing `self_host/aodc_self.dec` to self-compile to fixed point with zero binary hardware types.

#figure(
  kind: table,
  caption: [Architectural boundary between the pure balanced-ternary Dec language proper, capability-gated `aod::sys`, and the hidden compiler/JIT hardware substrate.],
  table(
    columns: (auto, auto, 1fr),
    align: (left, left, left),
    toprule,
    [*Architectural Tier*], [*Exposed / Internal Surface*], [*Role & Invariant*],
    midrule,
    [Dec Language Proper (Pure)], [`t1`, `trit`, `trit_ratio`, `bool`, `null`, `q4`, `addr8`, `support`, `window`, `bytes`, `[T; N]`, `[T]`, `map`], [Pure balanced-ternary & exact AOD domain algebra. Zero `int`, `ratio`, `b8`, `b64`, fixed widths, or floats exposed; `q4` is the sole bitwise 4-cube type.],
    [`aod::sys` (`Effect::SysIo`)], [`cli_args`, `read_file_bytes`, `write_executable_elf`, `octets`, `push_octet`, `u16_le_bytes`, `u32_le_bytes`, `i32_le_bytes`, `i64_le_bytes`], [Explicit target byte serialization (`trit -> bytes`) and host file I/O for pure-ternary self-hosting (`self_host/aodc_self.dec`). Forbidden inside `observe` and `quarantine Q_ext`.],
    [Compiler & JIT Substrate (Hidden)], [2-bit SWAR inline `i64`, multi-bit `trit_ssa_promotion`, `%DecRatio` Stein GCD, `BigTrit` spills, 6 ORC LLJIT probes, `RetainedProfile`], [Completely invisible to Dec user code; automatically selects optimal 2+-bit binary lowering on host silicon while preserving bit-exact VM == AOT == JIT parity.],
    bottomrule,
  ),
)<tab:language-vs-substrate>

#aod-paragraph("Derivation.")
Exact rational arithmetic forbids replacing canonical fractions with rounded decimals (`R02` discipline).
In particular, substituting a two-decimal proxy $9/20 = 0.45$ for the exact fraction $23/50 = 0.46$ creates
a nonzero rational residual:
$ 23 / 50 - 9 / 20 = 1 / 100 != 0. $ <eq:r02-exact-gap>

The following executable snippet verifies #eqref("eq:r02-exact-gap"), exercises exact balanced-ternary
negation at the 32-trit inline boundary $-926510094425920$ (automatically lowered to a branchless 2-bit SWAR
lane swap under the hood), and evaluates `stdlib::aod::trit`:

```dec
use stdlib::aod::trit:
    trit_spread, flip_trit_phase, trit_ratio_canonical

dec main() -> trit:
    let r02_tr: trit_ratio = 23/50tr - 9/20tr
    assert r02_tr == 1/100tr and r02_tr.num == 1 and r02_tr.den == 100
    assert trit_ratio_canonical(r02_tr) == 1/100tr
    let neg_lim: trit = -926510094425920
    assert flip_trit_phase(neg_lim) == 926510094425920
    let s: trit_ratio = trit_spread(3, 4)
    assert s == 16/25tr
    let flipped: trit = flip_trit_phase(13)
    assert flipped == -13
    emit r02_tr
    emit s
    emit flipped
    0
```

```dec-expect
1/100
16/25
-13
0
```

Composite aggregates (`[T; N]`, `[T]`, `map[K, V]`, `struct`, `enum`) obey pure immutable value semantics with
static rank lifting and functional copy-on-write updates (`set_at`, `map_put`) across Exact VM, AOT, and ORC LLJIT:

```dec
struct Pair:
    left: trit
    right: trit

dec main() -> trit:
    let a: [trit; 3] = [1, 2, 3]
    let b = set_at(a, 0, 99)
    let lifted = (a + [10, 20, 30]) |> +/
    let p1 = Pair(4, 5)
    let p2 = Pair(77, p1.right)
    assert a[0] == 1 and b[0] == 99 and lifted == 66
    assert p1.left == 4 and p2.left == 77
    emit a[0]
    emit b[0]
    emit p1.left
    emit p2.left
    0
```

```dec-expect
1
99
4
77
0
```

#aod-paragraph("Falsification.")
Any floating-point literal (`1.5`, `5.`, `.5`, `1e3`) is rejected during lexing before typechecking or
code generation, ensuring IEEE-754 approximations never enter native calculations:

```dec-fail FloatLiteralForbidden
dec main() -> trit:
    let bad = 1.5
    0
```

Likewise, any attempt to reference binary hardware integer or bit-word primitives (`int`, `ratio`, `b8`,
`b64`, `1/3r`, `b64_bits`, `<<`, or bitwise operators outside `q4`) in Dec proper fails statically with
`HardwarePrimitiveForbidden` before any IR or machine code is generated:

```dec-fail HardwarePrimitiveForbidden
dec main() -> trit:
    let bad: int = 1
    bad
```

```dec-fail HardwarePrimitiveForbidden
dec main() -> trit:
    let bad = b64(1)
    0
```
