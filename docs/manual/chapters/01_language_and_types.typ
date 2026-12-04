#import "/bindings/aod/aod_schema.typ": *

= Pure-`num` Dec Language, 2-to-1 Balanced-Ternary Algebra, and Exact Types <sec:types>

#aod-paragraph("Setup.")
Pure-`num` Dec replaces imperative loops, mutable locals, binary boolean/byte primitives, fixed-width hardware
registers, and IEEE-754 floating-point approximations with signature-driven `dec` declarations, lazy phase
selection (`select`), multi-arm pattern dispatch, immutable value aggregates (`[T]`, `struct`, `enum`), bounded
`walk`/`fold` combinators, and tail-recursive self-calls compiled directly to native x86-64 jumps
(#aod-cite("aod-main-v41, general-mechanics-style")).

Under the pure-`num` foundational surface law, Dec enforces a strict boundary between the *Pure-`num` Dec
Language Proper*, the capability-gated *`aod::sys` Codec Boundary*, and the *Self-Hosted Native x86-64 Substrate*
(#tabref("tab:language-vs-substrate")):
- *Sole Scalar Primitive (`num` --- Zero `bool`, Zero `bytes`):*
  - Every scalar in Dec---single trits (`-1`, `0_D`, `+1`), structural hinges (`0_H`), `{0, 1}` indicator
    predicates (`0` = `0_D`, `1` = `+1`), three-way comparisons (`<=>` in `{-1, 0, +1}`), character scalars,
    arbitrary-precision integers, and canonical reduced rationals $p/q$---lives in one sole primitive type `num`
    backed by 2-to-1 balanced-ternary lane encoding (`00 = 0_D`, `01 = +1`, `10 = -1`, `11 = 0_H`).
  - Inline 31-trit integers (`00` tag) execute unboxed in x86-64 general-purpose registers; `0_H`-bearing
    structural words carry tag `01`; reduced 31-trit rationals carry tag `10`; and larger numerators or
    denominators (such as $3^(90)$ or the 18-digit MAP-21 variance denominator `999998000001000000`) promote
    transparently to heap-allocated `BigNum` rationals (`11` tag) and auto-unbox back to `00` whenever exact
    reduction restores inline integer bounds.
  - The structural hinge `0_H` is strictly distinct from the duon zero `0_D` (`0_H != 0_D`,
    `not structural_eq(0_H, 0_D)`): negation preserves `0_H` across chiral polarity flips (`-word` flips
    $+1 <-> -1$ while preserving `has_hinge`), whereas arithmetic absorption (`1 + 0_H`), ordering (`0_H < 1`),
    and division (`1 / 0_H`, `1 / 0_D`) trap fail-closed at runtime (`AssertionFailed`).
  - Predicates (`==`, `!=`, `<`, `<=`, `>`, `>=`, `has_hinge`, `structural_eq`) return indicator `num` values in
    `{0, 1}`, and `and`, `or`, `not`, `select(cond, a, b)`, `where cond`, and `assert cond` enforce strict
    indicator membership `cond in {0, 1}` fail-closed (trapping on `0_H`, fractions, or non-indicator integers
    such as `2`).
- *Uniform Aggregates (`[T]`, `struct`, `enum`) and `[num]` Text:*
  - Double-quoted literals `"..."` lex directly to `[num]` sequences of character scalars, manipulated uniformly
    by standard `[T]` operations (`len`, `xs[i]`, `push`, `concat`, `slice`, `set_at`, `==`, `!=`, `fold`, `walk`)
    with zero separate `bytes` or `str` primitive type.
- *Capability-Gated `aod::sys` Codec Boundary and Pure-Math Isolation:*
  - All secondary or binary scalar types (`bool`, `true`, `false`, `bytes`, `str`, `b"..."`, `trit`, `t1`,
    `trit_ratio`, `int`, `ratio`, `b8`, `b64`, `addr8`, `float`, `00_8`) are eliminated from Dec and rejected
    lexically across every `.dec` file (including `self_host/aodc_self.dec`) by `aod_audit <file> strict_num`.
  - Host OS octet, ELF64, subprocess, stream socket, and arena calls (`cli_args`, `read_file`, `write_file`,
    `write_stdout`, `read_stdin`, `write_executable_elf`, `num_to_text`, `sha256_hex`, `exec_capture`,
    `exec_status`, `u16_le_nums`..`i64_le_nums`, `arena_mark`, `arena_reset`, `arena_used`) reside strictly
    inside `use aod::sys:`, and all six mathematical stdlib modules pass `aod_audit <file> pure_math` (`0`
    `aod::sys` and `0` `stdlib::num::text` imports).

#figure(
  kind: table,
  caption: [Architectural boundary between pure-`num` Dec proper, the `aod::sys` host codec boundary, and the self-hosted `stage2` native x86-64 substrate.],
  block(width: 100%)[
    #set text(size: 8.6pt)
    #set par(justify: false)
    #table(
      columns: (22%, 37%, 41%),
      align: (left, left, left),
      toprule,
      [*Architectural Tier*], [*Exposed / Internal Surface*], [*Role & Invariant*],
      midrule,
      [Pure-`num` Dec Proper], [`num` (`0_D`, `0_H`, `{0, 1}` indicators, exact $bb(Z)/bb(Q)$) + `[T]`, `struct`, `enum`], [Sole scalar primitive `num` with `barrier_add`, `trit_shift`, `trit_lane`, `has_hinge`, `structural_eq`, and exact `/`. Zero `bool`, zero `bytes`, zero floats, zero binary hardware primitives.],
      [`aod::sys` Codec Layer], [`cli_args`, `read_file`, `write_file`, `write_stdout`, `write_executable_elf`, `num_to_text`, `sha256_hex`, `exec_capture`, `exec_status`, `arena_mark`, `arena_reset`], [Isolated Linux syscall and `[num]` $<->$ OS octet codec boundary backing self-hosting ELF64 emission, live CSV/JSON I/O, and `aod-net` `AF_UNIX` streaming.],
      [`stage2` Native x86-64 Substrate], [`00` inline int, `01` `0_H` word, `10` reduced ratio, `11` `BigNum` spill, self-tail-call `jmp`, $>6$-arg stack ABI], [Emits standalone static libc-free Linux x86-64 ELF64 binaries directly from `self_host/aodc_self.dec` without LLVM or C runtime dependencies.],
      bottomrule,
    )
  ],
)<tab:language-vs-substrate>

