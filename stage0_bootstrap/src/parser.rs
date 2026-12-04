//! Parser and slot-indexed IR resolver strictly for pure-`num` `self_host/aodc_self.dec`.

use std::collections::HashMap;

use crate::lexer::{TokKind, Token};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Cmp,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Len,
    Push,
    Concat,
    Slice,
    SetAt,
    Fold,
    HasHinge,
    StructuralEq,
    NumPart,
    DenPart,
    Abs,
    Min,
    Max,
    Sgn,
    U16LeNums,
    U32LeNums,
    I32LeNums,
    I64LeNums,
    CliArgs,
    ReadFile,
    WriteExecutableElf,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i128),
    Hinge,
    Str(Vec<u8>),
    EnumVal(usize, usize),
    Local(usize),
    Const(usize),
    FnRef(usize),
    List(Vec<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Field(Box<Expr>, usize),
    Index(Box<Expr>, Box<Expr>),
    Select(Box<Expr>, Box<Expr>, Box<Expr>),
    MakeStruct(usize, Vec<Expr>),
    CallFn(usize, Vec<Expr>),
    CallBuiltin(Builtin, Vec<Expr>),
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let(usize, Expr),
    Assert(Expr, usize),
    Expr(Expr),
}

#[derive(Debug, Clone)]
pub struct FnDef {
    pub name: String,
    pub param_count: usize,
    pub num_locals: usize,
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub consts: Vec<Expr>,
    pub struct_field_counts: Vec<usize>,
    pub struct_field_slots: Vec<Vec<Option<usize>>>,
    pub fns: Vec<FnDef>,
    pub main_fn: usize,
}

enum RawExpr {
    Int(i128),
    Hinge,
    Str(Vec<u8>),
    Ident(String),
    QualIdent(String, String),
    List(Vec<RawExpr>),
    Unary(UnOp, Box<RawExpr>),
    Binary(BinOp, Box<RawExpr>, Box<RawExpr>),
    Field(Box<RawExpr>, String),
    Index(Box<RawExpr>, Box<RawExpr>),
    Call(String, Vec<RawExpr>),
}

enum RawStmt {
    Let(String, RawExpr),
    Assert(RawExpr, usize),
    Expr(RawExpr),
}

struct RawStruct {
    name: String,
    fields: Vec<String>,
}

struct RawEnum {
    name: String,
    variants: Vec<String>,
}

struct RawConst {
    name: String,
    expr: RawExpr,
}

struct RawFn {
    name: String,
    params: Vec<String>,
    stmts: Vec<RawStmt>,
}

struct Parser<'a> {
    toks: &'a [Token],
    pos: usize,
    named_types: Vec<(String, usize)>,
}

impl<'a> Parser<'a> {
    fn new(toks: &'a [Token]) -> Self {
        Self {
            toks,
            pos: 0,
            named_types: Vec::new(),
        }
    }

    fn peek(&self) -> &TokKind {
        self.toks
            .get(self.pos)
            .map(|t| &t.kind)
            .unwrap_or(&TokKind::Eof)
    }

    fn line(&self) -> usize {
        self.toks.get(self.pos).map(|t| t.line).unwrap_or(0)
    }

