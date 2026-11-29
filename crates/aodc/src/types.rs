use std::fmt;

use crate::ast::TypeExpr;
use crate::diagnostics::{DecResult, Diagnostic, DiagnosticCode};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Effect {
    PureNative,
    ReadOnlyObserver,
    ChamberMut,
    QExt,
    SysIo,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Type {
    Unit,
    Null,
    Int,
    /// Software-layer arbitrary-precision balanced-ternary scalar (`trit`: 32-trit SWAR `u64` + `BigTrit` spill).
    Trit,
    Bool,
    T1,
    B8,
    B64,
    Bytes,
    Q4,
    Ratio,
    /// Software-layer exact balanced-ternary rational (`trit_ratio`: canonical `{ num: trit, den: trit }`).
    TritRatio,
    Addr8,
    Support,
    Window,
    Range,
    Box3,
    Trace,
    Fusion,
    Coupling,
    Wavelet,
    ScopeMap,
    ShedWitness,
    RecipientOutcome,
    CadenceAssociation,
    ChamberView,
    SimResult,
    Struct { module: String, name: String },
    Enum { module: String, name: String },
    Array(Box<Type>, usize),
    List(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Tuple(Vec<Type>),
    ReadOnly(Box<Type>),
    QExt(Box<Type>),
    /// Internal wildcard for empty list/map literals unified by context annotations.
    Unknown,
}

impl Type {
    /// Pure-wave Dec has eliminated `Type::Str` completely (`false` for all types).
    pub const fn contains_str(&self) -> bool {
        false
    }

    /// True iff `self` belongs to the hidden binary hardware primitive layer (`b8`, `b64`, `int`, `ratio`)
    /// that is never exposed in the Dec language proper.
    pub const fn is_hardware_primitive(&self) -> bool {
        matches!(self, Type::B8 | Type::B64 | Type::Int | Type::Ratio)
    }

    /// True iff `self` belongs to the balanced-ternary numeric layer (`t1`, `trit`, `trit_ratio`).
    pub const fn is_ternary_layer(&self) -> bool {
        matches!(self, Type::T1 | Type::Trit | Type::TritRatio)
    }

    /// Exact numeric arithmetic types in the Dec language proper (`t1`, `trit`, `trit_ratio`).
    pub fn is_numeric(&self) -> bool {
        matches!(self, Type::Trit | Type::T1 | Type::TritRatio)
    }

    /// Totally-ordered scalar types supporting `<`, `<=`, `>`, `>=`, `<=>`, `min`, `max`.
    pub fn is_ordered(&self) -> bool {
        matches!(
            self,
            Type::Trit | Type::T1 | Type::TritRatio | Type::Q4 | Type::Bytes | Type::Addr8
        )
    }

    /// Exact finite 4-cube vertex type (`q4`) supporting hypercube `^`, `&`, `|`, `~`.
    pub fn is_bitwise(&self) -> bool {
        matches!(self, Type::Q4)
    }

    pub fn is_qext(&self) -> bool {
        match self {
            Type::QExt(_) => true,
            Type::Array(inner, _) | Type::List(inner) | Type::ReadOnly(inner) => inner.is_qext(),
            Type::Map(k, v) => k.is_qext() || v.is_qext(),
            Type::Tuple(elems) => elems.iter().any(Type::is_qext),
            _ => false,
        }
    }

    /// Deterministic orderable key types supported in `map[K, V]`.
    pub fn is_map_key(&self) -> bool {
        match self {
            Type::Null
            | Type::Trit
            | Type::Bool
            | Type::T1
            | Type::Bytes
            | Type::Q4
            | Type::TritRatio
            | Type::Addr8
            | Type::Support
            | Type::Enum { .. } => true,
            Type::Array(inner, _) => inner.is_map_key(),
            Type::Tuple(elems) => elems.iter().all(Type::is_map_key),
            _ => false,
        }
    }

    /// Composite/container types that propagate `ReadOnly<...>` when accessed through a read-only view.
    /// Zero-payload `<builtin>` status/stage enums (`ModelStatus`, `RecipientStage`) are scalar-like
    /// and never require `ReadOnly<...>` wrapping (`[P0-2]`).
    pub fn needs_readonly_propagation(&self) -> bool {
        match self {
            Type::Enum { module, .. } if module == BUILTIN_MOD => false,
            Type::List(_)
            | Type::Array(_, _)
            | Type::Map(_, _)
            | Type::Struct { .. }
            | Type::Enum { .. }
            | Type::Tuple(_)
            | Type::ChamberView
            | Type::SimResult => true,
            _ => false,
        }
    }

    pub fn is_read_only(&self) -> bool {
        matches!(self, Type::ReadOnly(_))
    }

    pub fn unwrap_read_only(&self) -> &Type {
        match self {
            Type::ReadOnly(inner) => inner.unwrap_read_only(),
            other => other,
        }
    }

    pub fn wrap_read_only(self) -> Type {
        match self {
            Type::ReadOnly(_) => self,
            other => Type::ReadOnly(Box::new(other)),
        }
    }

    pub fn resolve_with<F>(
        expr: &TypeExpr,
        line: usize,
        lookup_user_type: &F,
    ) -> DecResult<Type>
    where
        F: Fn(&str) -> Option<Type>,
    {
        let ty = match expr {
            TypeExpr::Unit => Type::Unit,
            TypeExpr::Named(name) => match name.as_str() {
                "null" | "Null" => Type::Null,
                "trit" => Type::Trit,
                "bool" => Type::Bool,
                "t1" => Type::T1,
                "bytes" => Type::Bytes,
                "q4" => Type::Q4,
                "trit_ratio" => Type::TritRatio,
                "addr8" => Type::Addr8,
                "support" => Type::Support,
                "window" => Type::Window,
                "range" => Type::Range,
                "box" => Type::Box3,
                "trace" => Type::Trace,
                "fusion" => Type::Fusion,
                "coupling" => Type::Coupling,
                "wavelet" => Type::Wavelet,
                "scope_map" => Type::ScopeMap,
                "shed_witness" => Type::ShedWitness,
                "recipient_outcome" => Type::RecipientOutcome,
                "cadence_association" => Type::CadenceAssociation,
                "ChamberView" => Type::ChamberView,
                "SimResult" => Type::SimResult,
                "int" => {
                    return Err(Diagnostic::at_line(
                        DiagnosticCode::HardwarePrimitiveForbidden,
                        line,
                        "binary hardware integer type 'int' is hidden from the Dec language proper; use exact balanced-ternary 'trit'",
                    ));
                }
                "ratio" => {
                    return Err(Diagnostic::at_line(
                        DiagnosticCode::HardwarePrimitiveForbidden,
                        line,
                        "legacy binary-integer type 'ratio' is hidden from the Dec language proper; use exact balanced-ternary 'trit_ratio'",
                    ));
                }
                "b8" | "b64" => {
                    return Err(Diagnostic::at_line(
                        DiagnosticCode::HardwarePrimitiveForbidden,
                        line,
                        format!("binary hardware register type '{name}' is hidden from the Dec language proper; use 'trit', 't1', 'q4', or 'bytes'"),
                    ));
                }
                "int8" | "int16" | "int32" | "int64" | "u8" | "u16" | "u32" | "u64" => {
                    return Err(Diagnostic::at_line(
                        DiagnosticCode::HardwarePrimitiveForbidden,
                        line,
                        format!("binary hardware integer width '{name}' is hidden from the Dec language proper; use exact balanced-ternary 'trit'"),
                    ));
                }
                "str" => {
                    return Err(Diagnostic::at_line(
                        DiagnosticCode::TypeError,
                        line,
                        "type 'str' is eliminated in pure-wave Dec; use 'bytes'",
                    ));
                }
                "t9" | "t32" => {
                    return Err(Diagnostic::at_line(
                        DiagnosticCode::TypeError,
                        line,
                        format!("fixed-width type '{name}' is hidden; use arbitrary-precision balanced-ternary 'trit' (internal bit-packing is chosen by the compiler/JIT learner)"),
                    ));
                }
                "float" | "float32" | "float64" => {
                    return Err(Diagnostic::at_line(
                        DiagnosticCode::FloatLiteralForbidden,
                        line,
                        format!("IEEE floating-point type '{name}' is forbidden in Dec; use exact 'trit_ratio'"),
                    ));
                }
                other => {
                    if let Some(user_ty) = lookup_user_type(other) {
                        user_ty
                    } else {
                        return Err(Diagnostic::at_line(
                            DiagnosticCode::TypeError,
                            line,
                            format!("unknown type {other}"),
                        ));
                    }
                }
            },
            TypeExpr::Array(inner, len) => {
                if *len == 0 {
                    return Err(Diagnostic::at_line(
                        DiagnosticCode::TypeError,
                        line,
                        "shaped array length [T; N] requires N >= 1",
                    ));
                }
                Type::Array(
                    Box::new(Self::resolve_with(inner, line, lookup_user_type)?),
                    *len,
                )
            }
            TypeExpr::List(inner) => {
                Type::List(Box::new(Self::resolve_with(inner, line, lookup_user_type)?))
            }
            TypeExpr::Map(k, v) => {
                let kt = Self::resolve_with(k, line, lookup_user_type)?;
                let vt = Self::resolve_with(v, line, lookup_user_type)?;
                Type::Map(Box::new(kt), Box::new(vt))
            }
            TypeExpr::Tuple(elems) => {
                let mut resolved = Vec::with_capacity(elems.len());
                for e in elems {
                    resolved.push(Self::resolve_with(e, line, lookup_user_type)?);
                }
                Type::Tuple(resolved)
            }
            TypeExpr::ReadOnly(inner) => {
                Type::ReadOnly(Box::new(Self::resolve_with(inner, line, lookup_user_type)?))
            }
            TypeExpr::QExt(inner) => {
                Type::QExt(Box::new(Self::resolve_with(inner, line, lookup_user_type)?))
            }
        };
        Ok(ty)
    }

    pub fn resolve(expr: &TypeExpr, line: usize) -> DecResult<Type> {
        Self::resolve_with(expr, line, &|_| None)
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Unit => write!(f, "()"),
            Type::Null => write!(f, "null"),
            Type::Int => write!(f, "int"),
            Type::Trit => write!(f, "trit"),
            Type::Bool => write!(f, "bool"),
            Type::T1 => write!(f, "t1"),
            Type::B8 => write!(f, "b8"),
            Type::B64 => write!(f, "b64"),
            Type::Bytes => write!(f, "bytes"),
            Type::Q4 => write!(f, "q4"),
            Type::Ratio => write!(f, "ratio"),
            Type::TritRatio => write!(f, "trit_ratio"),
            Type::Addr8 => write!(f, "addr8"),
            Type::Support => write!(f, "support"),
            Type::Window => write!(f, "window"),
            Type::Range => write!(f, "range"),
            Type::Box3 => write!(f, "box"),
            Type::Trace => write!(f, "trace"),
            Type::Fusion => write!(f, "fusion"),
            Type::Coupling => write!(f, "coupling"),
            Type::Wavelet => write!(f, "wavelet"),
            Type::ScopeMap => write!(f, "scope_map"),
            Type::ShedWitness => write!(f, "shed_witness"),
            Type::RecipientOutcome => write!(f, "recipient_outcome"),
            Type::CadenceAssociation => write!(f, "cadence_association"),
            Type::ChamberView => write!(f, "ChamberView"),
            Type::SimResult => write!(f, "SimResult"),
            Type::Struct { name, .. } => write!(f, "{name}"),
            Type::Enum { name, .. } => write!(f, "{name}"),
            Type::Array(t, n) => write!(f, "[{t}; {n}]"),
            Type::List(t) => write!(f, "[{t}]"),
            Type::Map(k, v) => write!(f, "map[{k}, {v}]"),
            Type::Tuple(elems) => {
                write!(f, "(")?;
                for (i, e) in elems.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{e}")?;
                }
                write!(f, ")")
            }
            Type::ReadOnly(t) => write!(f, "ReadOnly<{t}>"),
            Type::QExt(t) => write!(f, "QExt<{t}>"),
            Type::Unknown => write!(f, "_"),
        }
    }
}

