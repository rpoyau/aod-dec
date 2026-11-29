use std::collections::BTreeMap;

use aod_core::bigint::BigInt;
use aod_core::ratio::{Ratio, TritRatio};
use aod_core::support::SupportForm;
use aod_core::ternary::{Addr8, B64, B8, Q4, T1};
use aod_core::trit_int::TritInt;
pub use aod_rt::sim::{AxisDir, ProbeKind, WallPolicy as WallPolicyAst};

/// Single balanced-ternary fiber literal (`-1t`, `0t`, `+1t`, `0_H`, `0_D`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum TritLiteral {
    NegOne,
    Zero,
    PosOne,
    Hinge0H,
    Dwell0D,
}

impl TritLiteral {
    /// Convert a parsed single-trit literal token to its canonical `T1` value.
    pub const fn to_t1(self) -> T1 {
        match self {
            TritLiteral::NegOne => T1::NEG,
            TritLiteral::Zero | TritLiteral::Hinge0H | TritLiteral::Dwell0D => T1::ZERO,
            TritLiteral::PosOne => T1::POS,
        }
    }
}

/// Top-level parsed clean-break Dec module including preserved `##!` module documentation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Program {
    pub doc: Vec<String>,
    pub items: Vec<Item>,
}

/// Top-level module item in clean-break Dec.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Item {
    Use(UseDecl),
    Const(ConstDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
    DecFn(DecFnDecl),
    Chamber(ChamberDecl),
    Prepare(PrepareDecl),
    Observe(ObserveDecl),
    QuarantineMod(QuarantineModDecl),
}

/// Module or builtin namespace import declaration (`use path::sym` or indented `use path:`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UseDecl {
    pub path: Vec<String>,
    pub items: Option<Vec<String>>,
    pub line: usize,
}

/// Immutable module-level constant declaration (`const NAME[: Type] = expr`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstDecl {
    pub doc: Vec<String>,
    pub name: String,
    pub ty: Option<TypeExpr>,
    pub value: Expr,
    pub line: usize,
}

/// Pure data-layout struct declaration (`struct Name:`) with item and per-field `##` docs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StructDecl {
    pub doc: Vec<String>,
    pub name: String,
    pub fields: Vec<(String, TypeExpr)>,
    pub field_docs: BTreeMap<String, Vec<String>>,
    pub line: usize,
}

/// Algebraic enum variant declaration with optional payload types and `##` doc lines.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnumVariantDecl {
    pub doc: Vec<String>,
    pub name: String,
    pub payloads: Vec<TypeExpr>,
    pub line: usize,
}

