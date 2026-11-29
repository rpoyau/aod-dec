use aod_core::bigint::BigInt;
use aod_core::error::CoreError;
use aod_core::json::{parse_strict_json, JsonValue};
use aod_core::qext::{parse_decimal_exact, QExtRatio};
use aod_core::ratio::Ratio;
use aod_core::sha256::Sha256;
use aod_core::ternary::{Addr8, B64, B8, Q4, T1};
use aod_core::trit_int::{
    fast_pack_t32, swar_bias, swar_neg, swar_signum, swar_superpose_complete, swar_unpack_t32,
    EVEN_BITS, ODD_BITS, T32_LIMIT, TOP_TAG_MASK,
};

#[test]
fn trit_int_large_arithmetic_floor_division_and_ternary_stein_gcd() {
    let a = BigInt::parse_decimal("1234567890123456789012345678901234567890").unwrap();
    let b = BigInt::parse_decimal("98765432109876543210987654321").unwrap();
    assert!(a.inline_word().is_none(), "40-digit int must spill to BigTrit");
    assert!(b.inline_word().is_none(), "29-digit int must spill to BigTrit");
    let (q, r) = a.div_rem_floor(&b).unwrap();
    assert_eq!(&(&q * &b) + &r, a);
    assert!(!r.is_negative() && r < b);

    // Exact floor // and % sign semantics across all 4 sign quadrants
    let cases = [
        (7, 3, 2, 1),
        (-7, 3, -3, 2),
        (7, -3, -3, -2),
        (-7, -3, 2, -1),
        (6, 3, 2, 0),
        (-6, 3, -2, 0),
        (6, -3, -2, 0),
        (-6, -3, 2, 0),
        (0, 5, 0, 0),
        (0, -5, 0, 0),
    ];
    for (x, y, exp_q, exp_r) in cases {
        let bx = BigInt::from_i64(x);
        let by = BigInt::from_i64(y);
        let (q, r) = bx.div_rem_floor(&by).unwrap();
        assert_eq!(q, BigInt::from_i64(exp_q), "{x} // {y}");
        assert_eq!(r, BigInt::from_i64(exp_r), "{x} % {y}");
    }
    assert_eq!(
        BigInt::from_i64(5).div_rem_floor(&BigInt::zero()),
        Err(CoreError::ZeroDivision)
    );

    // Division-free Ternary Stein GCD, lcm, pow, and 1-op POPCNT is_even parity
    assert_eq!(
        BigInt::from_i64(137).lcm(&BigInt::from_i64(61)),
        BigInt::from_i64(8357)
    );
    assert_eq!(
        BigInt::from_i64(-48).gcd(&BigInt::from_i64(18)),
        BigInt::from_i64(6)
    );
    let three_32 = BigInt::from_u64(3).pow(32);
    assert_eq!(
        three_32,
        BigInt::parse_decimal("1853020188851841").unwrap()
    );
    assert!(!three_32.is_even());
    assert!((&three_32 + &BigInt::one()).is_even());
}

#[test]
fn bigint_nonnegative_bitwise_rejects_negative_operands() {
    let a = BigInt::from_u64(0b1101_0110);
    let b = BigInt::from_u64(0b1011_0011);
    assert_eq!(a.bitand(&b).unwrap(), BigInt::from_u64(0b1001_0010));
    assert_eq!(a.bitor(&b).unwrap(), BigInt::from_u64(0b1111_0111));
    assert_eq!(a.bitxor(&b).unwrap(), BigInt::from_u64(0b0110_0101));
    assert_eq!(BigInt::one().shl(70).unwrap().shr(70).unwrap(), BigInt::one());

    let neg = BigInt::from_i64(-1);
    assert!(matches!(neg.bitand(&a), Err(CoreError::DomainError(_))));
    assert!(matches!(a.bitand(&neg), Err(CoreError::DomainError(_))));
    assert!(matches!(neg.bitor(&a), Err(CoreError::DomainError(_))));
    assert!(matches!(neg.bitxor(&a), Err(CoreError::DomainError(_))));
    assert!(matches!(neg.shl(1), Err(CoreError::DomainError(_))));
    assert!(matches!(neg.shr(1), Err(CoreError::DomainError(_))));
}

