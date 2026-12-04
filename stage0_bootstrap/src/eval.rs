//! Tail-call-optimized pure-`num` Stage-0 bootstrap evaluator strictly for `self_host/aodc_self.dec`.

use std::cmp::Ordering;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::rc::Rc;

use crate::parser::{BinOp, Builtin, Expr, Program, Stmt, UnOp};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumVal {
    Rat(i128, i128),
    Hinge,
}

impl NumVal {
    pub fn int(n: i128) -> Self {
        NumVal::Rat(n, 1)
    }

    pub fn indicator(b: bool) -> Self {
        NumVal::Rat(if b { 1 } else { 0 }, 1)
    }

    pub fn reduced(mut p: i128, mut q: i128) -> Result<Self, String> {
        if q == 0 {
            return Err("division by zero".to_string());
        }
        if q < 0 {
            p = p.checked_neg().ok_or_else(|| "numerator negation overflow".to_string())?;
            q = q.checked_neg().ok_or_else(|| "denominator negation overflow".to_string())?;
        }
        if p == 0 {
            return Ok(NumVal::Rat(0, 1));
        }
        let g = gcd_u128(p.unsigned_abs(), q.unsigned_abs()) as i128;
        Ok(NumVal::Rat(p / g, q / g))
    }
}

#[derive(Debug, Clone)]
pub enum Val {
    Unit,
    Num(NumVal),
    Enum(usize, usize),
    /// Compact internal storage for `[num]` sequences whose elements are integers in `0..=255`.
    /// Semantically 100% indistinguishable from `Val::List` of `Val::Num(NumVal::Rat(b, 1))`.
    ByteSeq(Rc<Vec<u8>>),
    List(Rc<Vec<Val>>),
    Struct(usize, Rc<Vec<Val>>),
    FnRef(usize),
}

