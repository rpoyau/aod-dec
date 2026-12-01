use std::fmt;

use crate::bigint::BigInt;
use crate::error::{CoreError, CoreResult};
use crate::trit_int::{swar_unpack_t32, TritInt};

/// Balanced single trit in `{-1, 0, +1}` (`00 = 0`, `01 = +1`, `10 = -1`; `11` rejected).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct T1(i8);

impl T1 {
    pub const NEG: Self = Self(-1);
    pub const ZERO: Self = Self(0);
    pub const POS: Self = Self(1);

    pub fn new(v: i8) -> CoreResult<Self> {
        match v {
            -1 | 0 | 1 => Ok(Self(v)),
            _ => Err(CoreError::DomainError(format!("t1 outside {{-1,0,+1}}: {v}"))),
        }
    }

    pub fn from_bigint(v: &BigInt) -> CoreResult<Self> {
        let n = v
            .to_i64()
            .ok_or_else(|| CoreError::DomainError(format!("t1 outside {{-1,0,+1}}: {v}")))?;
        match n {
            -1 => Ok(Self::NEG),
            0 => Ok(Self::ZERO),
            1 => Ok(Self::POS),
            _ => Err(CoreError::DomainError(format!("t1 outside {{-1,0,+1}}: {v}"))),
        }
    }

    #[inline]
    pub const fn value(self) -> i8 {
        self.0
    }

    /// 2-bit encoding: `0 -> 0b00`, `+1 -> 0b01`, `-1 -> 0b10`.
    #[inline]
    pub const fn pack2(self) -> u8 {
        match self.0 {
            0 => 0,
            1 => 1,
            -1 => 2,
            _ => unreachable!(),
        }
    }

    /// Decode a 2-bit lane, rejecting `0b11` (`3`) or `>= 4`.
    #[inline]
    pub fn unpack2(code: u8) -> CoreResult<Self> {
        match code {
            0 => Ok(Self::ZERO),
            1 => Ok(Self::POS),
            2 => Ok(Self::NEG),
            3 => Err(CoreError::InvalidTritEncoding(3)),
            other => Err(CoreError::InvalidTritEncoding(other)),
        }
    }

    #[inline]
    pub const fn checked_neg(self) -> Self {
        Self(-self.0)
    }

    pub fn checked_add(self, rhs: Self) -> CoreResult<Self> {
        Self::new(self.0 + rhs.0)
    }

    pub fn checked_sub(self, rhs: Self) -> CoreResult<Self> {
        Self::new(self.0 - rhs.0)
    }

    #[inline]
    pub const fn checked_mul(self, rhs: Self) -> CoreResult<Self> {
        Ok(Self(self.0 * rhs.0))
    }

    /// Exact 9-pair idempotent superposition & opposing cancellation (`+1` meets `-1` -> `0`).
    #[inline]
    pub const fn superpose_cancel(self, rhs: Self) -> Self {
        let sum = self.0 + rhs.0;
        if sum > 0 {
            Self::POS
        } else if sum < 0 {
            Self::NEG
        } else {
            Self::ZERO
        }
    }

    pub fn render(self) -> String {
        format!("t1({})", self.0)
    }

    pub fn render_v1(self) -> String {
        self.render()
    }
}

impl fmt::Display for T1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "t1({})", self.0)
    }
}

/// Raw non-arithmetic 8-bit octet (`0x00..=0xFF`) for `bytes`, syscalls, and binary I/O.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct B8(pub u8);

impl B8 {
    pub fn from_int(v: &TritInt) -> CoreResult<Self> {
        let n = v
            .to_u64()
            .ok_or_else(|| CoreError::DomainError(format!("b8 outside 0..=255: {v}")))?;
        if n <= 255 {
            Ok(Self(n as u8))
        } else {
            Err(CoreError::DomainError(format!("b8 outside 0..=255: {v}")))
        }
    }

    #[inline]
    pub const fn value(self) -> u8 {
        self.0
    }

    #[inline]
    pub const fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }

    #[inline]
    pub const fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }

    #[inline]
    pub const fn bitxor(self, rhs: Self) -> Self {
        Self(self.0 ^ rhs.0)
    }

    #[inline]
    pub const fn bitnot(self) -> Self {
        Self(!self.0)
    }

    pub fn checked_shl(self, shift: u32) -> CoreResult<Self> {
        if shift < 8 {
            Ok(Self(self.0 << shift))
        } else {
            Err(CoreError::DomainError(format!(
                "b8 shift count must be in 0..8, got {shift}"
            )))
        }
    }

    pub fn checked_shr(self, shift: u32) -> CoreResult<Self> {
        if shift < 8 {
            Ok(Self(self.0 >> shift))
        } else {
            Err(CoreError::DomainError(format!(
                "b8 shift count must be in 0..8, got {shift}"
            )))
        }
    }

    pub fn render(self) -> String {
        format!("b8(0x{:02x})", self.0)
    }
}