#[test]
fn ratio_coupled_trit_words_compact_packing_and_exact_int_conversion() {
    assert_eq!(Ratio::from_i64(4, 1).unwrap().render(), "4/1");
    assert_eq!(Ratio::from_i64(0, 99).unwrap().render(), "0/1");
    assert_eq!(Ratio::from_i64(8, -2).unwrap().render(), "-4/1");
    assert_eq!(Ratio::from_i64(-6, -9).unwrap().render(), "2/3");
    assert_eq!(Ratio::from_i64(1, 0), Err(CoreError::ZeroDivision));

    let r_neg = Ratio::from_i64(-23, 50).unwrap();
    assert_eq!(r_neg.recip().unwrap().render(), "-50/23");
    let cw = r_neg.pack_compact_u64().expect("fits <= 31 combined trits");
    assert!(cw < TOP_TAG_MASK);
    assert_eq!(swar_unpack_t32(cw), Err(CoreError::InvalidTritEncoding(3)));
    assert_eq!(Ratio::unpack_compact_u64(cw).unwrap(), r_neg);

    let exact_int = Ratio::from_i64(12, 3).unwrap();
    assert_eq!(exact_int.to_int_exact().unwrap(), BigInt::from_i64(4));
    let non_int = Ratio::from_i64(7, 3).unwrap();
    assert!(matches!(non_int.to_int_exact(), Err(CoreError::DomainError(_))));

    let big_a = Ratio::from_i64(1, 4_000_000_000).unwrap();
    assert_eq!((&big_a + &big_a).render(), "1/2000000000");
}

#[test]
fn qext_strict_decimal_parser_and_hostile_rejections() {
    assert_eq!(parse_decimal_exact("1.25").unwrap().render_exact(), "5/4");
    assert_eq!(parse_decimal_exact("-0.005").unwrap().render_exact(), "-1/200");
    assert_eq!(parse_decimal_exact("+42").unwrap().render_exact(), "42/1");
    assert_eq!(parse_decimal_exact("0.0000").unwrap().render_exact(), "0/1");

    let lifted = QExtRatio::from_native_frozen(Ratio::from_i64(2, 5).unwrap());
    let sum = lifted.checked_add(&parse_decimal_exact("0.6").unwrap());
    assert_eq!(sum.render_exact(), "1/1");

    for bad in [
        "", " ", " 1.25", "1.25 ", ".5", "5.", "+.5", "-5.", "1e3", "1E-3", "1.5e2", "NaN", "Inf",
        "-Inf", "1_000", "1.2.3", "+", "-",
    ] {
        assert!(
            matches!(parse_decimal_exact(bad), Err(CoreError::InvalidDecimalLiteral(_))),
            "expected strict rejection for {bad:?}"
        );
    }
}