/// Builtin names belonging to the hidden binary-hardware layer that must never be callable or
/// importable in the Dec language proper (`HardwarePrimitiveForbidden`).
pub fn is_hidden_hardware_builtin(name: &str) -> bool {
    matches!(
        name,
        "int"
            | "ratio"
            | "b8"
            | "b64"
            | "b64_bits"
            | "u64_int"
            | "b64_le_bytes"
            | "push_byte"
            | "pack_ratio"
            | "unpack_ratio"
            | "pack_trit_ratio"
            | "unpack_trit_ratio"
            | "pack"
            | "unpack"
            | "unpack_t9"
            | "qext_from_ratio"
            | "aod::qext::qext_from_ratio"
    )
}

#[derive(Clone, Debug)]
pub struct BuiltinSig {
    pub params: Vec<Type>,
    pub ret: Type,
    pub effect: Effect,
}

/// Pure balanced-ternary builtin signature table (zero binary hardware types, zero floats):
/// exact `t1`/`trit`/`trit_ratio`, AOD/M3/support/ledger/witness primitives, quarantined `aod::qext`,
/// and capability-gated `aod::sys` bootstrap I/O + target byte serializers.
pub fn lookup_builtin(canonical_name: &str) -> Vec<BuiltinSig> {
    use Effect::{PureNative, QExt, SysIo};
    let s = |params: Vec<Type>, ret: Type, effect: Effect| BuiltinSig {
        params,
        ret,
        effect,
    };

    match canonical_name {
        // --- Core pure balanced-ternary & exact domain constructors ---
        "t1" => vec![
            s(vec![Type::Trit], Type::T1, PureNative),
            s(vec![Type::T1], Type::T1, PureNative),
        ],
        "q4" => vec![
            s(vec![Type::Trit], Type::Q4, PureNative),
            s(vec![Type::Q4], Type::Q4, PureNative),
        ],
        "trit" => vec![
            s(vec![Type::Trit], Type::Trit, PureNative),
            s(vec![Type::T1], Type::Trit, PureNative),
            s(vec![Type::Q4], Type::Trit, PureNative),
            s(vec![Type::TritRatio], Type::Trit, PureNative),
        ],
        "trit_ratio" => vec![
            s(vec![Type::Trit, Type::Trit], Type::TritRatio, PureNative),
            s(vec![Type::Trit], Type::TritRatio, PureNative),
            s(vec![Type::T1], Type::TritRatio, PureNative),
            s(vec![Type::TritRatio], Type::TritRatio, PureNative),
        ],
        "bytes" => vec![
            s(vec![Type::Bytes], Type::Bytes, PureNative),
            s(vec![Type::Addr8], Type::Bytes, PureNative),
        ],
        "concat_bytes" => vec![s(vec![Type::Bytes, Type::Bytes], Type::Bytes, PureNative)],
        "slice_bytes" => vec![s(
            vec![Type::Bytes, Type::Trit, Type::Trit],
            Type::Bytes,
            PureNative,
        )],
        "sha256_bytes" => vec![s(vec![Type::Bytes], Type::Bytes, PureNative)],
        "hex_bytes" => vec![s(vec![Type::Bytes], Type::Bytes, PureNative)],

        // --- Algebra, balanced ternary, rational, & Q_4 queries ---
        "num" | "den" => vec![s(vec![Type::TritRatio], Type::Trit, PureNative)],
        "neg" => vec![
            s(vec![Type::Trit], Type::Trit, PureNative),
            s(vec![Type::T1], Type::T1, PureNative),
            s(vec![Type::TritRatio], Type::TritRatio, PureNative),
            s(
                vec![Type::QExt(Box::new(Type::TritRatio))],
                Type::QExt(Box::new(Type::TritRatio)),
                QExt,
            ),
        ],
        "abs" => vec![
            s(vec![Type::Trit], Type::Trit, PureNative),
            s(vec![Type::T1], Type::T1, PureNative),
            s(vec![Type::TritRatio], Type::TritRatio, PureNative),
            s(
                vec![Type::QExt(Box::new(Type::TritRatio))],
                Type::QExt(Box::new(Type::TritRatio)),
                QExt,
            ),
        ],
        "sgn" | "signum" => vec![
            s(vec![Type::Trit], Type::T1, PureNative),
            s(vec![Type::TritRatio], Type::T1, PureNative),
            s(vec![Type::T1], Type::T1, PureNative),
        ],
        "min" | "max" => vec![
            s(vec![Type::Trit, Type::Trit], Type::Trit, PureNative),
            s(vec![Type::T1, Type::T1], Type::T1, PureNative),
            s(
                vec![Type::TritRatio, Type::TritRatio],
                Type::TritRatio,
                PureNative,
            ),
            s(
                vec![
                    Type::QExt(Box::new(Type::TritRatio)),
                    Type::QExt(Box::new(Type::TritRatio)),
                ],
                Type::QExt(Box::new(Type::TritRatio)),
                QExt,
            ),
        ],
        "clamp" => vec![
            s(
                vec![Type::Trit, Type::Trit, Type::Trit],
                Type::Trit,
                PureNative,
            ),
            s(vec![Type::T1, Type::T1, Type::T1], Type::T1, PureNative),
            s(
                vec![Type::TritRatio, Type::TritRatio, Type::TritRatio],
                Type::TritRatio,
                PureNative,
            ),
        ],
        "pow" => vec![
            s(vec![Type::Trit, Type::Trit], Type::Trit, PureNative),
            s(
                vec![Type::TritRatio, Type::Trit],
                Type::TritRatio,
                PureNative,
            ),
        ],
        "gcd" | "lcm" => vec![s(vec![Type::Trit, Type::Trit], Type::Trit, PureNative)],
        "trit_shl" | "trit_shr" => vec![s(vec![Type::Trit, Type::Trit], Type::Trit, PureNative)],
        "superpose_cancel" => vec![
            s(vec![Type::T1, Type::T1], Type::T1, PureNative),
            s(vec![Type::Trit, Type::Trit], Type::Trit, PureNative),
        ],
        "bitnot" => vec![s(vec![Type::Q4], Type::Q4, PureNative)],
        "popcnt" => vec![s(vec![Type::Q4], Type::Trit, PureNative)],
        "popcnt_xor" => vec![s(vec![Type::Q4, Type::Q4], Type::Trit, PureNative)],
        "is_hamming1" => vec![s(vec![Type::Q4, Type::Q4], Type::Bool, PureNative)],
        "verify_sheddic_route" | "audit_sheddic_route" => {
            vec![s(vec![Type::Trit, Type::Trit], Type::Bool, PureNative)]
        }
        "verify_frg_cross_return" => vec![s(
            vec![Type::Trit, Type::Trit, Type::Trit],
            Type::Bool,
            PureNative,
        )],
        "range_seq" => vec![s(
            vec![Type::Trit, Type::Trit],
            Type::List(Box::new(Type::Trit)),
            PureNative,
        )],

        // --- Witness primitives ---
        "trace" => vec![s(
            vec![Type::Bytes, Type::Bytes, Type::Q4],
            Type::Trace,
            PureNative,
        )],
        "step" => vec![s(
            vec![Type::Trace, Type::Q4, Type::T1],
            Type::Trace,
            PureNative,
        )],
        "hinge" => vec![s(vec![Type::Trace], Type::Trace, PureNative)],
        "dwell" => vec![s(vec![Type::Trace], Type::Trace, PureNative)],
        "close" => vec![s(vec![Type::Trace], Type::Trace, PureNative)],
        "phases" => vec![s(vec![Type::Trace], Type::Trit, PureNative)],
        "beats" => vec![s(vec![Type::Trace], Type::Trit, PureNative)],
        "rate" => vec![s(vec![Type::Trace], Type::TritRatio, PureNative)],
        "fold" => vec![s(
            vec![Type::Trace, Type::Trace, Type::Bytes, Type::Bytes],
            Type::Fusion,
            PureNative,
        )],
        "outer" => vec![s(vec![Type::Fusion, Type::Q4], Type::Trace, PureNative)],
        "fuse" => vec![s(vec![Type::Fusion, Type::Trace], Type::Trace, PureNative)],
        "coupling" => vec![s(
            vec![Type::Trace, Type::Trace, Type::Bytes],
            Type::Coupling,
            PureNative,
        )],
        "contact" => vec![s(
            vec![Type::Coupling, Type::Trit, Type::Trit],
            Type::Coupling,
            PureNative,
        )],
        "cadence" => vec![s(vec![Type::Coupling], Type::TritRatio, PureNative)],
        "lag" => vec![s(vec![Type::Coupling], Type::Trit, PureNative)],
        "drift" => vec![s(vec![Type::Coupling], Type::Trit, PureNative)],
        "probability" => vec![s(
            vec![Type::Trit, Type::Trit, Type::Trit, Type::T1],
            Type::TritRatio,
            PureNative,
        )],

        // --- Exact AOD / support / ledger / M3 wavelet helpers ---
        "addr8" => vec![s(vec![Type::Bytes], Type::Addr8, PureNative)],
        "support" => vec![
            s(vec![Type::Bytes], Type::Support, PureNative),
            s(
                vec![Type::Trit, Type::Trit, Type::Trit, Type::Bool],
                Type::Support,
                PureNative,
            ),
        ],
        "support_pi" => vec![s(vec![Type::Support], Type::Trit, PureNative)],
        "support_rd" => vec![s(vec![Type::Support, Type::Trit], Type::Trit, PureNative)],
        "support_pressure" => vec![s(
            vec![Type::Support, Type::Trit, Type::Trit, Type::Trit],
            Type::Trit,
            PureNative,
        )],
        "support_overhang" => vec![s(
            vec![Type::Support, Type::Trit, Type::Trit, Type::Trit],
            Type::Trit,
            PureNative,
        )],
        "shedding_excess" => vec![s(vec![Type::Trit, Type::Trit], Type::Trit, PureNative)],
        "sadar_promote" => vec![s(
            vec![Type::Trit, Type::Trit, Type::TritRatio],
            Type::TritRatio,
            PureNative,
        )],
        "boundary_of" => vec![
            s(vec![Type::Box3], Type::Bytes, PureNative),
            s(
                vec![Type::Window],
                Type::Tuple(vec![Type::Trit, Type::Trit]),
                PureNative,
            ),
            s(
                vec![Type::Range],
                Type::Tuple(vec![Type::Trit, Type::Trit]),
                PureNative,
            ),
            s(vec![Type::SimResult], Type::Bytes, PureNative),
        ],
        "len" => vec![s(vec![Type::Bytes], Type::Trit, PureNative)],
        "window_dedup_count" => vec![s(
            vec![
                Type::Bytes,
                Type::Bytes,
                Type::List(Box::new(Type::Trit)),
                Type::List(Box::new(Type::Window)),
            ],
            Type::Trit,
            PureNative,
        )],
        "native_cadence_ratio" => vec![s(
            vec![
                Type::Bytes,
                Type::Trit,
                Type::Bytes,
                Type::Trit,
                Type::Bool,
                Type::Trit,
            ],
            Type::TritRatio,
            PureNative,
        )],
        "single_contact_association" => vec![s(
            vec![
                Type::Bytes,
                Type::Bytes,
                Type::Bytes,
                Type::Window,
                Type::Trit,
            ],
            Type::CadenceAssociation,
            PureNative,
        )],
        "recipient_eval_demo" => vec![s(
            vec![Type::Trit, Type::Trit, Type::Window],
            Type::RecipientOutcome,
            PureNative,
        )],

        // --- Strictly quarantined `aod::qext` builtins (NO unwrap to native!) ---
        "aod::qext::ext_decimal" => vec![s(
            vec![Type::Bytes],
            Type::QExt(Box::new(Type::TritRatio)),
            QExt,
        )],
        "aod::qext::qext_from_trit_ratio" => vec![s(
            vec![Type::TritRatio],
            Type::QExt(Box::new(Type::TritRatio)),
            QExt,
        )],
        "aod::qext::qext_add"
        | "aod::qext::qext_sub"
        | "aod::qext::qext_mul"
        | "aod::qext::qext_div" => vec![s(
            vec![
                Type::QExt(Box::new(Type::TritRatio)),
                Type::QExt(Box::new(Type::TritRatio)),
            ],
            Type::QExt(Box::new(Type::TritRatio)),
            QExt,
        )],
        "aod::qext::qext_render"
        | "aod::qext::qext_to_bytes_exact"
        | "aod::qext::qext_render_bytes" => vec![s(
            vec![Type::QExt(Box::new(Type::TritRatio))],
            Type::QExt(Box::new(Type::Bytes)),
            QExt,
        )],
        "aod::qext::qext_round_half_even" => vec![s(
            vec![Type::QExt(Box::new(Type::TritRatio)), Type::Trit],
            Type::QExt(Box::new(Type::TritRatio)),
            QExt,
        )],
        "aod::qext::qext_format_fixed"
        | "aod::qext::qext_format_bytes_fixed"
        | "aod::qext::qext_format_fixed_bytes" => vec![s(
            vec![Type::QExt(Box::new(Type::TritRatio)), Type::Trit],
            Type::QExt(Box::new(Type::Bytes)),
            QExt,
        )],

        // --- Explicit capability-gated `aod::sys` bootstrap I/O & ELF64 target byte serializers (`Effect::SysIo`) ---
        "aod::sys::cli_args" => vec![s(Vec::new(), Type::List(Box::new(Type::Bytes)), SysIo)],
        "aod::sys::read_file_bytes" => vec![s(vec![Type::Bytes], Type::Bytes, SysIo)],
        "aod::sys::write_executable_elf" => {
            vec![s(vec![Type::Bytes, Type::Bytes], Type::Trit, SysIo)]
        }
        "aod::sys::octets" => vec![s(
            vec![Type::List(Box::new(Type::Trit))],
            Type::Bytes,
            SysIo,
        )],
        "aod::sys::push_octet" => vec![s(vec![Type::Bytes, Type::Trit], Type::Bytes, SysIo)],
        "aod::sys::u16_le_bytes"
        | "aod::sys::u32_le_bytes"
        | "aod::sys::i32_le_bytes"
        | "aod::sys::i64_le_bytes" => vec![s(vec![Type::Trit], Type::Bytes, SysIo)],

        _ => Vec::new(),
    }
}

