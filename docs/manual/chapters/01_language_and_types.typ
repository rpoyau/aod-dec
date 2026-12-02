#import "/bindings/aod/aod_schema.typ": *

= Pure-`num` Dec Language, 2-to-1 Balanced-Ternary Algebra, and Exact Types <sec:types>

#aod-paragraph("Setup.")
Pure-`num` Dec replaces imperative loops, mutable locals, fixed-width binary integer types, raw bit-word
registers, and IEEE-754 floating-point approximations with signature-driven `dec` declarations, lazy phase
selection (`select`), multi-arm pattern dispatch, immutable value aggregates (`struct`, `enum`, `[T]`,
`bytes`), bounded `walk`/`fold` combinators, and tail-recursive self-calls compiled directly to native x86-64
jumps (#aod-cite("aod-main-v41, general-mechanics-style")).

Under the Phase S1--S4 purification contract, Dec enforces a strict boundary between the *Pure-`num` Dec
Language Proper*, capability-gated *`aod::sys`*, and the *Self-Hosted Native x86-64 Substrate*
(#tabref("tab:language-vs-substrate")):
- *Sole Exposed Numeric Primitive (`num`):*
  - Every scalar integer, canonical reduced rational $p/q$, arbitrary-precision `BigNum`, and carry-barrier
    hinge `0_H` unifies onto a single exact type `num` backed by 2-to-1 balanced-ternary lane encoding
    (`00 = 0_D`, `01 = +1`, `10 = -1`, `11 = 0_H`).
  - Inline 31-trit integers and small rationals execute unboxed in x86-64 general-purpose registers (`00` / `01`
    tags); larger exact numerators and denominators (such as $3^(90)$ or the 18-digit MAP-21 variance
    denominator `999998000001000000`) promote transparently to heap-allocated `BigNum` limbs (`10` tag) and
    auto-unbox whenever exact reduction brings the magnitude back inside inline bounds.
  - The structural hinge `0_H` (`11` tag) is strictly distinct from the duon zero `0_D` (`0_H != 0_D`):
    negation preserves `0_H` across chiral polarity flips (`-word` flips $+1 <-> -1$ while preserving `has_hinge`),
    whereas arithmetic absorption (`1 + 0_H`), ordering (`0_H < 1`), and division (`1 / 0_H`, `1 / 0_D`) fail
    closed at runtime (`AssertionFailed`).
- *Exact Domain and Aggregate Types (`bool`, `bytes`, `[T]`, `struct`, `enum`):*
  - `bytes`: immutable octet buffer (`b"..."`, `len`, `slice_bytes`, `concat_bytes`, `sha256_hex`) whose
    indexing `raw[i]` returns checked `0..=255` `num` values.
  - Explicit `: [T]` annotations on list-literal bindings (`let xs: [num] = [...]`) ensure exact heap slice
    typing across `stage2` function calls and `fold`/`walk` combinators.
- *Capability-Gated `aod::sys` and Forbidden Lower Types:*
  - Binary hardware types (`int`, `b8`, `b64`, `float`) and retired lower numeric types (`t1`, `trit`,
    `trit_ratio`, `ratio`) are forbidden in pure-`num` modules and rejected by `aod_audit ... strict_num`.
  - All host filesystem, subprocess, stream socket, byte serialization, and deterministic bump-arena calls
    (`cli_args`, `read_file_bytes`, `write_file_bytes`, `write_stdout_bytes`, `num_to_bytes`, `sha256_hex`,
    `exec_capture`, `exec_status`, `arena_mark`, `arena_reset`, `arena_used_bytes`) reside strictly behind
    `use aod::sys:`.

#figure(
  kind: table,
  caption: [Architectural boundary between pure-`num` Dec proper, capability-gated `aod::sys`, and the self-hosted `stage2` native x86-64 substrate.],
  block(width: 100%)[
    #set text(size: 8.6pt)
    #set par(justify: false)
    #table(
      columns: (22%, 37%, 41%),
      align: (left, left, left),
      toprule,
      [*Architectural Tier*], [*Exposed / Internal Surface*], [*Role & Invariant*],
      midrule,
      [Pure-`num` Dec Proper], [`num` (`0_D`, `0_H`, exact $bb(Z)/bb(Q)$), `bool`, `bytes`, `[T]`, `struct`, `enum`], [Single unified exact numeric type with `barrier_add`, `trit_shift`, `trit_lane`, `has_hinge`, and exact rational `/`. Zero floats, zero binary hardware primitives, zero legacy `trit`/`trit_ratio` coercions.],
      [`aod::sys` Capability Layer], [`cli_args`, `read_file_bytes`, `write_file_bytes`, `write_stdout_bytes`, `sha256_hex`, `exec_capture`, `exec_status`, `arena_mark`, `arena_reset`], [Isolated Linux syscall and memory-reclamation boundary backing self-hosting ELF64 compilation, live CSV/JSON ingestion, and `aod-net` `AF_UNIX` streaming.],
      [`stage2` Native x86-64 Substrate], [Tag-`00`/`01` inline fast paths, `10` `BigNum` spill, `11` `0_H` trap, self-tail-call `jmp`, $>6$-arg stack ABI], [Emits standalone static libc-free Linux x86-64 ELF64 binaries directly from `self_host/aodc_self.dec` without LLVM or C runtime dependencies.],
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
Any floating-point literal (`1.5`), any forbidden hardware type (`: int`, `: b8`, `: b64`, `: float`), any
retired lower numeric annotation (`: trit`, `: t1`, `: trit_ratio`), any imperative keyword (`while`, `fn`,
`mut`), or any tab indentation fails `aod_audit <file> strict_num` immediately. At runtime on `stage2`, any
attempt to divide by `0_D` or `0_H`, add or compare `0_H`, apply `//` to a non-integer rational, or index a
slice by a fraction or `0_H` terminates fail-closed with a nonzero exit code (#secref("sec:firewalls")).