impl PartialEq for Val {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Val::Unit, Val::Unit) => true,
            (Val::Num(a), Val::Num(b)) => a == b,
            (Val::Enum(e1, v1), Val::Enum(e2, v2)) => e1 == e2 && v1 == v2,
            (Val::ByteSeq(a), Val::ByteSeq(b)) => a == b,
            (Val::List(a), Val::List(b)) => a == b,
            (Val::ByteSeq(bs), Val::List(xs)) | (Val::List(xs), Val::ByteSeq(bs)) => {
                bs.len() == xs.len()
                    && bs
                        .iter()
                        .zip(xs.iter())
                        .all(|(&b, v)| matches!(v, Val::Num(NumVal::Rat(n, 1)) if *n == b as i128))
            }
            (Val::Struct(s1, f1), Val::Struct(s2, f2)) => s1 == s2 && f1 == f2,
            (Val::FnRef(a), Val::FnRef(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for Val {}

struct Machine<'a> {
    prog: &'a Program,
    consts: Vec<Val>,
    cli_args: Val,
}

pub fn run_program(prog: &Program, cli_args: Vec<Vec<u8>>) -> Result<Val, String> {
    let mut m = Machine {
        prog,
        consts: Vec::with_capacity(prog.consts.len()),
        cli_args: Val::List(Rc::new(
            cli_args
                .into_iter()
                .map(|b| Val::ByteSeq(Rc::new(b)))
                .collect(),
        )),
    };
    for cexpr in &prog.consts {
        let v = m.eval_expr(cexpr, &[])?;
        m.consts.push(v);
    }
    m.call_fn(prog.main_fn, Vec::new())
}

impl<'a> Machine<'a> {
    fn call_fn(&self, mut fn_id: usize, mut args: Vec<Val>) -> Result<Val, String> {
        loop {
            let f = &self.prog.fns[fn_id];
            if args.len() != f.param_count {
                return Err(format!(
                    "function `{}` expected {} args, got {}",
                    f.name,
                    f.param_count,
                    args.len()
                ));
            }
            let mut locals = Vec::with_capacity(f.num_locals);
            locals.append(&mut args);
            locals.resize(f.num_locals, Val::Unit);

            if f.stmts.is_empty() {
                return Ok(Val::Unit);
            }
            let last_idx = f.stmts.len() - 1;
            for stmt in &f.stmts[..last_idx] {
                match stmt {
                    Stmt::Let(slot, e) => {
                        locals[*slot] = self.eval_expr(e, &locals)?;
                    }
                    Stmt::Assert(e, line) => {
                        let v = self.eval_expr(e, &locals)?;
                        if !as_indicator(&v, *line)? {
                            return Err(format!("assertion failed in `{}` at line {line}", f.name));
                        }
                    }
                    Stmt::Expr(e) => {
                        let _ = self.eval_expr(e, &locals)?;
                    }
                }
            }

            match &f.stmts[last_idx] {
                Stmt::Let(slot, e) => {
                    locals[*slot] = self.eval_expr(e, &locals)?;
                    return Ok(Val::Unit);
                }
                Stmt::Assert(e, line) => {
                    let v = self.eval_expr(e, &locals)?;
                    if !as_indicator(&v, *line)? {
                        return Err(format!("assertion failed in `{}` at line {line}", f.name));
                    }
                    return Ok(Val::Unit);
                }
                Stmt::Expr(tail_ref) => {
                    let mut tail: &Expr = tail_ref;
                    loop {
                        match tail {
                            Expr::Select(cond, t_br, e_br) => {
                                let c = self.eval_expr(cond, &locals)?;
                                if as_indicator(&c, 0)? {
                                    tail = t_br;
                                } else {
                                    tail = e_br;
                                }
                            }
                            Expr::CallFn(next_fn, arg_exprs) => {
                                let mut next_args = Vec::with_capacity(arg_exprs.len());
                                for ae in arg_exprs {
                                    next_args.push(self.eval_expr(ae, &locals)?);
                                }
                                fn_id = *next_fn;
                                args = next_args;
                                break;
                            }
                            other => return self.eval_expr(other, &locals),
                        }
                    }
                }
            }
        }
    }

    fn eval_expr(&self, expr: &Expr, locals: &[Val]) -> Result<Val, String> {
        match expr {
            Expr::Int(v) => Ok(Val::Num(NumVal::int(*v))),
            Expr::Hinge => Ok(Val::Num(NumVal::Hinge)),
            Expr::Str(bs) => Ok(Val::ByteSeq(Rc::new(bs.clone()))),
            Expr::EnumVal(eid, vidx) => Ok(Val::Enum(*eid, *vidx)),
            Expr::Local(slot) => Ok(locals[*slot].clone()),
            Expr::Const(cid) => Ok(self.consts[*cid].clone()),
            Expr::FnRef(fid) => Ok(Val::FnRef(*fid)),
            Expr::List(elems) => {
                if elems.is_empty() {
                    return Ok(Val::List(Rc::new(Vec::new())));
                }
                let mut out = Vec::with_capacity(elems.len());
                let mut all_octets = true;
                for e in elems {
                    let v = self.eval_expr(e, locals)?;
                    if !matches!(v, Val::Num(NumVal::Rat(b, 1)) if (0..=255).contains(&b)) {
                        all_octets = false;
                    }
                    out.push(v);
                }
                if all_octets {
                    let mut bs = Vec::with_capacity(out.len());
                    for v in out {
                        if let Val::Num(NumVal::Rat(b, 1)) = v {
                            bs.push(b as u8);
                        }
                    }
                    Ok(Val::ByteSeq(Rc::new(bs)))
                } else {
                    Ok(Val::List(Rc::new(out)))
                }
            }
            Expr::Unary(op, inner) => {
                let v = self.eval_expr(inner, locals)?;
                match op {
                    UnOp::Neg => {
                        let (p, q) = as_rat(&v)?;
                        Ok(Val::Num(NumVal::Rat(
                            p.checked_neg()
                                .ok_or_else(|| "negation overflow".to_string())?,
                            q,
                        )))
                    }
                    UnOp::Not => Ok(Val::Num(NumVal::indicator(!as_indicator(&v, 0)?))),
                }
            }
            Expr::Binary(BinOp::And, l, r) => {
                let lv = self.eval_expr(l, locals)?;
                if !as_indicator(&lv, 0)? {
                    return Ok(Val::Num(NumVal::int(0)));
                }
                let rv = self.eval_expr(r, locals)?;
                Ok(Val::Num(NumVal::indicator(as_indicator(&rv, 0)?)))
            }
            Expr::Binary(BinOp::Or, l, r) => {
                let lv = self.eval_expr(l, locals)?;
                if as_indicator(&lv, 0)? {
                    return Ok(Val::Num(NumVal::int(1)));
                }
                let rv = self.eval_expr(r, locals)?;
                Ok(Val::Num(NumVal::indicator(as_indicator(&rv, 0)?)))
            }
            Expr::Binary(op, l, r) => {
                let lv = self.eval_expr(l, locals)?;
                let rv = self.eval_expr(r, locals)?;
                match op {
                    BinOp::Eq => Ok(Val::Num(NumVal::indicator(lv == rv))),
                    BinOp::Ne => Ok(Val::Num(NumVal::indicator(lv != rv))),
                    BinOp::Add => {
                        let (p1, q1) = as_rat(&lv)?;
                        let (p2, q2) = as_rat(&rv)?;
                        if q1 == 1 && q2 == 1 {
                            Ok(Val::Num(NumVal::int(
                                p1.checked_add(p2)
                                    .ok_or_else(|| "add overflow".to_string())?,
                            )))
                        } else {
                            let num = p1
                                .checked_mul(q2)
                                .and_then(|a| p2.checked_mul(q1).and_then(|b| a.checked_add(b)))
                                .ok_or_else(|| "rational add overflow".to_string())?;
                            let den = q1
                                .checked_mul(q2)
                                .ok_or_else(|| "rational add den overflow".to_string())?;
                            Ok(Val::Num(NumVal::reduced(num, den)?))
                        }
                    }
                    BinOp::Sub => {
                        let (p1, q1) = as_rat(&lv)?;
                        let (p2, q2) = as_rat(&rv)?;
                        if q1 == 1 && q2 == 1 {
                            Ok(Val::Num(NumVal::int(
                                p1.checked_sub(p2)
                                    .ok_or_else(|| "sub overflow".to_string())?,
                            )))
                        } else {
                            let num = p1
                                .checked_mul(q2)
                                .and_then(|a| p2.checked_mul(q1).and_then(|b| a.checked_sub(b)))
                                .ok_or_else(|| "rational sub overflow".to_string())?;
                            let den = q1
                                .checked_mul(q2)
                                .ok_or_else(|| "rational sub den overflow".to_string())?;
                            Ok(Val::Num(NumVal::reduced(num, den)?))
                        }
                    }
                    BinOp::Mul => {
                        let (p1, q1) = as_rat(&lv)?;
                        let (p2, q2) = as_rat(&rv)?;
                        if q1 == 1 && q2 == 1 {
                            Ok(Val::Num(NumVal::int(
                                p1.checked_mul(p2)
                                    .ok_or_else(|| "mul overflow".to_string())?,
                            )))
                        } else {
                            let num = p1
                                .checked_mul(p2)
                                .ok_or_else(|| "rational mul overflow".to_string())?;
                            let den = q1
                                .checked_mul(q2)
                                .ok_or_else(|| "rational mul den overflow".to_string())?;
                            Ok(Val::Num(NumVal::reduced(num, den)?))
                        }
                    }
                    BinOp::Div => {
                        let (p1, q1) = as_rat(&lv)?;
                        let (p2, q2) = as_rat(&rv)?;
                        if p2 == 0 {
                            return Err("division by zero".to_string());
                        }
                        let num = p1
                            .checked_mul(q2)
                            .ok_or_else(|| "rational div overflow".to_string())?;
                        let den = q1
                            .checked_mul(p2)
                            .ok_or_else(|| "rational div den overflow".to_string())?;
                        Ok(Val::Num(NumVal::reduced(num, den)?))
                    }
                    BinOp::FloorDiv => {
                        let (q, _) = floor_div_rem(as_int(&lv)?, as_int(&rv)?)?;
                        Ok(Val::Num(NumVal::int(q)))
                    }
                    BinOp::Mod => {
                        let (_, rem) = floor_div_rem(as_int(&lv)?, as_int(&rv)?)?;
                        Ok(Val::Num(NumVal::int(rem)))
                    }
                    BinOp::Lt => Ok(Val::Num(NumVal::indicator(
                        cmp_rat(as_rat(&lv)?, as_rat(&rv)?)? == Ordering::Less,
                    ))),
                    BinOp::Le => Ok(Val::Num(NumVal::indicator(
                        cmp_rat(as_rat(&lv)?, as_rat(&rv)?)? != Ordering::Greater,
                    ))),
                    BinOp::Gt => Ok(Val::Num(NumVal::indicator(
                        cmp_rat(as_rat(&lv)?, as_rat(&rv)?)? == Ordering::Greater,
                    ))),
                    BinOp::Ge => Ok(Val::Num(NumVal::indicator(
                        cmp_rat(as_rat(&lv)?, as_rat(&rv)?)? != Ordering::Less,
                    ))),
                    BinOp::Cmp => {
                        let ord = match cmp_rat(as_rat(&lv)?, as_rat(&rv)?)? {
                            Ordering::Less => -1,
                            Ordering::Equal => 0,
                            Ordering::Greater => 1,
                        };
                        Ok(Val::Num(NumVal::int(ord)))
                    }
                    BinOp::And | BinOp::Or => unreachable!(),
                }
            }
            Expr::Field(obj, field_sym) => {
                let ov = self.eval_expr(obj, locals)?;
                match ov {
                    Val::Struct(sid, fields) => {
                        let slot = self.prog.struct_field_slots[sid][*field_sym].ok_or_else(
                            || format!("missing field symbol {field_sym} on struct {sid}"),
                        )?;
                        Ok(fields[slot].clone())
                    }
                    other => Err(format!("field access on non-struct: {other:?}")),
                }
            }
            Expr::Index(obj, idx_e) => {
                let ov = self.eval_expr(obj, locals)?;
                let idx = as_usize(&self.eval_expr(idx_e, locals)?)?;
                match ov {
                    Val::List(xs) => xs
                        .get(idx)
                        .cloned()
                        .ok_or_else(|| format!("list index {idx} out of bounds (len={})", xs.len())),
                    Val::ByteSeq(bs) => bs
                        .get(idx)
                        .map(|&b| Val::Num(NumVal::int(b as i128)))
                        .ok_or_else(|| format!("list index {idx} out of bounds (len={})", bs.len())),
                    other => Err(format!("indexing on non-list value: {other:?}")),
                }
            }
            Expr::Select(cond, t_br, e_br) => {
                let c = self.eval_expr(cond, locals)?;
                if as_indicator(&c, 0)? {
                    self.eval_expr(t_br, locals)
                } else {
                    self.eval_expr(e_br, locals)
                }
            }
            Expr::MakeStruct(sid, arg_exprs) => {
                let expected = self.prog.struct_field_counts[*sid];
                if arg_exprs.len() != expected {
                    return Err(format!(
                        "struct {sid} expected {expected} fields, got {}",
                        arg_exprs.len()
                    ));
                }
                let mut fields = Vec::with_capacity(arg_exprs.len());
                for ae in arg_exprs {
                    fields.push(self.eval_expr(ae, locals)?);
                }
                Ok(Val::Struct(*sid, Rc::new(fields)))
            }
            Expr::CallFn(fid, arg_exprs) => {
                let mut args = Vec::with_capacity(arg_exprs.len());
                for ae in arg_exprs {
                    args.push(self.eval_expr(ae, locals)?);
                }
                self.call_fn(*fid, args)
            }
            Expr::CallBuiltin(b, arg_exprs) => self.eval_builtin(*b, arg_exprs, locals),
        }
    }

    fn eval_builtin(&self, b: Builtin, arg_exprs: &[Expr], locals: &[Val]) -> Result<Val, String> {
        match b {
            Builtin::Len => {
                expect_arity("len", arg_exprs, 1)?;
                match self.eval_expr(&arg_exprs[0], locals)? {
                    Val::List(xs) => Ok(Val::Num(NumVal::int(xs.len() as i128))),
                    Val::ByteSeq(bs) => Ok(Val::Num(NumVal::int(bs.len() as i128))),
                    other => Err(format!("len() unsupported on {other:?}")),
                }
            }
            Builtin::Push => {
                expect_arity("push", arg_exprs, 2)?;
                let seq = self.eval_expr(&arg_exprs[0], locals)?;
                let elem = self.eval_expr(&arg_exprs[1], locals)?;
                match seq {
                    Val::ByteSeq(mut bs) => {
                        if let Val::Num(NumVal::Rat(v, 1)) = elem
                            && (0..=255).contains(&v)
                        {
                            Rc::make_mut(&mut bs).push(v as u8);
                            Ok(Val::ByteSeq(bs))
                        } else {
                            let mut xs: Vec<Val> = bs
                                .iter()
                                .map(|&b| Val::Num(NumVal::int(b as i128)))
                                .collect();
                            xs.push(elem);
                            Ok(Val::List(Rc::new(xs)))
                        }
                    }
                    Val::List(mut xs) => {
                        if xs.is_empty()
                            && let Val::Num(NumVal::Rat(v, 1)) = elem
                            && (0..=255).contains(&v)
                        {
                            return Ok(Val::ByteSeq(Rc::new(vec![v as u8])));
                        }
                        Rc::make_mut(&mut xs).push(elem);
                        Ok(Val::List(xs))
                    }
                    other => Err(format!("push() arg0 must be list, got {other:?}")),
                }
            }
            Builtin::Concat => {
                expect_arity("concat", arg_exprs, 2)?;
                let a = self.eval_expr(&arg_exprs[0], locals)?;
                let b = self.eval_expr(&arg_exprs[1], locals)?;
                match (a, b) {
                    (Val::ByteSeq(ba), Val::ByteSeq(bb)) => {
                        let mut out = Vec::with_capacity(ba.len() + bb.len());
                        out.extend_from_slice(&ba);
                        out.extend_from_slice(&bb);
                        Ok(Val::ByteSeq(Rc::new(out)))
                    }
                    (Val::ByteSeq(ba), Val::List(xb)) if xb.is_empty() => Ok(Val::ByteSeq(ba)),
                    (Val::List(xa), Val::ByteSeq(bb)) if xa.is_empty() => Ok(Val::ByteSeq(bb)),
                    (va, vb) => {
                        let xa = to_val_vec(va)?;
                        let xb = to_val_vec(vb)?;
                        let mut out = Vec::with_capacity(xa.len() + xb.len());
                        out.extend(xa);
                        out.extend(xb);
                        Ok(Val::List(Rc::new(out)))
                    }
                }
            }
            Builtin::Slice => {
                expect_arity("slice", arg_exprs, 3)?;
                let seq = self.eval_expr(&arg_exprs[0], locals)?;
                let lo = as_usize(&self.eval_expr(&arg_exprs[1], locals)?)?;
                let hi = as_usize(&self.eval_expr(&arg_exprs[2], locals)?)?;
                match seq {
                    Val::ByteSeq(bs) => {
                        if lo > hi || hi > bs.len() {
                            return Err(format!(
                                "slice({lo}, {hi}) out of bounds (len={})",
                                bs.len()
                            ));
                        }
                        Ok(Val::ByteSeq(Rc::new(bs[lo..hi].to_vec())))
                    }
                    Val::List(xs) => {
                        if lo > hi || hi > xs.len() {
                            return Err(format!(
                                "slice({lo}, {hi}) out of bounds (len={})",
                                xs.len()
                            ));
                        }
                        Ok(Val::List(Rc::new(xs[lo..hi].to_vec())))
                    }
                    other => Err(format!("slice() arg0 must be list, got {other:?}")),
                }
            }
            Builtin::SetAt => {
                expect_arity("set_at", arg_exprs, 3)?;
                let seq = self.eval_expr(&arg_exprs[0], locals)?;
                let idx = as_usize(&self.eval_expr(&arg_exprs[1], locals)?)?;
                let val = self.eval_expr(&arg_exprs[2], locals)?;
                match seq {
                    Val::ByteSeq(mut bs) => {
                        if idx >= bs.len() {
                            return Err(format!(
                                "set_at index {idx} out of bounds (len={})",
                                bs.len()
                            ));
                        }
                        if let Val::Num(NumVal::Rat(v, 1)) = val
                            && (0..=255).contains(&v)
                        {
                            Rc::make_mut(&mut bs)[idx] = v as u8;
                            Ok(Val::ByteSeq(bs))
                        } else {
                            let mut xs: Vec<Val> = bs
                                .iter()
                                .map(|&b| Val::Num(NumVal::int(b as i128)))
                                .collect();
                            xs[idx] = val;
                            Ok(Val::List(Rc::new(xs)))
                        }
                    }
                    Val::List(mut xs) => {
                        let vec = Rc::make_mut(&mut xs);
                        if idx >= vec.len() {
                            return Err(format!(
                                "set_at index {idx} out of bounds (len={})",
                                vec.len()
                            ));
                        }
                        vec[idx] = val;
                        Ok(Val::List(xs))
                    }
                    other => Err(format!("set_at() arg0 must be list, got {other:?}")),
                }
            }
            Builtin::Fold => {
                expect_arity("fold", arg_exprs, 3)?;
                let seq = self.eval_expr(&arg_exprs[0], locals)?;
                let mut acc = self.eval_expr(&arg_exprs[1], locals)?;
                let fid = match self.eval_expr(&arg_exprs[2], locals)? {
                    Val::FnRef(fid) => fid,
                    other => return Err(format!("fold() arg2 must be fn ref, got {other:?}")),
                };
                match seq {
                    Val::ByteSeq(bs) => {
                        for &b in bs.iter() {
                            acc = self.call_fn(fid, vec![acc, Val::Num(NumVal::int(b as i128))])?;
                        }
                    }
                    Val::List(xs) => {
                        for elem in xs.iter() {
                            acc = self.call_fn(fid, vec![acc, elem.clone()])?;
                        }
                    }
                    other => return Err(format!("fold() arg0 must be list, got {other:?}")),
                }
                Ok(acc)
            }
            Builtin::HasHinge => {
                expect_arity("has_hinge", arg_exprs, 1)?;
                let v = self.eval_expr(&arg_exprs[0], locals)?;
                match v {
                    Val::Num(n) => Ok(Val::Num(NumVal::indicator(matches!(n, NumVal::Hinge)))),
                    other => Err(format!("has_hinge() expected num, got {other:?}")),
                }
            }
            Builtin::StructuralEq => {
                expect_arity("structural_eq", arg_exprs, 2)?;
                let a = self.eval_expr(&arg_exprs[0], locals)?;
                let b = self.eval_expr(&arg_exprs[1], locals)?;
                Ok(Val::Num(NumVal::indicator(a == b)))
            }
            Builtin::NumPart => {
                expect_arity("num_part", arg_exprs, 1)?;
                let (p, _) = as_rat(&self.eval_expr(&arg_exprs[0], locals)?)?;
                Ok(Val::Num(NumVal::int(p)))
            }
            Builtin::DenPart => {
                expect_arity("den_part", arg_exprs, 1)?;
                let (_, q) = as_rat(&self.eval_expr(&arg_exprs[0], locals)?)?;
                Ok(Val::Num(NumVal::int(q)))
            }
            Builtin::Abs => {
                expect_arity("abs", arg_exprs, 1)?;
                let (p, q) = as_rat(&self.eval_expr(&arg_exprs[0], locals)?)?;
                Ok(Val::Num(NumVal::Rat(p.abs(), q)))
            }
            Builtin::Min => {
                expect_arity("min", arg_exprs, 2)?;
                let a = self.eval_expr(&arg_exprs[0], locals)?;
                let b = self.eval_expr(&arg_exprs[1], locals)?;
                if cmp_rat(as_rat(&a)?, as_rat(&b)?)? != Ordering::Greater {
                    Ok(a)
                } else {
                    Ok(b)
                }
            }
            Builtin::Max => {
                expect_arity("max", arg_exprs, 2)?;
                let a = self.eval_expr(&arg_exprs[0], locals)?;
                let b = self.eval_expr(&arg_exprs[1], locals)?;
                if cmp_rat(as_rat(&a)?, as_rat(&b)?)? != Ordering::Less {
                    Ok(a)
                } else {
                    Ok(b)
                }
            }
            Builtin::Sgn => {
                expect_arity("sgn", arg_exprs, 1)?;
                let (p, _) = as_rat(&self.eval_expr(&arg_exprs[0], locals)?)?;
                let s = if p < 0 {
                    -1
                } else if p > 0 {
                    1
                } else {
                    0
                };
                Ok(Val::Num(NumVal::int(s)))
            }
            Builtin::U16LeNums => {
                expect_arity("u16_le_nums", arg_exprs, 1)?;
                let v = as_int(&self.eval_expr(&arg_exprs[0], locals)?)?;
                if !(0..=u16::MAX as i128).contains(&v) {
                    return Err(format!("u16_le_nums({v}) out of range"));
                }
                Ok(Val::ByteSeq(Rc::new((v as u16).to_le_bytes().to_vec())))
            }
            Builtin::U32LeNums => {
                expect_arity("u32_le_nums", arg_exprs, 1)?;
                let v = as_int(&self.eval_expr(&arg_exprs[0], locals)?)?;
                if !(0..=u32::MAX as i128).contains(&v) {
                    return Err(format!("u32_le_nums({v}) out of range"));
                }
                Ok(Val::ByteSeq(Rc::new((v as u32).to_le_bytes().to_vec())))
            }
            Builtin::I32LeNums => {
                expect_arity("i32_le_nums", arg_exprs, 1)?;
                let v = as_int(&self.eval_expr(&arg_exprs[0], locals)?)?;
                if !(i32::MIN as i128..=i32::MAX as i128).contains(&v) {
                    return Err(format!("i32_le_nums({v}) out of range"));
                }
                Ok(Val::ByteSeq(Rc::new((v as i32).to_le_bytes().to_vec())))
            }
            Builtin::I64LeNums => {
                expect_arity("i64_le_nums", arg_exprs, 1)?;
                let v = as_int(&self.eval_expr(&arg_exprs[0], locals)?)?;
                if !(i64::MIN as i128..=i64::MAX as i128).contains(&v) {
                    return Err(format!("i64_le_nums({v}) out of range"));
                }
                Ok(Val::ByteSeq(Rc::new((v as i64).to_le_bytes().to_vec())))
            }
            Builtin::CliArgs => {
                expect_arity("cli_args", arg_exprs, 0)?;
                Ok(self.cli_args.clone())
            }
            Builtin::ReadFile => {
                expect_arity("read_file", arg_exprs, 1)?;
                let pbytes = encode_num_seq_to_bytes(&self.eval_expr(&arg_exprs[0], locals)?)?;
                let pstr = std::str::from_utf8(&pbytes)
                    .map_err(|_| "read_file path is not valid UTF-8".to_string())?;
                let data =
                    fs::read(Path::new(pstr)).map_err(|e| format!("read_file({pstr}): {e}"))?;
                Ok(Val::ByteSeq(Rc::new(data)))
            }
            Builtin::WriteExecutableElf => {
                expect_arity("write_executable_elf", arg_exprs, 2)?;
                let pbytes = encode_num_seq_to_bytes(&self.eval_expr(&arg_exprs[0], locals)?)?;
                let pstr = std::str::from_utf8(&pbytes)
                    .map_err(|_| "write_executable_elf path is not valid UTF-8".to_string())?;
                let img = encode_num_seq_to_bytes(&self.eval_expr(&arg_exprs[1], locals)?)?;
                let path = Path::new(pstr);
                if let Some(parent) = path.parent()
                    && !parent.as_os_str().is_empty()
                {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("create_dir_all({}): {e}", parent.display()))?;
                }
                fs::write(path, img.as_slice())
                    .map_err(|e| format!("write_executable_elf({pstr}): {e}"))?;
                let mut perms = fs::metadata(path)
                    .map_err(|e| format!("metadata({pstr}): {e}"))?
                    .permissions();
                perms.set_mode(0o755);
                fs::set_permissions(path, perms).map_err(|e| format!("chmod({pstr}): {e}"))?;
                Ok(Val::Num(NumVal::int(img.len() as i128)))
            }
        }
    }
}