#[test]
fn ternary_t1_trit_boxed_b64_b8_q4_addr8_invariants() {
    assert_eq!(T1::new(-1).unwrap().render(), "t1(-1)");
    assert!(T1::new(2).is_err());
    assert!(T1::POS.checked_add(T1::POS).is_err());
    assert_eq!(T1::POS.superpose_cancel(T1::POS), T1::POS);
    assert_eq!(T1::NEG.superpose_cancel(T1::NEG), T1::NEG);
    assert_eq!(T1::POS.superpose_cancel(T1::NEG), T1::ZERO);

    assert_eq!(T32_LIMIT, 926_510_094_425_920);
    // Inline vs spill boundary at `±T32_LIMIT`
    let pos_lim = BigInt::from_i64(T32_LIMIT);
    let neg_lim = BigInt::from_i64(-T32_LIMIT);
    assert_eq!(pos_lim.inline_word(), Some(EVEN_BITS));
    assert_eq!(neg_lim.inline_word(), Some(ODD_BITS));
    assert_eq!(B64::from_trit_int(&neg_lim).unwrap().value(), 12_297_829_382_473_034_410);
    assert!((&pos_lim + &BigInt::one()).inline_word().is_none());
    assert!((&neg_lim - &BigInt::one()).inline_word().is_none());

    for v in [0i64, 1, -1, 2, -2, 42, -999_999, T32_LIMIT, -T32_LIMIT] {
        let ti = BigInt::from_i64(v);
        let reg = B64::from_trit_int(&ti).unwrap();
        assert!(reg.value() < TOP_TAG_MASK);
        assert_eq!(reg.to_trit_int().unwrap(), ti, "b64 roundtrip failed for {v}");
        let w = fast_pack_t32(v);
        assert_eq!(swar_signum(w) as i64, v.signum());
        assert_eq!(swar_unpack_t32(swar_neg(w)).unwrap(), -v);
    }

    // Monotonic bias comparison & Complete-State superposition
    let w_neg2 = fast_pack_t32(-2);
    let w_pos1 = fast_pack_t32(1);
    assert!(swar_bias(w_neg2) < swar_bias(w_pos1));
    let (canc, coll) = swar_superpose_complete(w_pos1, swar_neg(w_pos1));
    assert_eq!(canc, 0);
    assert_eq!(coll.count_ones(), 1);

    // Hostile 0b11 lane must be rejected with InvalidTritEncoding(3)
    assert_eq!(B64::new(0b11).to_trit_int(), Err(CoreError::InvalidTritEncoding(3)));
    assert_eq!(
        B64::new(3u64 << 62).to_trit_int(),
        Err(CoreError::InvalidTritEncoding(3))
    );

    // B8 raw octet checks
    assert_eq!(B8::from_int(&BigInt::from_i64(255)).unwrap().render(), "b8(0xff)");
    assert!(B8::from_int(&BigInt::from_i64(256)).is_err());
    assert!(B8(1).checked_shl(8).is_err());

    // Q4 Hamming-1 & bitwise
    let q0 = Q4::new(0).unwrap();
    let q1 = Q4::new(1).unwrap();
    let q3 = Q4::new(3).unwrap();
    assert!(q0.is_hamming1(q1));
    assert!(!q0.is_hamming1(q3));
    assert_eq!(q1.bitxor(q3), Q4::new(2).unwrap());
    assert_eq!(q0.hamming_distance(q3), 2);
    assert!(Q4::new(16).is_err());

    // Addr8 leading-zero preservation and octal validation
    let a00 = Addr8::parse("00_8").unwrap();
    let a00_bar = Addr8::parse("00|-").unwrap();
    let a00_oct = Addr8::parse("0o00").unwrap();
    let a0 = Addr8::parse("0_8").unwrap();
    assert_eq!(a00, a00_bar);
    assert_eq!(a00, a00_oct);
    assert_ne!(a00, a0, "00_8 must stay distinct from 0_8");
    assert!(a00.is_first_anchor());
    assert!(!a0.is_first_anchor());
    assert!(matches!(Addr8::parse("08_8"), Err(CoreError::InvalidOctalAnchor(_))));
    assert!(matches!(Addr8::parse("9|-"), Err(CoreError::InvalidOctalAnchor(_))));
    assert!(matches!(Addr8::parse("0o18"), Err(CoreError::InvalidOctalAnchor(_))));
}

#[test]
fn sha256_nist_vectors_and_strict_json_parity() {
    assert_eq!(
        Sha256::digest_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        Sha256::digest_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        Sha256::digest_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );

    assert_eq!(JsonValue::from_str_val("\x00").to_compact_ascii_json(), "\"\\u0000\"");
    assert_eq!(JsonValue::from_str_val("\x7f").to_compact_ascii_json(), "\"\\u007f\"");
    assert_eq!(JsonValue::from_str_val("∂").to_compact_ascii_json(), "\"\\u2202\"");
    assert_eq!(
        JsonValue::from_str_val("😀").to_compact_ascii_json(),
        "\"\\ud83d\\ude00\""
    );

    let huge = BigInt::one().shl(150).unwrap();
    let encoded = format!(
        "{{\"big\":{},\"emoji\":\"\\ud83d\\ude00\",\"u64max\":{}}}",
        huge,
        u64::MAX
    );
    let parsed = parse_strict_json(&encoded).unwrap();
    assert_eq!(parsed.get("big").unwrap().as_int(), Some(&huge));
    assert_eq!(parsed.get("emoji").unwrap().as_str(), Some("😀"));
    assert_eq!(
        parsed.get("u64max").unwrap().as_int(),
        Some(&BigInt::from_u64(u64::MAX))
    );
    assert_eq!(parsed.to_compact_ascii_json(), encoded);

    assert!(matches!(
        parse_strict_json("{\"a\":1,\"a\":2}"),
        Err(CoreError::DuplicateJsonKey(_))
    ));
    assert!(matches!(
        parse_strict_json("{\"x\":1.5}"),
        Err(CoreError::FloatForbidden(_))
    ));
    assert!(matches!(
        parse_strict_json("[1e5]"),
        Err(CoreError::FloatForbidden(_))
    ));
}