#aod-paragraph("Derivation.")
Exact rational arithmetic forbids substituting rounded decimal proxies for canonical fractions (`R02`
discipline). Replacing exact $23/50$ with two-decimal $9/20$ yields the nonzero rational residual verified
in `manual_examples/01_dec_ledger.dec`:
$ 23 / 50 - 9 / 20 = 1 / 100 != 0. $ <eq:r02-exact-gap>

Likewise, chiral-word negation preserves the mediating `0_H` carry-barrier lane across opposing polarity
flips (`stdlib/num/chamber.dec` and `stdlib/num/cluster_sadar.dec`):

```dec
dec main() -> num:
    let r02_gap = (23 / 50) - (9 / 20)
    assert r02_gap == 1 / 100
    let word = barrier_add(1, trit_shift(0_H, 1))
    let flipped = -word
    assert has_hinge(word) and has_hinge(flipped)
    assert trit_lane(word, 0) == 1 and trit_lane(flipped, 0) == -1
    emit r02_gap
    emit trit_lane(flipped, 0)
    0
```

#aod-paragraph("Falsification.")
Any floating-point literal (`1.5`), any non-`num` primitive token (`bool`, `true`, `false`, `bytes`, `str`, `b"`,
`trit`, `t1`, `trit_ratio`, `int`, `ratio`, `b8`, `b64`, `addr8`, `float`, `00_8`), any imperative keyword
(`while`, `fn`, `mut`), or any tab indentation fails `aod_audit <file> strict_num` immediately. At runtime on
`stage2`, any attempt to divide by `0_D` or `0_H`, add or compare `0_H`, pass a non-`{0, 1}` value (`2` or `0_H`)
to `not`/`assert`/`select`, apply `//` to a non-integer rational, or index a slice by a fraction or `0_H`
terminates fail-closed with a nonzero exit code (#secref("sec:firewalls")).