fn expect_arity(name: &str, args: &[Expr], expected: usize) -> Result<(), String> {
    if args.len() != expected {
        Err(format!("{name}() expected {expected} args, got {}", args.len()))
    } else {
        Ok(())
    }
}

fn as_rat(v: &Val) -> Result<(i128, i128), String> {
    match v {
        Val::Num(NumVal::Rat(p, q)) => Ok((*p, *q)),
        Val::Num(NumVal::Hinge) => Err("arithmetic/ordering forbidden on 0_H".to_string()),
        other => Err(format!("expected num, got {other:?}")),
    }
}

fn as_int(v: &Val) -> Result<i128, String> {
    match v {
        Val::Num(NumVal::Rat(n, 1)) => Ok(*n),
        other => Err(format!("expected integer num, got {other:?}")),
    }
}

fn as_usize(v: &Val) -> Result<usize, String> {
    let n = as_int(v)?;
    usize::try_from(n).map_err(|_| format!("index {n} out of usize range"))
}

fn as_indicator(v: &Val, line: usize) -> Result<bool, String> {
    match v {
        Val::Num(NumVal::Rat(0, 1)) => Ok(false),
        Val::Num(NumVal::Rat(1, 1)) => Ok(true),
        other => Err(format!(
            "line {line}: expected indicator num in {{0, 1}}, got {other:?}"
        )),
    }
}

