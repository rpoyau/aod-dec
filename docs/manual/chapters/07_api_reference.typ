#import "/bindings/aod/aod_schema.typ": *

= Scale-Invariant Cluster SADAR API, Self-Hosted Tools, and Fixture Index <sec:api-reference>

#aod-paragraph("Setup.")
This chapter documents the `P9@dad6b8b` pure-`num` extension module `stdlib/num/cluster_sadar.dec`
(extracted directly by self-hosted `stage2` `tools/selfhost/aod_docgen.dec`), the eight standalone static
libc-free ELF64 toolchain executables under `tools/selfhost/`, and all twelve migrated pure-`num` Manual
fixtures under `manual_examples/01..12`. The seven core Phase S1--S4 modules (`q4`, `wavelet`, `support`,
`chamber`, `markov`, `text`, `net`) appear verbatim in #secref("sec:selfhost-num-api").

== Module `stdlib/num/cluster_sadar.dec` <sec:num-api-cluster-sadar>

Source SHA-256: `4d236434c6b39907e34e24fea274ea8990b47204a7a23c5612800bec92fc2db4` (11 consts, 2 enums, 8 structs, 28 decs).

#block(width: 100%)[
  #set text(size: 8.1pt)
  #set par(justify: false)
  #table(
    columns: (9%, 29%, 62%),
    align: (left, left, left),
    toprule,
    [*Kind*], [*Symbol*], [*Declaration*],
    midrule,
    [`const`], [`PI_12`], [`const PI_12: num = 4`],
    [`const`], [`RD_12`], [`const RD_12: num = 9`],
    [`const`], [`PI_33`], [`const PI_33: num = 30`],
    [`const`], [`RD_33`], [`const RD_33: num = 61`],
    [`const`], [`PI_34`], [`const PI_34: num = 68`],
    [`const`], [`RD_34`], [`const RD_34: num = 137`],
    [`const`], [`TAU_ROTOR_MICROSLOTS`], [`const TAU_ROTOR_MICROSLOTS: num = 50`],
    [`const`], [`TAU_ROTOR_CAP_4D`], [`const TAU_ROTOR_CAP_4D: num = 200`],
    [`const`], [`GATE_HOLD_SPIN_MULTIPLET`], [`const GATE_HOLD_SPIN_MULTIPLET: bytes = b"HOLD_UNCALIBRATED_Q4_SPIN_MULTIPLET_MAP"`],
    [`const`], [`GATE_HOLD_PRIMARY_SOURCE`], [`const GATE_HOLD_PRIMARY_SOURCE: bytes = b"HOLD_PRIMARY_SOURCE_TRANSCRIPTION"`],
    [`const`], [`GATE_SOLAR_O0_SEPARATE`], [`const GATE_SOLAR_O0_SEPARATE: bytes = b"PRESERVED_SEPARATE_IN_RC040"`],
    [`enum`], [`PacketOutcome`], [`enum PacketOutcome`],
    [`enum`], [`ShellRegime`], [`enum ShellRegime`],
    [`struct`], [`TickInterval`], [`struct TickInterval`],
    [`struct`], [`WaveletPacketAudit`], [`struct WaveletPacketAudit`],
    [`struct`], [`RecipientKickAudit`], [`struct RecipientKickAudit`],
    [`struct`], [`ClusterSadarRecord`], [`struct ClusterSadarRecord`],
    [`struct`], [`InternalLegAudit`], [`struct InternalLegAudit`],
    [`struct`], [`HeavyEnclosureAudit`], [`struct HeavyEnclosureAudit`],
    [`struct`], [`EnclosureParityRow`], [`struct EnclosureParityRow`],
    [`struct`], [`CadenceShellAudit`], [`struct CadenceShellAudit`],
    [`dec`], [`cs_min`], [`dec cs_min(a: num, b: num) -> num`],
    [`dec`], [`cs_max`], [`dec cs_max(a: num, b: num) -> num`],
    [`dec`], [`count_byte_loop`], [`dec count_byte_loop(s: bytes, target: num, pos: num, n: num, acc: num) -> num`],
    [`dec`], [`count_byte`], [`dec count_byte(s: bytes, target: num) -> num`],
    [`dec`], [`raw_tick_sum_loop`], [`dec raw_tick_sum_loop(ivs: [TickInterval], idx: num, n: num, acc: num) -> num`],
    [`dec`], [`tick_in_any_loop`], [`dec tick_in_any_loop(ivs: [TickInterval], t: num, idx: num, n: num) -> bool`],
    [`dec`], [`min_iv_start_loop`], [`dec min_iv_start_loop(ivs: [TickInterval], idx: num, n: num, cur: num) -> num`],
    [`dec`], [`max_iv_end_loop`], [`dec max_iv_end_loop(ivs: [TickInterval], idx: num, n: num, cur: num) -> num`],
    [`dec`], [`count_union_ticks_loop`], [`dec count_union_ticks_loop(ivs: [TickInterval], t: num, hi: num, acc: num) -> num`],
    [`dec`], [`eval_all_scale_packet`], [`dec eval_all_scale_packet(rank: num, symbols: bytes, intervals: [TickInterval], c3: num, c_close: num, p_pair_standing: num, chi_a: num, chi_b: num, scale_factor: num) -> WaveletPacketAudit`],
    [`dec`], [`eval_reflect_kick`], [`dec eval_reflect_kick(shell_m: num, packet_in: num, seat_open: bool, sadar_in: num, chi_before: num) -> RecipientKickAudit`],
    [`dec`], [`eval_up_kick`], [`dec eval_up_kick(shell_m: num, target_n: num, packet_in: num, seat_open: bool, sadar_in: num, chi_before: num) -> RecipientKickAudit`],
    [`dec`], [`eval_down_kick`], [`dec eval_down_kick(shell_m: num, target_n: num, packet_in: num, seat_open: bool, sadar_in: num, chi_before: num) -> RecipientKickAudit`],
    [`dec`], [`eval_chiral_flip_kick`], [`dec eval_chiral_flip_kick(packet_in: num, sadar_in: num, chi_before: num, core_rd: num, carrier_rd: num) -> RecipientKickAudit`],
    [`dec`], [`eval_coord0_cluster`], [`dec eval_coord0_cluster(a: num, b: num, c: num, enclosure_l: num, hinges: num) -> ClusterSadarRecord`],
    [`dec`], [`eval_internal_leg`], [`dec eval_internal_leg(rd_lo: num, rd_hi: num) -> InternalLegAudit`],
    [`dec`], [`gamma_shell`], [`dec gamma_shell(m: num) -> num`],
    [`dec`], [`find_shell_m_loop`], [`dec find_shell_m_loop(z_num: num, m: num) -> num`],
    [`dec`], [`eval_heavy_enclosure`], [`dec eval_heavy_enclosure(z_num: num, n_num: num, e_count: num, a_out: num, b_out: num, c_out: num, l_out: num) -> HeavyEnclosureAudit`],
    [`dec`], [`eval_enclosure_parity_row`], [`dec eval_enclosure_parity_row(l_val: num, c3: num, carrier_rd: num) -> EnclosureParityRow`],
    [`dec`], [`eval_cadence_shell_law`], [`dec eval_cadence_shell_law(rank: num, p_num: num, q_den: num) -> CadenceShellAudit`],
    [`dec`], [`pow10_loop`], [`dec pow10_loop(rem: num, acc: num) -> num`],
    [`dec`], [`parse_digits_loop`], [`dec parse_digits_loop(s: bytes, pos: num, hi: num, acc: num) -> num`],
    [`dec`], [`parse_digits_step`], [`dec parse_digits_step(s: bytes, pos: num, hi: num, acc: num) -> num`],
    [`dec`], [`parse_decimal_num`], [`dec parse_decimal_num(s: bytes) -> num`],
    [`dec`], [`parse_decimal_split`], [`dec parse_decimal_split(s: bytes, start: num, dot: num, n: num) -> num`],
    [`dec`], [`split_csv_fields_loop`], [`dec split_csv_fields_loop(line: bytes, pos: num, n: num, acc: [bytes]) -> [bytes]`],
    [`dec`], [`split_csv_fields`], [`dec split_csv_fields(line: bytes) -> [bytes]`],
    bottomrule,
  )
]