#[test]
fn phase_d1_radix_parsers_trit_superpose_cancel_and_bytes_rendering() {
    use aod_core::ternary::render_bytes_literal;

    assert_eq!(
        BigInt::parse_hex_underscored("FF_00").unwrap(),
        BigInt::from_u64(0xFF00)
    );
    assert_eq!(
        BigInt::parse_binary_underscored("1010_0101").unwrap(),
        BigInt::from_u64(0xA5)
    );
    for bad_hex in ["", "_1", "1_", "1__2", "1G"] {
        assert!(BigInt::parse_hex_underscored(bad_hex).is_err());
    }
    for bad_bin in ["", "_0", "0_", "1__0", "102"] {
        assert!(BigInt::parse_binary_underscored(bad_bin).is_err());
    }

    assert_eq!(T1::POS.superpose_cancel(T1::NEG), T1::ZERO);
    assert_eq!(T1::POS.superpose_cancel(T1::POS), T1::POS);
    assert_eq!(T1::NEG.superpose_cancel(T1::NEG), T1::NEG);

    let wave_pos = BigInt::from_i64(1 + 3 + 9);
    let wave_neg = BigInt::from_i64(-1 + 3 - 27);
    assert_eq!(
        wave_pos.superpose_cancel(&wave_neg),
        BigInt::from_i64(-15)
    );

    let spilled_hi = BigInt::from_u64(3).pow(40);
    let spilled_lo = -&spilled_hi;
    assert_eq!(spilled_hi.superpose_cancel(&spilled_lo), BigInt::zero());
    assert_eq!(spilled_hi.superpose_cancel(&spilled_hi), spilled_hi);

    assert_eq!(
        render_bytes_literal(b"A\0\n\r\t\\\"'\xff"),
        "b\"A\\0\\n\\r\\t\\\\\\\"'\\xff\""
    );
}

#[test]
fn phase_d2_checked_pow_bigint_oom_guard_and_ratio_signum() {
    assert_eq!(BigInt::zero().checked_pow(0).unwrap(), BigInt::one());
    assert_eq!(BigInt::zero().checked_pow(7).unwrap(), BigInt::zero());
    assert_eq!(
        BigInt::from_i64(-3).checked_pow(3).unwrap(),
        BigInt::from_i64(-27)
    );
    assert_eq!(
        BigInt::from_i64(-3).checked_pow(4).unwrap(),
        BigInt::from_i64(81)
    );
    assert_eq!(
        BigInt::from_i64(-1)
            .checked_pow_bigint(&BigInt::from_i64(65_536))
            .unwrap(),
        BigInt::one()
    );
    assert!(matches!(
        BigInt::from_i64(2).checked_pow(65_537),
        Err(CoreError::Overflow(_))
    ));
    assert!(matches!(
        BigInt::from_i64(2).checked_pow_bigint(&BigInt::from_i64(65_537)),
        Err(CoreError::Overflow(_))
    ));
    assert!(matches!(
        BigInt::from_i64(2).checked_pow_bigint(&BigInt::from_i64(-1)),
        Err(CoreError::DomainError(_))
    ));

    // P1-6 OOM guard: 10^65536 (~217,706 bits) fits under 1M bits, while pow(pow(10, 65536), 65536) traps immediately!
    let ten_pow = BigInt::from_i64(10)
        .checked_pow_bigint(&BigInt::from_i64(65_536))
        .unwrap();
    assert!(ten_pow.bit_len() > 200_000 && ten_pow.bit_len() <= BigInt::MAX_POW_BITS);
    assert!(matches!(
        ten_pow.checked_pow_bigint(&BigInt::from_i64(65_536)),
        Err(CoreError::Overflow(_))
    ));

    let r = Ratio::from_i64(2, 3).unwrap();
    assert_eq!(r.checked_pow(0).unwrap(), Ratio::one());
    assert_eq!(Ratio::zero().checked_pow(0).unwrap(), Ratio::one());
    assert_eq!(Ratio::zero().checked_pow(5).unwrap(), Ratio::zero());
    assert_eq!(
        r.checked_pow_bigint(&BigInt::from_i64(3)).unwrap(),
        Ratio::from_i64(8, 27).unwrap()
    );
    assert_eq!(
        (-&r).checked_pow_bigint(&BigInt::from_i64(3)).unwrap(),
        Ratio::from_i64(-8, 27).unwrap()
    );
    assert!(matches!(
        r.checked_pow(65_537),
        Err(CoreError::Overflow(_))
    ));
    assert!(matches!(
        r.checked_pow_bigint(&BigInt::from_i64(65_537)),
        Err(CoreError::Overflow(_))
    ));
    assert!(matches!(
        r.checked_pow_bigint(&BigInt::from_i64(-1)),
        Err(CoreError::DomainError(_))
    ));
    let r_ten_third = Ratio::from_i64(10, 3)
        .unwrap()
        .checked_pow_bigint(&BigInt::from_i64(65_536))
        .unwrap();
    assert!(matches!(
        r_ten_third.checked_pow_bigint(&BigInt::from_i64(65_536)),
        Err(CoreError::Overflow(_))
    ));

    assert_eq!(Ratio::from_i64(-3, 4).unwrap().signum(), T1::NEG);
    assert_eq!(Ratio::zero().signum(), T1::ZERO);
    assert_eq!(Ratio::from_i64(5, 2).unwrap().signum(), T1::POS);
}