fn to_val_vec(v: Val) -> Result<Vec<Val>, String> {
    match v {
        Val::ByteSeq(bs) => Ok(bs
            .iter()
            .map(|&b| Val::Num(NumVal::int(b as i128)))
            .collect()),
        Val::List(xs) => Ok(xs.as_ref().clone()),
        other => Err(format!("expected list, got {other:?}")),
    }
}

fn encode_num_seq_to_bytes(v: &Val) -> Result<Vec<u8>, String> {
    match v {
        Val::ByteSeq(bs) => Ok(bs.as_ref().clone()),
        Val::List(xs) => {
            let mut out = Vec::with_capacity(xs.len());
            for item in xs.iter() {
                let b = as_int(item)?;
                if !(0..=255).contains(&b) {
                    return Err(format!("aod::sys octet encoding out of 0..=255: {b}"));
                }
                out.push(b as u8);
            }
            Ok(out)
        }
        other => Err(format!("aod::sys expected [num], got {other:?}")),
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn cmp_rat((p1, q1): (i128, i128), (p2, q2): (i128, i128)) -> Result<Ordering, String> {
    let lhs = p1
        .checked_mul(q2)
        .ok_or_else(|| "rational compare overflow".to_string())?;
    let rhs = p2
        .checked_mul(q1)
        .ok_or_else(|| "rational compare overflow".to_string())?;
    Ok(lhs.cmp(&rhs))
}

fn floor_div_rem(a: i128, b: i128) -> Result<(i128, i128), String> {
    if b == 0 {
        return Err("division by zero".to_string());
    }
    let mut q = a / b;
    let mut r = a % b;
    if r != 0 && ((r < 0) != (b < 0)) {
        q -= 1;
        r += b;
    }
    Ok((q, r))
}