impl fmt::Display for B8 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}

/// Raw non-arithmetic 64-bit hardware register view (`b64`).
///
/// Inspecting an inline 32-trit `int` via `B64::from_trit_int` is a 0-cycle bitcast returning
/// its exact 2-bit-per-trit 64-bit hardware word (`w < 0xC000_0000_0000_0000`), while
/// `B64::to_trit_int` unpacks/validates 32 trits and rejects any `0b11` lane with `InvalidTritEncoding(3)`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct B64(pub u64);

impl B64 {
    #[inline]
    pub const fn new(bits: u64) -> Self {
        Self(bits)
    }

    /// Zero-cost register view of an inline 32-trit `TritInt`.
    /// Rejects spilled `> 32`-trit integers with `Overflow`.
    pub fn from_trit_int(v: &TritInt) -> CoreResult<Self> {
        match v.inline_word() {
            Some(w) => Ok(Self(w)),
            None => Err(CoreError::Overflow(format!(
                "int exceeds 32-trit single-register view for b64: {v}"
            ))),
        }
    }

    /// Construct from an unsigned bit-pattern integer in `0..=u64::MAX` (for `0x`/`0b` literals).
    pub fn from_unsigned_int(v: &TritInt) -> CoreResult<Self> {
        let bits = v
            .to_u64()
            .ok_or_else(|| CoreError::Overflow(format!("b64 unsigned literal out of range: {v}")))?;
        Ok(Self(bits))
    }

    /// Reinterpret a 64-bit word as a 32-trit `TritInt`, rejecting any `0b11` lane!
    pub fn to_trit_int(self) -> CoreResult<TritInt> {
        let _ = swar_unpack_t32(self.0)?;
        TritInt::from_inline_word(self.0)
    }

    #[inline]
    pub const fn value(self) -> u64 {
        self.0
    }

    #[inline]
    pub const fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }

    #[inline]
    pub const fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }

    #[inline]
    pub const fn bitxor(self, rhs: Self) -> Self {
        Self(self.0 ^ rhs.0)
    }

    #[inline]
    pub const fn bitnot(self) -> Self {
        Self(!self.0)
    }

    #[inline]
    pub const fn popcnt(self) -> u32 {
        self.0.count_ones()
    }

    pub fn checked_shl(self, shift: u32) -> CoreResult<Self> {
        if shift < 64 {
            Ok(Self(self.0 << shift))
        } else {
            Err(CoreError::DomainError(format!(
                "b64 shift count must be in 0..64, got {shift}"
            )))
        }
    }

    pub fn checked_shr(self, shift: u32) -> CoreResult<Self> {
        if shift < 64 {
            Ok(Self(self.0 >> shift))
        } else {
            Err(CoreError::DomainError(format!(
                "b64 shift count must be in 0..64, got {shift}"
            )))
        }
    }

    pub fn render(self) -> String {
        format!("b64(0x{:016x})", self.0)
    }
}

impl fmt::Display for B64 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}

/// Finite 4-cube vertex in `Q_4 = {0, ..., 15}`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Q4(u8);

impl Q4 {
    pub fn new(v: u8) -> CoreResult<Self> {
        if v < 16 {
            Ok(Self(v))
        } else {
            Err(CoreError::DomainError(format!("q4 outside 0..15: {v}")))
        }
    }

    pub fn from_bigint(v: &BigInt) -> CoreResult<Self> {
        let n = v
            .to_u64()
            .ok_or_else(|| CoreError::DomainError(format!("q4 outside 0..15: {v}")))?;
        if n < 16 {
            Ok(Self(n as u8))
        } else {
            Err(CoreError::DomainError(format!("q4 outside 0..15: {v}")))
        }
    }

    #[inline]
    pub const fn value(self) -> u8 {
        self.0
    }

    #[inline]
    pub const fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    #[inline]
    pub const fn bitor(self, other: Self) -> Self {
        Self((self.0 | other.0) & 0x0F)
    }

    #[inline]
    pub const fn bitxor(self, other: Self) -> Self {
        Self((self.0 ^ other.0) & 0x0F)
    }