/// Core reserved builtin names that user `dec` functions may not shadow.
pub fn is_reserved_builtin_name(name: &str) -> bool {
    matches!(
        name,
        "t1" | "trit"
            | "trit_ratio"
            | "q4"
            | "b8"
            | "b64"
            | "int"
            | "ratio"
            | "bytes"
            | "mux"
            | "select"
            | "gate"
            | "walk"
            | "settle"
    )
}

pub const BUILTIN_MOD: &str = "<builtin>";

pub const MODEL_STATUS_VARIANTS: &[(&str, i32)] = &[("DeclaredSandboxNotS3Authenticated", 0)];

pub const RECIPIENT_STAGE_VARIANTS: &[(&str, i32)] = &[
    ("Emitted", 0),
    ("Delivered", 1),
    ("Accepted", 2),
    ("UnacceptedPass", 3),
    ("Seated", 4),
    ("PendingUnseated", 5),
    ("ClosedOrigin", 6),
    ("Reclosed", 7),
    ("ReclosedReplay", 8),
    ("ReclosedOutOfWindow", 9),
];

pub fn builtin_enum_variants(name: &str) -> Option<&'static [(&'static str, i32)]> {
    match name {
        "ModelStatus" => Some(MODEL_STATUS_VARIANTS),
        "RecipientStage" => Some(RECIPIENT_STAGE_VARIANTS),
        _ => None,
    }
}

pub fn builtin_ns_exports_enum(ns_tail: &str, enum_name: &str) -> bool {
    matches!(
        (ns_tail, enum_name),
        ("core" | "sim", "ModelStatus") | ("core" | "wavelet", "RecipientStage")
    )
}