    fn bump(&mut self) -> Token {
        let tok = self.toks[self.pos].clone();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        tok
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(), TokKind::Newline) {
            self.bump();
        }
    }

    fn expect(&mut self, expected: &TokKind) -> Result<(), String> {
        if self.peek() == expected {
            self.bump();
            Ok(())
        } else {
            Err(format!(
                "line {}: expected {:?}, got {:?}",
                self.line(),
                expected,
                self.peek()
            ))
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        let line = self.line();
        match self.bump().kind {
            TokKind::Ident(s) => Ok(s),
            other => Err(format!("line {line}: expected identifier, got {other:?}")),
        }
    }

    fn skip_type(&mut self) -> Result<(), String> {
        let line = self.line();
        match self.peek() {
            TokKind::LParen => {
                self.bump();
                self.expect(&TokKind::RParen)?;
                Ok(())
            }
            TokKind::LBracket => {
                self.bump();
                self.skip_type()?;
                self.expect(&TokKind::RBracket)?;
                Ok(())
            }
            TokKind::Ident(_) => {
                let name = self.expect_ident()?;
                if matches!(
                    name.as_str(),
                    "bool"
                        | "bytes"
                        | "str"
                        | "trit"
                        | "t1"
                        | "int"
                        | "ratio"
                        | "trit_ratio"
                        | "b8"
                        | "b64"
                        | "addr8"
                        | "float"
                ) {
                    return Err(format!(
                        "line {line}: primitive type `{name}` is forbidden in pure-num Dec; `num` is the sole scalar primitive"
                    ));
                }
                self.named_types.push((name, line));
                Ok(())
            }
            other => Err(format!("line {line}: expected type, got {other:?}")),
        }
    }

    fn parse_use(&mut self) -> Result<(), String> {
        self.expect(&TokKind::Use)?;
        let _root = self.expect_ident()?;
        while matches!(self.peek(), TokKind::ColonColon) {
            self.bump();
            let _seg = self.expect_ident()?;
        }
        self.expect(&TokKind::Colon)?;
        if matches!(self.peek(), TokKind::Newline) {
            self.skip_newlines();
            self.expect(&TokKind::Indent)?;
            while !matches!(self.peek(), TokKind::Dedent | TokKind::Eof) {
                self.skip_newlines();
                if matches!(self.peek(), TokKind::Dedent | TokKind::Eof) {
                    break;
                }
                let _name = self.expect_ident()?;
                while matches!(self.peek(), TokKind::Comma) {
                    self.bump();
                    if matches!(self.peek(), TokKind::Newline | TokKind::Dedent) {
                        break;
                    }
                    let _name2 = self.expect_ident()?;
                }
                self.skip_newlines();
            }
            self.expect(&TokKind::Dedent)?;
        } else {
            let _name = self.expect_ident()?;
            while matches!(self.peek(), TokKind::Comma) {
                self.bump();
                if matches!(self.peek(), TokKind::Newline) {
                    break;
                }
                let _name2 = self.expect_ident()?;
            }
            self.skip_newlines();
        }
        Ok(())
    }

    fn parse_const(&mut self) -> Result<RawConst, String> {
        self.expect(&TokKind::Const)?;
        let name = self.expect_ident()?;
        self.expect(&TokKind::Colon)?;
        self.skip_type()?;
        self.expect(&TokKind::Assign)?;
        let expr = self.parse_expr()?;
        self.skip_newlines();
        Ok(RawConst { name, expr })
    }

    fn parse_struct(&mut self) -> Result<RawStruct, String> {
        self.expect(&TokKind::Struct)?;
        let name = self.expect_ident()?;
        self.expect(&TokKind::Colon)?;
        self.skip_newlines();
        self.expect(&TokKind::Indent)?;
        let mut fields = Vec::new();
        while !matches!(self.peek(), TokKind::Dedent | TokKind::Eof) {
            self.skip_newlines();
            if matches!(self.peek(), TokKind::Dedent | TokKind::Eof) {
                break;
            }
            let fname = self.expect_ident()?;
            self.expect(&TokKind::Colon)?;
            self.skip_type()?;
            self.skip_newlines();
            fields.push(fname);
        }
        self.expect(&TokKind::Dedent)?;
        Ok(RawStruct { name, fields })
    }

    fn parse_enum(&mut self) -> Result<RawEnum, String> {
        self.expect(&TokKind::Enum)?;
        let name = self.expect_ident()?;
        self.expect(&TokKind::Colon)?;
        self.skip_newlines();
        self.expect(&TokKind::Indent)?;
        let mut variants = Vec::new();
        while !matches!(self.peek(), TokKind::Dedent | TokKind::Eof) {
            self.skip_newlines();
            if matches!(self.peek(), TokKind::Dedent | TokKind::Eof) {
                break;
            }
            variants.push(self.expect_ident()?);
            self.skip_newlines();
        }
        self.expect(&TokKind::Dedent)?;
        Ok(RawEnum { name, variants })
    }

    fn parse_dec(&mut self) -> Result<RawFn, String> {
        self.expect(&TokKind::Dec)?;
        let name = self.expect_ident()?;
        self.expect(&TokKind::LParen)?;
        let mut params = Vec::new();
        while !matches!(self.peek(), TokKind::RParen | TokKind::Eof) {
            let pname = self.expect_ident()?;
            self.expect(&TokKind::Colon)?;
            self.skip_type()?;
            params.push(pname);
            if matches!(self.peek(), TokKind::Comma) {
                self.bump();
            } else {
                break;
            }
        }
        self.expect(&TokKind::RParen)?;
        if matches!(self.peek(), TokKind::Arrow) {
            self.bump();
            self.skip_type()?;
        }
        self.expect(&TokKind::Colon)?;
        self.skip_newlines();
        self.expect(&TokKind::Indent)?;
        let mut stmts = Vec::new();
        while !matches!(self.peek(), TokKind::Dedent | TokKind::Eof) {
            self.skip_newlines();
            if matches!(self.peek(), TokKind::Dedent | TokKind::Eof) {
                break;
            }
            let stmt = match self.peek() {
                TokKind::Let => {
                    self.bump();
                    let vname = self.expect_ident()?;
                    if matches!(self.peek(), TokKind::Colon) {
                        self.bump();
                        self.skip_type()?;
                    }
                    self.expect(&TokKind::Assign)?;
                    let e = self.parse_expr()?;
                    RawStmt::Let(vname, e)
                }
                TokKind::Assert => {
                    let line = self.line();
                    self.bump();
                    let e = self.parse_expr()?;
                    RawStmt::Assert(e, line)
                }
                _ => RawStmt::Expr(self.parse_expr()?),
            };
            self.skip_newlines();
            stmts.push(stmt);
        }
        self.expect(&TokKind::Dedent)?;
        Ok(RawFn {
            name,
            params,
            stmts,
        })
    }

    fn parse_expr(&mut self) -> Result<RawExpr, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<RawExpr, String> {
        let mut lhs = self.parse_and()?;
        while matches!(self.peek(), TokKind::Or) {
            self.bump();
            let rhs = self.parse_and()?;
            lhs = RawExpr::Binary(BinOp::Or, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<RawExpr, String> {
        let mut lhs = self.parse_not()?;
        while matches!(self.peek(), TokKind::And) {
            self.bump();
            let rhs = self.parse_not()?;
            lhs = RawExpr::Binary(BinOp::And, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_not(&mut self) -> Result<RawExpr, String> {
        if matches!(self.peek(), TokKind::Not) {
            self.bump();
            let inner = self.parse_not()?;
            Ok(RawExpr::Unary(UnOp::Not, Box::new(inner)))
        } else {
            self.parse_cmp()
        }
    }

    fn parse_cmp(&mut self) -> Result<RawExpr, String> {
        let mut lhs = self.parse_add()?;
        loop {
            let op = match self.peek() {
                TokKind::Eq => BinOp::Eq,
                TokKind::Ne => BinOp::Ne,
                TokKind::Lt => BinOp::Lt,
                TokKind::Le => BinOp::Le,
                TokKind::Gt => BinOp::Gt,
                TokKind::Ge => BinOp::Ge,
                TokKind::Cmp => BinOp::Cmp,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_add()?;
            lhs = RawExpr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<RawExpr, String> {
        let mut lhs = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                TokKind::Plus => BinOp::Add,
                TokKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_mul()?;
            lhs = RawExpr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<RawExpr, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                TokKind::Star => BinOp::Mul,
                TokKind::Slash => BinOp::Div,
                TokKind::FloorDiv => BinOp::FloorDiv,
                TokKind::Mod => BinOp::Mod,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_unary()?;
            lhs = RawExpr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<RawExpr, String> {
        if matches!(self.peek(), TokKind::Minus) {
            self.bump();
            let inner = self.parse_unary()?;
            Ok(RawExpr::Unary(UnOp::Neg, Box::new(inner)))
        } else if matches!(self.peek(), TokKind::Plus) {
            self.bump();
            self.parse_unary()
        } else {
            self.parse_postfix()
        }
    }

    fn parse_postfix(&mut self) -> Result<RawExpr, String> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek() {
                TokKind::Dot => {
                    self.bump();
                    let field = self.expect_ident()?;
                    expr = RawExpr::Field(Box::new(expr), field);
                }
                TokKind::LBracket => {
                    self.bump();
                    let idx = self.parse_expr()?;
                    self.expect(&TokKind::RBracket)?;
                    expr = RawExpr::Index(Box::new(expr), Box::new(idx));
                }
                TokKind::LParen => {
                    let callee = match expr {
                        RawExpr::Ident(name) => name,
                        RawExpr::QualIdent(_, name) => name,
                        _ => {
                            return Err(format!(
                                "line {}: indirect call not supported in Stage-0 bootstrap",
                                self.line()
                            ));
                        }
                    };
                    self.bump();
                    let mut args = Vec::new();
                    while !matches!(self.peek(), TokKind::RParen | TokKind::Eof) {
                        args.push(self.parse_expr()?);
                        if matches!(self.peek(), TokKind::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.expect(&TokKind::RParen)?;
                    expr = RawExpr::Call(callee, args);
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<RawExpr, String> {
        let line = self.line();
        match self.bump().kind {
            TokKind::Int(v) => Ok(RawExpr::Int(v)),
            TokKind::Hinge => Ok(RawExpr::Hinge),
            TokKind::DuonZero => Ok(RawExpr::Int(0)),
            TokKind::Str(bs) => Ok(RawExpr::Str(bs)),
            TokKind::Ident(s) => {
                if matches!(self.peek(), TokKind::ColonColon) {
                    self.bump();
                    let mut prefix = s;
                    let mut last = self.expect_ident()?;
                    while matches!(self.peek(), TokKind::ColonColon) {
                        self.bump();
                        prefix = last;
                        last = self.expect_ident()?;
                    }
                    Ok(RawExpr::QualIdent(prefix, last))
                } else {
                    Ok(RawExpr::Ident(s))
                }
            }
            TokKind::LParen => {
                let inner = self.parse_expr()?;
                self.expect(&TokKind::RParen)?;
                Ok(inner)
            }
            TokKind::LBracket => {
                let mut elems = Vec::new();
                while !matches!(self.peek(), TokKind::RBracket | TokKind::Eof) {
                    elems.push(self.parse_expr()?);
                    if matches!(self.peek(), TokKind::Comma) {
                        self.bump();
                    } else {
                        break;
                    }
                }
                self.expect(&TokKind::RBracket)?;
                Ok(RawExpr::List(elems))
            }
            other => Err(format!("line {line}: unexpected token {other:?} in expression")),
        }
    }
}

struct Resolver {
    const_map: HashMap<String, usize>,
    struct_map: HashMap<String, usize>,
    enum_map: HashMap<String, (usize, HashMap<String, usize>)>,
    fn_map: HashMap<String, usize>,
    field_syms: HashMap<String, usize>,
}

impl Resolver {
    fn intern_field(&mut self, name: &str) -> usize {
        if let Some(&id) = self.field_syms.get(name) {
            return id;
        }
        let id = self.field_syms.len();
        self.field_syms.insert(name.to_string(), id);
        id
    }

    fn resolve_expr(&mut self, raw: RawExpr, locals: &[String]) -> Result<Expr, String> {
        match raw {
            RawExpr::Int(v) => Ok(Expr::Int(v)),
            RawExpr::Hinge => Ok(Expr::Hinge),
            RawExpr::Str(bs) => Ok(Expr::Str(bs)),
            RawExpr::QualIdent(prefix, member) => {
                if let Some((eid, vars)) = self.enum_map.get(&prefix) {
                    let vidx = *vars
                        .get(&member)
                        .ok_or_else(|| format!("unknown enum variant `{prefix}::{member}`"))?;
                    return Ok(Expr::EnumVal(*eid, vidx));
                }
                if let Some(&fid) = self.fn_map.get(&member) {
                    return Ok(Expr::FnRef(fid));
                }
                Err(format!("unresolved qualified identifier `{prefix}::{member}`"))
            }
            RawExpr::Ident(name) => {
                if let Some(slot) = locals.iter().rposition(|n| n == &name) {
                    return Ok(Expr::Local(slot));
                }
                if let Some(&cid) = self.const_map.get(&name) {
                    return Ok(Expr::Const(cid));
                }
                if let Some(&fid) = self.fn_map.get(&name) {
                    return Ok(Expr::FnRef(fid));
                }
                Err(format!("unresolved identifier `{name}`"))
            }
            RawExpr::List(elems) => {
                let mut out = Vec::with_capacity(elems.len());
                for e in elems {
                    out.push(self.resolve_expr(e, locals)?);
                }
                Ok(Expr::List(out))
            }
            RawExpr::Unary(op, inner) => {
                Ok(Expr::Unary(op, Box::new(self.resolve_expr(*inner, locals)?)))
            }
            RawExpr::Binary(op, l, r) => Ok(Expr::Binary(
                op,
                Box::new(self.resolve_expr(*l, locals)?),
                Box::new(self.resolve_expr(*r, locals)?),
            )),
            RawExpr::Field(obj, field) => {
                let fid = self.intern_field(&field);
                Ok(Expr::Field(Box::new(self.resolve_expr(*obj, locals)?), fid))
            }
            RawExpr::Index(obj, idx) => Ok(Expr::Index(
                Box::new(self.resolve_expr(*obj, locals)?),
                Box::new(self.resolve_expr(*idx, locals)?),
            )),
            RawExpr::Call(callee, args) => {
                if callee == "select" {
                    if args.len() != 3 {
                        return Err(format!("select expects 3 args, got {}", args.len()));
                    }
                    let mut it = args.into_iter();
                    let c = self.resolve_expr(it.next().unwrap(), locals)?;
                    let t = self.resolve_expr(it.next().unwrap(), locals)?;
                    let e = self.resolve_expr(it.next().unwrap(), locals)?;
                    return Ok(Expr::Select(Box::new(c), Box::new(t), Box::new(e)));
                }
                let mut resolved_args = Vec::with_capacity(args.len());
                for a in args {
                    resolved_args.push(self.resolve_expr(a, locals)?);
                }
                if let Some(&sid) = self.struct_map.get(&callee) {
                    return Ok(Expr::MakeStruct(sid, resolved_args));
                }
                if let Some(&fid) = self.fn_map.get(&callee) {
                    return Ok(Expr::CallFn(fid, resolved_args));
                }
                if let Some(b) = resolve_builtin(&callee) {
                    return Ok(Expr::CallBuiltin(b, resolved_args));
                }
                Err(format!("unresolved callee `{callee}`"))
            }
        }
    }
}

fn resolve_builtin(name: &str) -> Option<Builtin> {
    Some(match name {
        "len" => Builtin::Len,
        "push" => Builtin::Push,
        "concat" => Builtin::Concat,
        "slice" => Builtin::Slice,
        "set_at" => Builtin::SetAt,
        "fold" => Builtin::Fold,
        "has_hinge" => Builtin::HasHinge,
        "structural_eq" => Builtin::StructuralEq,
        "num_part" => Builtin::NumPart,
        "den_part" => Builtin::DenPart,
        "abs" => Builtin::Abs,
        "min" => Builtin::Min,
        "max" => Builtin::Max,
        "sgn" => Builtin::Sgn,
        "u16_le_nums" => Builtin::U16LeNums,
        "u32_le_nums" => Builtin::U32LeNums,
        "i32_le_nums" => Builtin::I32LeNums,
        "i64_le_nums" => Builtin::I64LeNums,
        "cli_args" => Builtin::CliArgs,
        "read_file" => Builtin::ReadFile,
        "write_executable_elf" => Builtin::WriteExecutableElf,
        _ => return None,
    })
}

pub fn parse(toks: &[Token]) -> Result<Program, String> {
    let mut p = Parser::new(toks);
    let mut raw_consts = Vec::new();
    let mut raw_structs = Vec::new();
    let mut raw_enums = Vec::new();
    let mut raw_fns = Vec::new();

    p.skip_newlines();
    while !matches!(p.peek(), TokKind::Eof) {
        match p.peek() {
            TokKind::Use => p.parse_use()?,
            TokKind::Const => raw_consts.push(p.parse_const()?),
            TokKind::Struct => raw_structs.push(p.parse_struct()?),
            TokKind::Enum => raw_enums.push(p.parse_enum()?),
            TokKind::Dec => raw_fns.push(p.parse_dec()?),
            other => {
                return Err(format!(
                    "line {}: unexpected top-level token {other:?}",
                    p.line()
                ));
            }
        }
        p.skip_newlines();
    }

    let mut resolver = Resolver {
        const_map: HashMap::new(),
        struct_map: HashMap::new(),
        enum_map: HashMap::new(),
        fn_map: HashMap::new(),
        field_syms: HashMap::new(),
    };
    for (i, c) in raw_consts.iter().enumerate() {
        resolver.const_map.insert(c.name.clone(), i);
    }
    for (i, s) in raw_structs.iter().enumerate() {
        resolver.struct_map.insert(s.name.clone(), i);
        for f in &s.fields {
            resolver.intern_field(f);
        }
    }
    for (i, en) in raw_enums.iter().enumerate() {
        let mut vmap = HashMap::new();
        for (vi, vname) in en.variants.iter().enumerate() {
            vmap.insert(vname.clone(), vi);
        }
        resolver.enum_map.insert(en.name.clone(), (i, vmap));
    }
    for (tname, line) in &p.named_types {
        if tname != "num"
            && !resolver.struct_map.contains_key(tname)
            && !resolver.enum_map.contains_key(tname)
        {
            return Err(format!(
                "line {line}: unknown type `{tname}`; only `num`, `struct`, and `enum` exist in pure-num Dec"
            ));
        }
    }
    for (i, f) in raw_fns.iter().enumerate() {
        resolver.fn_map.insert(f.name.clone(), i);
    }

    let main_fn = *resolver
        .fn_map
        .get("main")
        .ok_or_else(|| "missing `dec main()`".to_string())?;

    let mut consts = Vec::with_capacity(raw_consts.len());
    for c in raw_consts {
        consts.push(resolver.resolve_expr(c.expr, &[])?);
    }

    let mut fns = Vec::with_capacity(raw_fns.len());
    for f in raw_fns {
        let param_count = f.params.len();
        let mut locals = f.params;
        let mut stmts = Vec::with_capacity(f.stmts.len());
        for s in f.stmts {
            match s {
                RawStmt::Let(vname, e) => {
                    let re = resolver.resolve_expr(e, &locals)?;
                    let slot = locals.len();
                    locals.push(vname);
                    stmts.push(Stmt::Let(slot, re));
                }
                RawStmt::Assert(e, line) => {
                    let re = resolver.resolve_expr(e, &locals)?;
                    stmts.push(Stmt::Assert(re, line));
                }
                RawStmt::Expr(e) => {
                    let re = resolver.resolve_expr(e, &locals)?;
                    stmts.push(Stmt::Expr(re));
                }
            }
        }
        fns.push(FnDef {
            name: f.name,
            param_count,
            num_locals: locals.len(),
            stmts,
        });
    }

    let num_field_syms = resolver.field_syms.len();
    let mut struct_field_counts = Vec::with_capacity(raw_structs.len());
    let mut struct_field_slots = Vec::with_capacity(raw_structs.len());
    for s in raw_structs {
        struct_field_counts.push(s.fields.len());
        let mut row = vec![None; num_field_syms];
        for (idx, fname) in s.fields.iter().enumerate() {
            let sym = resolver.field_syms[fname];
            row[sym] = Some(idx);
        }
        struct_field_slots.push(row);
    }

    Ok(Program {
        consts,
        struct_field_counts,
        struct_field_slots,
        fns,
        main_fn,
    })
}