#[test]
fn trit_ratio_balanced_ternary_stein_gcd_and_compact_pack() {
    use aod_core::ratio::TritRatio;
    use aod_core::trit_int::TritInt;

    // Canonical reduction via balanced-ternary Stein GCD (including powers of 3 and negative den)
    let a = TritRatio::new(TritInt::from_i64(54), TritInt::from_i64(-81)).unwrap();
    assert_eq!(a.render(), "-2/3tr");
    assert_eq!(a.num(), &TritInt::from_i64(-2));
    assert_eq!(a.den(), &TritInt::from_i64(3));
    assert_eq!(a.signum(), T1::NEG);
    assert_eq!(a.abs().render(), "2/3tr");
    assert_eq!(a.recip().unwrap().render(), "-3/2tr");

    // Exact arithmetic & R02 gap
    let gap = TritRatio::from_i64(23, 50).unwrap() - TritRatio::from_i64(9, 20).unwrap();
    assert_eq!(gap, TritRatio::from_i64(1, 100).unwrap());
    assert_eq!(gap.render(), "1/100tr");
    assert_eq!(
        (TritRatio::from_i64(1, 3).unwrap() + TritRatio::from_i64(1, 6).unwrap()).render(),
        "1/2tr"
    );
    assert_eq!(
        TritRatio::from_i64(2, 3)
            .unwrap()
            .checked_div(&TritRatio::from_i64(4, 9).unwrap())
            .unwrap()
            .render(),
        "3/2tr"
    );
    assert!(TritRatio::one().checked_div(&TritRatio::zero()).is_err());

    // Compact 1-word [num][11][den] packing round-trip
    let packed = gap.pack_compact_u64().expect("1/100tr fits in 1 word");
    assert!(packed < TOP_TAG_MASK);
    assert_eq!(TritRatio::unpack_compact_u64(packed).unwrap(), gap);

    // Multi-limb BigTrit spill path (> T32_LIMIT)
    let big_n = TritInt::from_i64(T32_LIMIT) + TritInt::from_i64(100);
    let big_d = TritInt::from_i64(3);
    let big_r = TritRatio::new(&big_n * &big_d, TritInt::from_i64(9)).unwrap();
    assert_eq!(big_r.num(), &big_n);
    assert_eq!(big_r.den(), &big_d);
    assert!(big_r.inline_words().is_none());
    assert_eq!(
        big_r
            .checked_pow_trit(&TritInt::from_i64(2))
            .unwrap()
            .den(),
        &TritInt::from_i64(9)
    );
    assert_eq!(
        TritRatio::from_trit(big_n.clone()).to_trit_exact().unwrap(),
        big_n
    );
    assert!(big_r.to_trit_exact().is_err());

    // Regression: inline Stein GCD when va > T32_LIMIT/2 and vb > T32_LIMIT/2 with opposite low trits
    // (va + vb > T32_LIMIT must divide by 3 prior to fast_pack_t32 without panicking or corrupting).
    let near_a = TritInt::from_i64(T32_LIMIT - 2);
    let near_b = TritInt::from_i64(T32_LIMIT - 3);
    assert_eq!(near_a.gcd(&near_b), TritInt::from_i64(1));
    let common = TritInt::from_i64(7);
    let m1 = TritInt::from_i64(((T32_LIMIT / 7) - 1) * 7);
    let m2 = TritInt::from_i64(((T32_LIMIT / 7) - 2) * 7);
    assert_eq!(m1.gcd(&m2), common);
    let red = TritRatio::new(m1, m2).unwrap();
    assert_eq!(red.num(), &TritInt::from_i64((T32_LIMIT / 7) - 1));
    assert_eq!(red.den(), &TritInt::from_i64((T32_LIMIT / 7) - 2));
}