    #[inline]
    pub const fn hamming_distance(self, other: Self) -> u8 {
        (self.0 ^ other.0).count_ones() as u8
    }

    #[inline]
    pub const fn is_hamming1(self, other: Self) -> bool {
        self.hamming_distance(other) == 1
    }

    #[inline]
    pub const fn neighbors(self) -> [Q4; 4] {
        [
            Q4(self.0 ^ 1),
            Q4(self.0 ^ 2),
            Q4(self.0 ^ 4),
            Q4(self.0 ^ 8),
        ]
    }

    pub fn flip_axis(self, axis: u8) -> CoreResult<Q4> {
        if axis < 4 {
            Ok(Q4(self.0 ^ (1u8 << axis)))
        } else {
            Err(CoreError::DomainError(format!(
                "Q4 axis index must be in 0..4, got {axis}"
            )))
        }
    }

    /// Directed non-backtracking hypercube neighbors `(axis, neighbor)`,
    /// omitting `incoming_axis` when `Some(ax)` so paths never immediately invert.
    pub fn nonbacktracking_neighbors(self, incoming_axis: Option<u8>) -> Vec<(u8, Q4)> {
        let mut out = Vec::with_capacity(if incoming_axis.is_some() { 3 } else { 4 });
        for axis in 0..4u8 {
            if incoming_axis == Some(axis) {
                continue;
            }
            out.push((axis, Q4(self.0 ^ (1u8 << axis))));
        }
        out
    }

    pub fn render(self) -> String {
        format!("q4({})", self.0)
    }

    pub fn render_v1(self) -> String {
        self.render()
    }
}

impl fmt::Display for Q4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "q4({})", self.0)
    }
}

/// Retained octal fractal address (`Addr8`), preserving leading zeros so `00_8 != 0_8`.
///
/// Parses `00_8`, `00|-`, and `0o00`; rejects any digit `8` or `9` with `InvalidOctalAnchor`.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Addr8 {
    digits: Vec<u8>,
}

impl Addr8 {
    pub fn from_digits(digits: Vec<u8>) -> CoreResult<Self> {
        if digits.is_empty() {
            return Err(CoreError::InvalidOctalAnchor(
                "octal anchor must have at least one digit".to_string(),
            ));
        }
        for &d in &digits {
            if d >= 8 {
                return Err(CoreError::InvalidOctalAnchor(format!(
                    "non-octal digit {d} in Addr8"
                )));
            }
        }
        Ok(Self { digits })
    }

    /// Parse `00_8`, `00|-`, or `0o00` preserving exact leading-zero digits.
    pub fn parse(s: &str) -> CoreResult<Self> {
        let raw_digits = if let Some(prefix) = s.strip_suffix("_8") {
            prefix
        } else if let Some(prefix) = s.strip_suffix("|-") {
            prefix
        } else if let Some(rest) = s.strip_prefix("0o") {
            rest
        } else {
            return Err(CoreError::InvalidOctalAnchor(format!(
                "expected octal anchor suffix (_8 or |-) or 0o prefix, got {s:?}"
            )));
        }
        ;

        if raw_digits.is_empty() {
            return Err(CoreError::InvalidOctalAnchor(format!(
                "missing octal digits in {s:?}"
            )));
        }

        let mut digits = Vec::with_capacity(raw_digits.len());
        for b in raw_digits.bytes() {
            match b {
                b'0'..=b'7' => digits.push(b - b'0'),
                _ => {
                    return Err(CoreError::InvalidOctalAnchor(format!(
                        "invalid octal digit {:?} in {s:?}",
                        b as char
                    )));
                }
            }
        }
        Ok(Self { digits })
    }

    #[inline]
    pub fn digits(&self) -> &[u8] {
        &self.digits
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.digits.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.digits.is_empty()
    }

    /// First anchor check (`eq:first-anchor`): exact retained primitive `00_8`.
    #[inline]
    pub fn is_first_anchor(&self) -> bool {
        self.digits.as_slice() == [0, 0]
    }

    pub fn to_bigint(&self) -> BigInt {
        let mut acc = BigInt::zero();
        let eight = BigInt::from_u64(8);
        for &d in &self.digits {
            acc = &(&acc * &eight) + &BigInt::from_u64(d as u64);
        }
        acc
    }

    pub fn render(&self) -> String {
        let mut out = String::with_capacity(self.digits.len() + 2);
        for &d in &self.digits {
            out.push((b'0' + d) as char);
        }
        out.push_str("_8");
        out
    }
}

impl fmt::Display for Addr8 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}

