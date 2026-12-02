//! Tail-call-optimized Stage-0 bootstrap evaluator strictly for `self_host/aodc_self.dec`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::rc::Rc;

use crate::parser::{BinOp, Builtin, Expr, Program, Stmt, UnOp};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Val {
    Unit,
    Int(i128),
    Bool(bool),
    Addr8(i64, u32),
    Bytes(Rc<Vec<u8>>),
    List(Rc<Vec<Val>>),
    Struct(usize, Rc<Vec<Val>>),
    FnRef(usize),
}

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
                .map(|b| Val::Bytes(Rc::new(b)))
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
                        if !as_bool(&v, *line)? {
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
                    if !as_bool(&v, *line)? {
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
                                if as_bool(&c, 0)? {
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
            Expr::Int(v) => Ok(Val::Int(*v)),
            Expr::Addr8(v, w) => Ok(Val::Addr8(*v, *w)),
            Expr::Bool(b) => Ok(Val::Bool(*b)),
            Expr::Bytes(bs) => Ok(Val::Bytes(Rc::new(bs.clone()))),
            Expr::Local(slot) => Ok(locals[*slot].clone()),
            Expr::Const(cid) => Ok(self.consts[*cid].clone()),
            Expr::FnRef(fid) => Ok(Val::FnRef(*fid)),
            Expr::List(elems) => {
                let mut out = Vec::with_capacity(elems.len());
                for e in elems {
                    out.push(self.eval_expr(e, locals)?);
                }
                Ok(Val::List(Rc::new(out)))
            }
            Expr::Unary(op, inner) => {
                let v = self.eval_expr(inner, locals)?;
                match op {
                    UnOp::Neg => Ok(Val::Int(
                        as_int(&v)?
                            .checked_neg()
                            .ok_or_else(|| "integer negation overflow".to_string())?,
                    )),
                    UnOp::Not => Ok(Val::Bool(!as_bool(&v, 0)?)),
                }
            }
            Expr::Binary(BinOp::And, l, r) => {
                let lv = self.eval_expr(l, locals)?;
                if !as_bool(&lv, 0)? {
                    return Ok(Val::Bool(false));
                }
                let rv = self.eval_expr(r, locals)?;
                Ok(Val::Bool(as_bool(&rv, 0)?))
            }
            Expr::Binary(BinOp::Or, l, r) => {
                let lv = self.eval_expr(l, locals)?;
                if as_bool(&lv, 0)? {
                    return Ok(Val::Bool(true));
                }
                let rv = self.eval_expr(r, locals)?;
                Ok(Val::Bool(as_bool(&rv, 0)?))
            }
            Expr::Binary(op, l, r) => {
                let lv = self.eval_expr(l, locals)?;
                let rv = self.eval_expr(r, locals)?;
                match op {
                    BinOp::Eq => Ok(Val::Bool(lv == rv)),
                    BinOp::Ne => Ok(Val::Bool(lv != rv)),
                    BinOp::Add => Ok(Val::Int(
                        as_int(&lv)?
                            .checked_add(as_int(&rv)?)
                            .ok_or_else(|| "add overflow".to_string())?,
                    )),
                    BinOp::Sub => Ok(Val::Int(
                        as_int(&lv)?
                            .checked_sub(as_int(&rv)?)
                            .ok_or_else(|| "sub overflow".to_string())?,
                    )),
                    BinOp::Mul => Ok(Val::Int(
                        as_int(&lv)?
                            .checked_mul(as_int(&rv)?)
                            .ok_or_else(|| "mul overflow".to_string())?,
                    )),
                    BinOp::FloorDiv => {
                        let (q, _) = floor_div_rem(as_int(&lv)?, as_int(&rv)?)?;
                        Ok(Val::Int(q))
                    }
                    BinOp::Mod => {
                        let (_, rem) = floor_div_rem(as_int(&lv)?, as_int(&rv)?)?;
                        Ok(Val::Int(rem))
                    }
                    BinOp::Lt => Ok(Val::Bool(as_int(&lv)? < as_int(&rv)?)),
                    BinOp::Le => Ok(Val::Bool(as_int(&lv)? <= as_int(&rv)?)),
                    BinOp::Gt => Ok(Val::Bool(as_int(&lv)? > as_int(&rv)?)),
                    BinOp::Ge => Ok(Val::Bool(as_int(&lv)? >= as_int(&rv)?)),
                    BinOp::And | BinOp::Or => unreachable!(),
                }
            }
            Expr::Field(obj, field_sym) => {
                let ov = self.eval_expr(obj, locals)?;
                match ov {
                    Val::Struct(sid, fields) => {
                        let slot = self.prog.struct_field_slots[sid][*field_sym]
                            .ok_or_else(|| format!("missing field symbol {field_sym} on struct {sid}"))?;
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
                    Val::Bytes(bs) => bs
                        .get(idx)
                        .map(|&b| Val::Int(b as i128))
                        .ok_or_else(|| format!("bytes index {idx} out of bounds (len={})", bs.len())),
                    other => Err(format!("indexing on non-indexable value: {other:?}")),
                }
            }
            Expr::Select(cond, t_br, e_br) => {
                let c = self.eval_expr(cond, locals)?;
                if as_bool(&c, 0)? {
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
                    Val::List(xs) => Ok(Val::Int(xs.len() as i128)),
                    Val::Bytes(bs) => Ok(Val::Int(bs.len() as i128)),
                    other => Err(format!("len() unsupported on {other:?}")),
                }
            }
            Builtin::Push => {
                expect_arity("push", arg_exprs, 2)?;
                let mut list = match self.eval_expr(&arg_exprs[0], locals)? {
                    Val::List(xs) => xs,
                    other => return Err(format!("push() arg0 must be list, got {other:?}")),
                };
                let elem = self.eval_expr(&arg_exprs[1], locals)?;
                Rc::make_mut(&mut list).push(elem);
                Ok(Val::List(list))
            }
            Builtin::Slice => {
                expect_arity("slice", arg_exprs, 3)?;
                let list = match self.eval_expr(&arg_exprs[0], locals)? {
                    Val::List(xs) => xs,
                    other => return Err(format!("slice() arg0 must be list, got {other:?}")),
                };
                let lo = as_usize(&self.eval_expr(&arg_exprs[1], locals)?)?;
                let hi = as_usize(&self.eval_expr(&arg_exprs[2], locals)?)?;
                if lo > hi || hi > list.len() {
                    return Err(format!("slice({lo}, {hi}) out of bounds (len={})", list.len()));
                }
                Ok(Val::List(Rc::new(list[lo..hi].to_vec())))
            }
            Builtin::SetAt => {
                expect_arity("set_at", arg_exprs, 3)?;
                let mut list = match self.eval_expr(&arg_exprs[0], locals)? {
                    Val::List(xs) => xs,
                    other => return Err(format!("set_at() arg0 must be list, got {other:?}")),
                };
                let idx = as_usize(&self.eval_expr(&arg_exprs[1], locals)?)?;
                let val = self.eval_expr(&arg_exprs[2], locals)?;
                let vec = Rc::make_mut(&mut list);
                if idx >= vec.len() {
                    return Err(format!("set_at index {idx} out of bounds (len={})", vec.len()));
                }
                vec[idx] = val;
                Ok(Val::List(list))
            }
            Builtin::Fold => {
                expect_arity("fold", arg_exprs, 3)?;
                let list = match self.eval_expr(&arg_exprs[0], locals)? {
                    Val::List(xs) => xs,
                    other => return Err(format!("fold() arg0 must be list, got {other:?}")),
                };
                let mut acc = self.eval_expr(&arg_exprs[1], locals)?;
                let fid = match self.eval_expr(&arg_exprs[2], locals)? {
                    Val::FnRef(fid) => fid,
                    other => return Err(format!("fold() arg2 must be fn ref, got {other:?}")),
                };
                for elem in list.iter() {
                    acc = self.call_fn(fid, vec![acc, elem.clone()])?;
                }
                Ok(acc)
            }
            Builtin::ConcatBytes => {
                expect_arity("concat_bytes", arg_exprs, 2)?;
                let a = as_bytes(&self.eval_expr(&arg_exprs[0], locals)?)?;
                let b = as_bytes(&self.eval_expr(&arg_exprs[1], locals)?)?;
                let mut out = Vec::with_capacity(a.len() + b.len());
                out.extend_from_slice(&a);
                out.extend_from_slice(&b);
                Ok(Val::Bytes(Rc::new(out)))
            }
            Builtin::SliceBytes => {
                expect_arity("slice_bytes", arg_exprs, 3)?;
                let bs = as_bytes(&self.eval_expr(&arg_exprs[0], locals)?)?;
                let lo = as_usize(&self.eval_expr(&arg_exprs[1], locals)?)?;
                let hi = as_usize(&self.eval_expr(&arg_exprs[2], locals)?)?;
                if lo > hi || hi > bs.len() {
                    return Err(format!(
                        "slice_bytes({lo}, {hi}) out of bounds (len={})",
                        bs.len()
                    ));
                }
                Ok(Val::Bytes(Rc::new(bs[lo..hi].to_vec())))
            }
            Builtin::Octets => {
                expect_arity("octets", arg_exprs, 1)?;
                let list = match self.eval_expr(&arg_exprs[0], locals)? {
                    Val::List(xs) => xs,
                    other => return Err(format!("octets() arg0 must be list, got {other:?}")),
                };
                let mut out = Vec::with_capacity(list.len());
                for item in list.iter() {
                    let v = as_int(item)?;
                    if !(0..=255).contains(&v) {
                        return Err(format!("octets() element {v} out of 0..=255"));
                    }
                    out.push(v as u8);
                }
                Ok(Val::Bytes(Rc::new(out)))
            }
            Builtin::PushOctet => {
                expect_arity("push_octet", arg_exprs, 2)?;
                let mut bs = as_bytes(&self.eval_expr(&arg_exprs[0], locals)?)?;
                let v = as_int(&self.eval_expr(&arg_exprs[1], locals)?)?;
                if !(0..=255).contains(&v) {
                    return Err(format!("push_octet() byte {v} out of 0..=255"));
                }
                Rc::make_mut(&mut bs).push(v as u8);
                Ok(Val::Bytes(bs))
            }
            Builtin::U16LeBytes => {
                expect_arity("u16_le_bytes", arg_exprs, 1)?;
                let v = as_int(&self.eval_expr(&arg_exprs[0], locals)?)?;
                if !(0..=u16::MAX as i128).contains(&v) {
                    return Err(format!("u16_le_bytes({v}) out of range"));
                }
                Ok(Val::Bytes(Rc::new((v as u16).to_le_bytes().to_vec())))
            }
            Builtin::U32LeBytes => {
                expect_arity("u32_le_bytes", arg_exprs, 1)?;
                let v = as_int(&self.eval_expr(&arg_exprs[0], locals)?)?;
                if !(0..=u32::MAX as i128).contains(&v) {
                    return Err(format!("u32_le_bytes({v}) out of range"));
                }
                Ok(Val::Bytes(Rc::new((v as u32).to_le_bytes().to_vec())))
            }
            Builtin::I32LeBytes => {
                expect_arity("i32_le_bytes", arg_exprs, 1)?;
                let v = as_int(&self.eval_expr(&arg_exprs[0], locals)?)?;
                if !(i32::MIN as i128..=i32::MAX as i128).contains(&v) {
                    return Err(format!("i32_le_bytes({v}) out of range"));
                }
                Ok(Val::Bytes(Rc::new((v as i32).to_le_bytes().to_vec())))
            }
            Builtin::I64LeBytes => {
                expect_arity("i64_le_bytes", arg_exprs, 1)?;
                let v = as_int(&self.eval_expr(&arg_exprs[0], locals)?)?;
                if !(i64::MIN as i128..=i64::MAX as i128).contains(&v) {
                    return Err(format!("i64_le_bytes({v}) out of range"));
                }
                Ok(Val::Bytes(Rc::new((v as i64).to_le_bytes().to_vec())))
            }
            Builtin::CliArgs => {
                expect_arity("cli_args", arg_exprs, 0)?;
                Ok(self.cli_args.clone())
            }
            Builtin::ReadFileBytes => {
                expect_arity("read_file_bytes", arg_exprs, 1)?;
                let pbytes = as_bytes(&self.eval_expr(&arg_exprs[0], locals)?)?;
                let pstr = std::str::from_utf8(&pbytes)
                    .map_err(|_| "read_file_bytes path is not valid UTF-8".to_string())?;
                let data = fs::read(Path::new(pstr))
                    .map_err(|e| format!("read_file_bytes({pstr}): {e}"))?;
                Ok(Val::Bytes(Rc::new(data)))
            }
            Builtin::WriteExecutableElf => {
                expect_arity("write_executable_elf", arg_exprs, 2)?;
                let pbytes = as_bytes(&self.eval_expr(&arg_exprs[0], locals)?)?;
                let pstr = std::str::from_utf8(&pbytes)
                    .map_err(|_| "write_executable_elf path is not valid UTF-8".to_string())?;
                let img = as_bytes(&self.eval_expr(&arg_exprs[1], locals)?)?;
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
                fs::set_permissions(path, perms)
                    .map_err(|e| format!("chmod({pstr}): {e}"))?;
                Ok(Val::Int(img.len() as i128))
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

fn as_int(v: &Val) -> Result<i128, String> {
    match v {
        Val::Int(n) => Ok(*n),
        other => Err(format!("expected int, got {other:?}")),
    }
}

fn as_usize(v: &Val) -> Result<usize, String> {
    let n = as_int(v)?;
    usize::try_from(n).map_err(|_| format!("index {n} out of usize range"))
}

fn as_bool(v: &Val, line: usize) -> Result<bool, String> {
    match v {
        Val::Bool(b) => Ok(*b),
        other => Err(format!("line {line}: expected bool, got {other:?}")),
    }
}

fn as_bytes(v: &Val) -> Result<Rc<Vec<u8>>, String> {
    match v {
        Val::Bytes(bs) => Ok(Rc::clone(bs)),
        other => Err(format!("expected bytes, got {other:?}")),
    }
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
