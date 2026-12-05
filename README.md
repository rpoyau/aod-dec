# `rpoyau/aod-dec` — Frozen Stage-0 Self-Hosting Bootstrap Seed Origin

`rpoyau/aod-dec` is the **minimal, frozen cold-start Stage-0 bootstrap repository** for Declared Edge Computation (`dec`).

## Architectural Division of Ownership

1. **This Repository (`rpoyau/aod-dec` — Cold-Start Trust Root):**
   - Owns **only** `#![forbid(unsafe_code)]`, zero-dependency `stage0_bootstrap/` (~2.5k lines of `std`-only Rust) plus the pure-`num` seed source [`self_host/dec_seed.dec`](self_host/dec_seed.dec) (and preserved read-only historical v1/dev archives under `reference/` and `tests/fixtures/`).
   - Its **sole job** is to evaluate `self_host/dec_seed.dec` into `dec_stage1`, prove the 3-stage self-hosting fixed point `dec_stage1 -> dec_stage2 == dec_stage3`, and emit the standalone, static, libc-free Linux `x86_64` ELF64 seed binary (`dec-seed-linux-x86_64`, `398,396` bytes, SHA-256 `24521063f6fb419df52ae6f80c5cd07de86b9658361ef5c4ae344a1849e2a9c4`).
   - Contains **zero** active domain physics (outside preserved read-only historical v1/dev archives), **zero** isotope/galaxy tables, and **zero** circular commit back-references to `rpoyau/aod`. Any external auditor can reproduce `dec-seed-linux-x86_64` from scratch from human-readable source at any time.

2. **Upstream [`rpoyau/aod`](https://github.com/rpoyau/aod) (`dec/` — Living Self-Hosted Compiler, Manual, & Reference Engine):**
   - Owns the pure self-hosted `dec` compiler (`dec/src/dec.dec`), language & reference engine manual (`dec/docs/`), pure-`num` standard library (`dec/stdlib/`), self-hosted tools (`dec/tools/`), and canonical $\mathrm{A}\Omega\mathrm{D}$ Reference Engine (`dec/engine/`), with **zero Rust and zero Python**.
   - On every build, `rpoyau/aod` takes `dec-seed-linux-x86_64` (pinned one-way by SHA-256), compiles `dec/src/dec.dec -> stage1 -> stage2 -> stage3`, verifies `SHA256(stage2) == SHA256(stage3)`, and executes all scientific verifications natively via `stage2`.

## Reproduce the Stage-0 Seed Fixed Point Offline

```bash
RUSTFLAGS="-D warnings" cargo test --workspace --release --offline
./target/release/stage0_bootstrap bootstrap-verify \
  --emit-stage2 target/dec-seed-linux-x86_64 \
  --json
sha256sum target/dec-seed-linux-x86_64
# 24521063f6fb419df52ae6f80c5cd07de86b9658361ef5c4ae344a1849e2a9c4  target/dec-seed-linux-x86_64
```