/// Canonical ASCII escaping for `bytes` values (`b"..."`).
pub fn render_bytes_literal(bs: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bs.len() + 3);
    out.push_str("b\"");
    for &b in bs {
        match b {
            b'\\' => out.push_str("\\\\"),
            b'"' => out.push_str("\\\""),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            0 => out.push_str("\\0"),
            0x20..=0x7E => out.push(b as char),
            other => {
                let _ = write!(&mut out, "\\x{other:02x}");
            }
        }
    }
    out.push('"');
    out
}

/// 2-bit balanced-ternary lane discriminating `0_D` dwell (`00`) from `0_H` hinge (`11`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(u8)]
pub enum TritLane2 {
    Dwell0 = 0b00,
    Plus1 = 0b01,
    Minus1 = 0b10,
    Hinge0 = 0b11,
}

impl TritLane2 {
    pub const fn from_code_masked(code: u8) -> Self {
        match code & 0b11 {
            0b00 => Self::Dwell0,
            0b01 => Self::Plus1,
            0b10 => Self::Minus1,
            _ => Self::Hinge0,
        }
    }

    pub fn from_code(code: u8) -> CoreResult<Self> {
        if code > 0b11 {
            return Err(CoreError::DomainError(format!(
                "2-bit trit lane code out of range: {code}"
            )));
        }
        Ok(Self::from_code_masked(code))
    }

    #[inline]
    pub const fn code(self) -> u8 {
        self as u8
    }

    #[inline]
    pub const fn signed_val(self) -> i8 {
        match self {
            Self::Plus1 => 1,
            Self::Minus1 => -1,
            Self::Dwell0 | Self::Hinge0 => 0,
        }
    }

    #[inline]
    pub const fn is_structural_hinge(self) -> bool {
        matches!(self, Self::Hinge0)
    }

    /// O(1) chirality negation: swaps `01 <-> 10` while keeping `00` (`0_D`) and `11` (`0_H`) fixed.
    #[inline]
    pub const fn phase_flip(self) -> Self {
        match self {
            Self::Dwell0 => Self::Dwell0,
            Self::Plus1 => Self::Minus1,
            Self::Minus1 => Self::Plus1,
            Self::Hinge0 => Self::Hinge0,
        }
    }
}

/// 4-bit `(lead, lag)` chiral pair nibble covering all 16 2-lane balanced-ternary states.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ChiralPair4(pub u8);

impl ChiralPair4 {
    #[inline]
    pub const fn encode(lead: TritLane2, lag: TritLane2) -> Self {
        Self(((lag.code() & 0b11) << 2) | (lead.code() & 0b11))
    }

    pub fn new(raw: u8) -> CoreResult<Self> {
        if raw >= 16 {
            return Err(CoreError::DomainError(format!(
                "ChiralPair4 value outside 0..15: {raw}"
            )));
        }
        Ok(Self(raw))
    }

    #[inline]
    pub const fn raw(self) -> u8 {
        self.0 & 0x0F
    }

    #[inline]
    pub const fn lead(self) -> TritLane2 {
        TritLane2::from_code_masked(self.0 & 0b11)
    }

    #[inline]
    pub const fn lag(self) -> TritLane2 {
        TritLane2::from_code_masked((self.0 >> 2) & 0b11)
    }

    #[inline]
    pub const fn decode(self) -> (TritLane2, TritLane2) {
        (self.lead(), self.lag())
    }

    #[inline]
    pub const fn delta_chi_lag(self) -> i8 {
        self.lead().signed_val() - self.lag().signed_val()
    }

    #[inline]
    pub const fn net_current(self) -> i8 {
        self.lead().signed_val() + self.lag().signed_val()
    }

    #[inline]
    pub const fn is_chiral_balanced(self) -> bool {
        self.net_current() == 0
    }

    #[inline]
    pub const fn has_hinge(self) -> bool {
        self.lead().is_structural_hinge() || self.lag().is_structural_hinge()
    }

    #[inline]
    pub const fn phase_flip(self) -> Self {
        Self::encode(self.lead().phase_flip(), self.lag().phase_flip())
    }
}