/// Algebraic tagged-union declaration (`enum Name:`) with item `##` doc lines.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnumDecl {
    pub doc: Vec<String>,
    pub name: String,
    pub variants: Vec<EnumVariantDecl>,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeExpr {
    Unit,
    Named(String),
    /// Fixed compile-time shaped array `[T; N]`.
    Array(Box<TypeExpr>, usize),
    /// Dynamic stream / slice `[T]`.
    List(Box<TypeExpr>),
    Map(Box<TypeExpr>, Box<TypeExpr>),
    Tuple(Vec<TypeExpr>),
    ReadOnly(Box<TypeExpr>),
    QExt(Box<TypeExpr>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Pattern {
    Wildcard,
    Binding(String),
    NullLit,
    IntLit(BigInt),
    TritScalarLit(TritInt),
    BoolLit(bool),
    BytesLit(Vec<u8>),
    B8Lit(B8),
    B64Lit(B64),
    Q4Lit(Q4),
    TritLit(T1),
    RatioLit(Ratio),
    TritRatioLit(TritRatio),
    Addr8Lit(Addr8),
    SupportLit(SupportForm),
    EnumVariant {
        path: Vec<String>,
        bindings: Vec<Pattern>,
    },
    Tuple(Vec<Pattern>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DecArmParam {
    /// `(x: int)`
    TypedVar { name: String, ty: TypeExpr },
    /// `(-1t: t1)` or `(0: int)`
    TypedPattern { pattern: Pattern, ty: TypeExpr },
    /// Literal or enum pattern whose type is inferred from sibling arms or pattern literal (`-1t`, `0`, `Role::Pos`).
    Pattern(Pattern),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecArm {
    pub params: Vec<DecArmParam>,
    pub guard: Option<Expr>,
    pub has_arrow: bool,
    pub return_type: TypeExpr,
    pub body: Vec<Stmt>,
    pub line: usize,
}

/// Uniform clean-break `dec <name>:` signature-combinatorics block with `##` documentation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecFnDecl {
    pub doc: Vec<String>,
    pub name: String,
    pub arms: Vec<DecArm>,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChamberDecl {
    pub doc: Vec<String>,
    pub name: String,
    pub space: Expr,
    pub walls: WallPolicyAst,
    pub engine: Option<String>,
    pub boundary_step: Option<Expr>,
    pub contact_ttl: Option<Expr>,
    pub fuse_on_resonance: Option<Expr>,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClockDecl {
    pub name: String,
    pub period: Expr,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InjectDecl {
    pub support: Expr,
    pub pos: Expr,
    pub dir: AxisDir,
    pub orient: Expr,
    pub shells: Expr,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrepareDecl {
    pub doc: Vec<String>,
    pub name: String,
    pub chamber: String,
    pub lets: Vec<Stmt>,
    pub clocks: Vec<ClockDecl>,
    pub injections: Vec<InjectDecl>,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProbeDecl {
    Declarative {
        kind: ProbeKind,
        name: String,
        region: Expr,
        capture: Vec<String>,
        line: usize,
    },
    Procedural {
        kind: ProbeKind,
        name: String,
        param_name: String,
        param_ty: Option<TypeExpr>,
        return_type: TypeExpr,
        body: Vec<Stmt>,
        line: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObserveDecl {
    pub doc: Vec<String>,
    pub name: String,
    pub probes: Vec<ProbeDecl>,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuarantineModDecl {
    pub doc: Vec<String>,
    pub name: String,
    pub items: Vec<Item>,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LetPattern {
    Single(String),
    Tuple(Vec<(String, Option<TypeExpr>)>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub line: usize,
}

/// Pure side-effect-free local statement set (zero `if`, `for`, `while`, `mut`, or reassignment!).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StmtKind {
    Let {
        pattern: LetPattern,
        ty: Option<TypeExpr>,
        value: Expr,
    },
    Assert(Expr),
    Emit(Expr),
    Return(Option<Expr>),
    Pass,
    QuarantineBlock {
        body: Vec<Stmt>,
    },
    ExprStmt(Expr),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum UnaryOp {
    Pos,
    Neg,
    Not,
    BitNot,
    Boundary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum AdverbOp {
    FoldAdd,
    FoldMul,
    FoldMin,
    FoldMax,
    FoldAnd,
    FoldOr,
    FoldSuperpose,
    ScanAdd,
    ScanMul,
    ScanMin,
    ScanMax,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Min,
    Max,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Cmp3,
    And,
    Or,
    Sieve,
    OuterAdd,
    OuterMul,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchExprArm {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Expr,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub line: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExprKind {
    NullLit,
    IntLit(BigInt),
    TritScalarLit(TritInt),
    BoolLit(bool),
    BytesLit(Vec<u8>),
    RatioLit(Ratio),
    TritRatioLit(TritRatio),
    Addr8Lit(Addr8),
    SupportLit(SupportForm),
    TritLit(TritLiteral),
    Ident(String),
    Path(Vec<String>),
    /// `[e0, e1, ...]` sequence literal (`[T; N]` when non-empty, `[T]` when empty or slice-contextual).
    SeqLit(Vec<Expr>),
    /// `map[(k1, v1), ...]` or `map[]`.
    MapLit(Vec<(Expr, Expr)>),
    Tuple(Vec<Expr>),
    WindowLit {
        start: Box<Expr>,
        end: Box<Expr>,
    },
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Adverb {
        op: AdverbOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    /// Stream pipeline `lhs |> stage` (already desugared or preserved for pull-iterator loop fusion!).
    Pipe {
        input: Box<Expr>,
        stage: Box<PipeStage>,
    },
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<MatchExprArm>,
    },
    Field {
        base: Box<Expr>,
        name: String,
    },
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
    },
    BoxExpr(Vec<Expr>),
    Simulate {
        prepare: String,
        ticks: Box<Expr>,
        observers: Vec<String>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PipeStage {
    Adverb(AdverbOp),
    Boundary,
    /// Operator section `(+ k)`, `(* k)`, `(== -1t)`, etc. (`input op rhs`).
    Section {
        op: BinaryOp,
        rhs: Expr,
    },
    /// Function/combinator stage `f` or `f(arg1, arg2, ...)` -> `f(input, arg1, arg2, ...)`.
    Call {
        callee: Expr,
        extra_args: Vec<Expr>,
    },
}