== Self-Hosted Toolchain & Executable Manual Fixture Index <sec:api-tools-and-fixtures>

#figure(
  kind: table,
  caption: [Self-hosted `tools/selfhost/*.dec` binaries and `manual_examples/01..12.dec` pure-`num` fixtures verified by `stage2`.],
  block(width: 100%)[
    #set text(size: 8.4pt)
    #set par(justify: false)
    #table(
      columns: (35%, 65%),
      align: (left, left),
      toprule,
      [*Artifact*], [*Self-Hosted Role*],
      midrule,
      [`tools/selfhost/aod_fmt.dec`], [Idempotent canonical formatter (`check` / `write`) for pure-`num` Dec source.],
      [`tools/selfhost/aod_audit.dec`], [6-hook D.E.C. + `strict_num` static auditor and FIPS 180-4 SHA-256 attestor.],
      [`tools/selfhost/aod_docgen.dec`], [Deterministic Typst API table generator (`check` / `write`) over `stdlib/num/*.dec`.],
      [`tools/selfhost/aod_manual_data.dec`], [Live pure-`num` witness generator emitting `/docs/manual/data/selfhost_num_witnesses.json` (chamber + $Q_4$ Markov + `RC-047..RC-051`).],
      [`tools/selfhost/aod_manual_verify.dec`], [End-to-end `stage2` verifier (`6` S1--S4 witnesses + `12` Manual fixtures + `14` inline & `7` repo negative controls + `10` zero-raster Typst files).],
      [`tools/selfhost/aod_audit_pdf.dec`], [Deterministic double-build PDF SHA-256 matcher and zero-raster `/Subtype /Image` auditor.],
      [`tools/selfhost/aod_net_daemon.dec`], [Pure-`num` `aod-net` stream daemon over `/net/bus` stdio and live `AF_UNIX` sockets.],
      [`tools/selfhost/test_sys_primitives.dec`], [Live `aod::sys` syscall, SHA-256 NIST vector, and framed socket verification suite.],
      [`manual_examples/01..12.dec`], [All `12` pure-`num` Manual fixtures (`01` ledger, `02` wavelets/DFT, `03` double-slit/saddle, `04` 4-cube/disk/moments, `05` conditional SI/`Q_ext`, `06` chamber, `07` SPARC/MAP-21, `08` awareness/Stokes/octants, `09` Higgs/SWELLS, `10` live 90-tick CSV trace, `11` 4-sensor chamber, `12` `RC-047..RC-051` cluster SADAR & shells).],
      bottomrule,
    )
  ],
)<tab:api-module-index>

#aod-paragraph("Falsification.")
Any signature change in `stdlib/num/cluster_sadar.dec` alters its FIPS 180-4 SHA-256 and requires regenerating
this table via `aod_docgen`; any broken fixture in `manual_examples/01..12.dec` or any failure to trap in
`manual_examples/negative_controls/nc01..nc07.dec` fails `aod_manual_verify` inside `cargo test --workspace --offline`.