/// Exact non-backtracking Markov occupancy across the 5 Hamming shells `d_H in 0..=4`
/// of the 64-state directed `Q_4` incidence graph `(v, incoming_axis)` after `steps` transitions.
pub fn nonbacktracking_q4_shell_distribution(steps: usize) -> CoreResult<[crate::ratio::Ratio; 5]> {
    use crate::ratio::Ratio;

    if steps == 0 {
        return Ok([
            Ratio::one(),
            Ratio::zero(),
            Ratio::zero(),
            Ratio::zero(),
            Ratio::zero(),
        ]);
    }
    let mut probs = vec![Ratio::zero(); 64];
    let init_w = Ratio::from_i64(1, 4)?;
    for (axis, next_v) in Q4::new(0)?.nonbacktracking_neighbors(None) {
        let idx = ((next_v.value() as usize) << 2) | (axis as usize);
        probs[idx] = init_w.clone();
    }
    let step_w = Ratio::from_i64(1, 3)?;
    for _ in 1..steps {
        let mut next_probs = vec![Ratio::zero(); 64];
        for idx in 0..64usize {
            if probs[idx].is_zero() {
                continue;
            }
            let v = Q4::new((idx >> 2) as u8)?;
            let anc = (idx & 3) as u8;
            let contrib = probs[idx].clone() * step_w.clone();
            for (next_axis, next_v) in v.nonbacktracking_neighbors(Some(anc)) {
                let next_idx = ((next_v.value() as usize) << 2) | (next_axis as usize);
                next_probs[next_idx] = next_probs[next_idx].clone() + contrib.clone();
            }
        }
        probs = next_probs;
    }

    let mut shells = [
        Ratio::zero(),
        Ratio::zero(),
        Ratio::zero(),
        Ratio::zero(),
        Ratio::zero(),
    ];
    for v in 0..16u8 {
        let d_h = (v.count_ones()) as usize;
        let mut mass = Ratio::zero();
        for anc in 0..4usize {
            mass = mass + probs[((v as usize) << 2) | anc].clone();
        }
        shells[d_h] = shells[d_h].clone() + mass;
    }
    Ok(shells)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ratio::Ratio;

    #[test]
    fn chiral_pair4_covers_all_16_states_and_preserves_hinges() {
        for raw in 0..16u8 {
            let pair = ChiralPair4::new(raw).unwrap();
            let flipped = pair.phase_flip();
            assert_eq!(flipped.phase_flip(), pair);
            assert_eq!(flipped.has_hinge(), pair.has_hinge());
            assert_eq!(flipped.net_current(), -pair.net_current());
        }
        let open_duon = ChiralPair4::encode(TritLane2::Dwell0, TritLane2::Hinge0);
        assert!(open_duon.has_hinge());
        assert_eq!(open_duon.phase_flip(), open_duon);

        let seated_duad = ChiralPair4::encode(TritLane2::Plus1, TritLane2::Hinge0);
        assert!(seated_duad.has_hinge());
        assert_eq!(seated_duad.net_current(), 1);
        assert_eq!(seated_duad.phase_flip().net_current(), -1);
    }

    #[test]
    fn nonbacktracking_q4_distribution_exact_shells() {
        let d0 = nonbacktracking_q4_shell_distribution(0).unwrap();
        assert_eq!(d0[0], Ratio::one());

        let d1 = nonbacktracking_q4_shell_distribution(1).unwrap();
        assert_eq!(d1[1], Ratio::one());

        let d3 = nonbacktracking_q4_shell_distribution(3).unwrap();
        assert_eq!(d3[0], Ratio::zero());
        assert_eq!(d3[1], Ratio::from_i64(1, 3).unwrap());
        assert_eq!(d3[2], Ratio::zero());
        assert_eq!(d3[3], Ratio::from_i64(2, 3).unwrap());
        assert_eq!(d3[4], Ratio::zero());

        let d4 = nonbacktracking_q4_shell_distribution(4).unwrap();
        assert_eq!(d4[0], Ratio::from_i64(1, 9).unwrap());
        assert_eq!(d4[1], Ratio::zero());
        assert_eq!(d4[2], Ratio::from_i64(2, 3).unwrap());
        assert_eq!(d4[3], Ratio::zero());
        assert_eq!(d4[4], Ratio::from_i64(2, 9).unwrap());

        let d5 = nonbacktracking_q4_shell_distribution(5).unwrap();
        assert_eq!(d5[0], Ratio::zero());
        assert_eq!(d5[1], Ratio::from_i64(13, 27).unwrap());
        assert_eq!(d5[2], Ratio::zero());
        assert_eq!(d5[3], Ratio::from_i64(14, 27).unwrap());
        assert_eq!(d5[4], Ratio::zero());

        for dist in [&d0, &d1, &d3, &d4, &d5] {
            let sum = dist
                .iter()
                .fold(Ratio::zero(), |acc, x| acc + x.clone());
            assert_eq!(sum, Ratio::one());
        }
    }
}
