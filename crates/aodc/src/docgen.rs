#![forbid(unsafe_code)]
//! Deterministic Typst API Reference Generator (`aodc doc`).
//!
//! Parses clean-break `.dec` modules (`std`-only, zero floats, `#![forbid(unsafe_code)]`),
//! extracts `##!` module docs and `##` item/field/variant docs along with exact AST
//! signatures for `const`, `struct`, `enum`, `dec`, `chamber`, `prepare`, `observe`, and
//! `quarantine Q_ext` declarations, and emits M4-aligned native Typst (`aod_schema.typ`)
//! compliant with `aodc manual-verify` and `aod-lint --strict`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::ast::{
    DecArm, DecArmParam, DecFnDecl, EnumDecl, Item, Pattern, Program, QuarantineModDecl,
    StructDecl, TypeExpr,
};
use crate::diagnostics::{DecResult, Diagnostic, DiagnosticCode};
use crate::parser::{parse_source, MAX_SOURCE_BYTES};
use crate::report_guard::read_bounded_regular_file;

/// Configuration for Typst API reference generation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocGenOptions {
    pub title: String,
    pub label: String,
    pub schema_import: String,
}

impl Default for DocGenOptions {
    fn default() -> Self {
        Self {
            title: "Native Dec API Reference (Structs, Enums, and Functions)".to_string(),
            label: "sec:api-reference".to_string(),
            schema_import: "/bindings/aod/aod_schema.typ".to_string(),
        }
    }
}

/// One parsed `.dec` module ready for Typst API rendering.
#[derive(Clone, Debug)]
pub struct DocModuleEntry {
    pub display_path: String,
    pub module_id: String,
    pub program: Program,
}

/// Collect and parse `.dec` files from a list of file or directory inputs in deterministic
/// lexicographic order.
pub fn collect_dec_doc_entries(
    inputs: &[PathBuf],
    base_root: Option<&Path>,
) -> DecResult<Vec<DocModuleEntry>> {
    let mut files = Vec::new();
    let mut seen_canon = BTreeSet::new();

    for input in inputs {
        if !input.exists() {
            return Err(Diagnostic::new(
                DiagnosticCode::ParseError,
                format!("doc input not found: {}", input.display()),
            ));
        }
        let meta = std::fs::symlink_metadata(input).map_err(|e| {
            Diagnostic::new(
                DiagnosticCode::ParseError,
                format!("failed inspecting {}: {e}", input.display()),
            )
        })?;
        if meta.file_type().is_symlink() {
            return Err(Diagnostic::new(
                DiagnosticCode::ParseError,
                format!("refusing symlink doc input: {}", input.display()),
            ));
        }
        if meta.is_dir() {
            collect_dec_files_recursive(input, &mut files)?;
        } else if input.extension().and_then(|s| s.to_str()) == Some("dec") {
            files.push(input.clone());
        } else {
            return Err(Diagnostic::new(
                DiagnosticCode::ParseError,
                format!("expected .dec file or directory, got {}", input.display()),
            ));
        }
    }

    let mut entries = Vec::new();
    for path in files {
        let canon = std::fs::canonicalize(&path).map_err(|e| {
            Diagnostic::new(
                DiagnosticCode::ParseError,
                format!("failed canonicalizing {}: {e}", path.display()),
            )
        })?;
        if !seen_canon.insert(canon.clone()) {
            continue;
        }
        let bytes = read_bounded_regular_file(&path, "doc source", MAX_SOURCE_BYTES)
            .map_err(|msg| Diagnostic::new(DiagnosticCode::ParseError, msg))?;
        let source = String::from_utf8(bytes).map_err(|_| {
            Diagnostic::new(
                DiagnosticCode::ParseError,
                format!("doc source {} is not valid UTF-8", path.display()),
            )
        })?;
        let program = parse_source(&source).map_err(|diag| {
            Diagnostic::new(
                diag.code,
                format!("{}: {}", path.display(), diag.message),
            )
        })?;
        let display_path = normalize_display_path(&path, &canon, base_root);
        let module_id = derive_module_id(&display_path);
        entries.push(DocModuleEntry {
            display_path,
            module_id,
            program,
        });
    }

    entries.sort_by(|a, b| a.display_path.cmp(&b.display_path));
    Ok(entries)
}

fn collect_dec_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) -> DecResult<()> {
    let rd = std::fs::read_dir(dir).map_err(|e| {
        Diagnostic::new(
            DiagnosticCode::ParseError,
            format!("failed reading directory {}: {e}", dir.display()),
        )
    })?;
    let mut children = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| {
            Diagnostic::new(
                DiagnosticCode::ParseError,
                format!("directory entry error under {}: {e}", dir.display()),
            )
        })?;
        children.push(entry.path());
    }
    children.sort();
    for child in children {
        let meta = std::fs::symlink_metadata(&child).map_err(|e| {
            Diagnostic::new(
                DiagnosticCode::ParseError,
                format!("failed inspecting {}: {e}", child.display()),
            )
        })?;
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            let name = child.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if name.starts_with('.') || name == "target" {
                continue;
            }
            collect_dec_files_recursive(&child, out)?;
        } else if meta.is_file() && child.extension().and_then(|s| s.to_str()) == Some("dec") {
            out.push(child);
        }
    }
    Ok(())
}

fn normalize_display_path(raw: &Path, canon: &Path, base_root: Option<&Path>) -> String {
    let rel = if let Some(root) = base_root {
        let canon_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        canon
            .strip_prefix(&canon_root)
            .unwrap_or(raw)
            .to_path_buf()
    } else {
        raw.to_path_buf()
    };
    let s = rel.to_string_lossy().replace('\\', "/");
    s.strip_prefix("./").unwrap_or(&s).to_string()
}

fn derive_module_id(display_path: &str) -> String {
    let stripped = display_path.strip_suffix(".dec").unwrap_or(display_path);
    stripped
        .split('/')
        .filter(|seg| !seg.is_empty() && *seg != ".")
        .collect::<Vec<_>>()
        .join("::")
}

fn make_label_slug(display_path: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in display_path.strip_suffix(".dec").unwrap_or(display_path).chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    slug.trim_end_matches('-').to_string()
}

/// Convenience helper: collect `.dec` inputs and render the complete Typst chapter.
pub fn generate_typst_docs_for_paths(
    inputs: &[PathBuf],
    base_root: Option<&Path>,
    opts: &DocGenOptions,
) -> DecResult<String> {
    let entries = collect_dec_doc_entries(inputs, base_root)?;
    if entries.is_empty() {
        return Err(Diagnostic::new(
            DiagnosticCode::ParseError,
            "no .dec files discovered for documentation generation",
        ));
    }
    Ok(render_typst_api_reference(&entries, opts))
}

#[derive(Default)]
struct ModuleCounts {
    consts: usize,
    structs: usize,
    enums: usize,
    fns: usize,
    apparatus: usize,
    quarantines: usize,
}

fn count_items(items: &[Item], counts: &mut ModuleCounts) {
    for item in items {
        match item {
            Item::Use(_) => {}
            Item::Const(_) => counts.consts += 1,
            Item::Struct(_) => counts.structs += 1,
            Item::Enum(_) => counts.enums += 1,
            Item::DecFn(_) => counts.fns += 1,
            Item::Chamber(_) | Item::Prepare(_) | Item::Observe(_) => counts.apparatus += 1,
            Item::QuarantineMod(qm) => {
                counts.quarantines += 1;
                count_items(&qm.items, counts);
            }
        }
    }
}

/// Render a deterministic, M4-aligned Typst API reference chapter for `entries`.
pub fn render_typst_api_reference(entries: &[DocModuleEntry], opts: &DocGenOptions) -> String {
    let mut out = String::new();
    out.push_str("// AUTO-GENERATED by `aodc doc` — DO NOT EDIT BY HAND.\n");
    out.push_str("// Regenerate via `aodc doc --write -o docs/manual/chapters/07_api_reference.typ stdlib/aod examples/first_principles`.\n\n");
    let _ = writeln!(out, "#import \"{}\": *", escape_typst_string(&opts.schema_import));
    out.push('\n');
    let _ = writeln!(
        out,
        "= {} <{}>",
        escape_typst_prose(&opts.title),
        opts.label
    );
    out.push('\n');

    let mut total = ModuleCounts::default();
    let mut per_mod = Vec::with_capacity(entries.len());
    for entry in entries {
        let mut c = ModuleCounts::default();
        count_items(&entry.program.items, &mut c);
        total.consts += c.consts;
        total.structs += c.structs;
        total.enums += c.enums;
        total.fns += c.fns;
        total.apparatus += c.apparatus;
        total.quarantines += c.quarantines;
        per_mod.push(c);
    }

    out.push_str("#aod-paragraph(\"Setup.\")\n");
    let _ = writeln!(
        out,
        "This chapter is generated deterministically by `aodc doc` directly from the parsed AST and preserved `##!` / `##` doc comments of {} pure balanced-ternary Dec modules ({} structs, {} enums, {} constants, {} functions, and {} `Q_ext` quarantined submodules). Dec exposes strictly exact balanced-ternary numeric types (`t1`, `trit`, `trit_ratio`), logical/domain primitives (`bool`, `q4`, `bytes`, `addr8`, `support`), and quarantined `Q_ext` externals; binary hardware primitives (`int`, `ratio`, `b8`, `b64`, fixed widths, and `float`) remain strictly hidden inside the compiler and adaptive multi-bit LLVM JIT backend.\n",
        entries.len(),
        total.structs,
        total.enums,
        total.consts,
        total.fns,
        total.quarantines
    );

    // Module index table
    out.push_str("#figure(\n");
    out.push_str("  kind: table,\n");
    out.push_str("  caption: [Auto-generated index of documented Dec modules, structs, enums, and functions extracted by `aodc doc`.],\n");
    out.push_str("  table(\n");
    out.push_str("    columns: (auto, auto, auto, 1fr),\n");
    out.push_str("    align: (left, right, right, left),\n");
    out.push_str("    toprule,\n");
    out.push_str("    [*Module*], [*Types*], [*Functions*], [*Overview*],\n");
    out.push_str("    midrule,\n");
    for (entry, c) in entries.iter().zip(&per_mod) {
        let summary = first_doc_sentence(&entry.program.doc)
            .map(escape_typst_prose)
            .unwrap_or_else(|| "---".to_string());
        let type_count = c.structs + c.enums;
        let _ = writeln!(
            out,
            "    [{}], [{}], [{}], [{}],",
            typst_raw(&entry.module_id),
            type_count,
            c.fns,
            summary
        );
    }
    out.push_str("    bottomrule,\n");
    out.push_str("  ),\n");
    out.push_str(")<tab:api-module-index>\n\n");

    // Per-module detailed API documentation
    let mut used_labels = BTreeSet::new();
    used_labels.insert(opts.label.clone());
    used_labels.insert("tab:api-module-index".to_string());

    for entry in entries {
        let mut lbl = format!("sec:api-{}", make_label_slug(&entry.display_path));
        if !used_labels.insert(lbl.clone()) {
            let mut n = 2usize;
            while !used_labels.insert(format!("{lbl}-{n}")) {
                n += 1;
            }
            lbl = format!("{lbl}-{n}");
        }
        let _ = writeln!(
            out,
            "== {} ({}) <{}>",
            typst_raw(&entry.module_id),
            typst_raw(&entry.display_path),
            lbl
        );
        out.push('\n');

        if !entry.program.doc.is_empty() {
            out.push_str(&render_doc_paragraphs(&entry.program.doc));
            out.push('\n');
        }

        render_item_section(&mut out, &entry.program.items, None);
    }

    out.push_str("#aod-paragraph(\"Falsification.\")\n");
    out.push_str(
        "Running `aodc doc --check` regenerates this Typst chapter from the live `.dec` modules and compares byte-for-byte against the committed file, failing immediately on any signature drift, undocumented struct change, or stale function contract. All cross-references, table structures, and `aod-lint` rules in this chapter are verified by `aodc manual-verify`.\n",
    );

    out
}

fn render_item_section(out: &mut String, items: &[Item], qext_scope: Option<&str>) {
    let mut consts = Vec::new();
    let mut structs = Vec::new();
    let mut enums = Vec::new();
    let mut fns = Vec::new();
    let mut apparatus: Vec<(&'static str, String, Vec<String>)> = Vec::new();
    let mut quarantines: Vec<&QuarantineModDecl> = Vec::new();

    for item in items {
        match item {
            Item::Use(_) => {}
            Item::Const(c) => consts.push(c),
            Item::Struct(s) => structs.push(s),
            Item::Enum(e) => enums.push(e),
            Item::DecFn(f) => fns.push(f),
            Item::Chamber(c) => apparatus.push(("chamber", c.name.clone(), c.doc.clone())),
            Item::Prepare(p) => apparatus.push((
                "prepare",
                format!("{} in {}", p.name, p.chamber),
                p.doc.clone(),
            )),
            Item::Observe(o) => apparatus.push(("observe", o.name.clone(), o.doc.clone())),
            Item::QuarantineMod(qm) => quarantines.push(qm),
        }
    }

    let scope_badge = qext_scope
        .map(|q| format!(" (quarantined `Q_ext {}`)", escape_typst_prose(q)))
        .unwrap_or_default();

    // Constants
    if !consts.is_empty() {
        let _ = writeln!(out, "=== Constants{scope_badge}\n");
        out.push_str("#table(\n");
        out.push_str("  columns: (auto, auto, 1fr),\n");
        out.push_str("  align: (left, left, left),\n");
        out.push_str("  toprule,\n");
        out.push_str("  [*Constant*], [*Type*], [*Description*],\n");
        out.push_str("  midrule,\n");
        for c in consts {
            let ty_s = c
                .ty
                .as_ref()
                .map(render_type_expr)
                .unwrap_or_else(|| "inferred".to_string());
            let desc = join_doc_inline(&c.doc);
            let _ = writeln!(
                out,
                "  [{}], [{}], [{}],",
                typst_raw(&c.name),
                typst_raw(&ty_s),
                desc
            );
        }
        out.push_str("  bottomrule,\n");
        out.push_str(")\n\n");
    }

    // Structs
    for s in structs {
        render_struct_doc(out, s, &scope_badge);
    }

    // Enums
    for e in enums {
        render_enum_doc(out, e, &scope_badge);
    }

    // Functions
    if !fns.is_empty() {
        let _ = writeln!(out, "=== Functions{scope_badge}\n");
        out.push_str("#table(\n");
        out.push_str("  columns: (auto, auto, 1fr),\n");
        out.push_str("  align: (left, left, left),\n");
        out.push_str("  toprule,\n");
        out.push_str("  [*Function*], [*Signature*], [*Description*],\n");
        out.push_str("  midrule,\n");
        for f in fns {
            let sig_cell = render_fn_signatures_cell(f);
            let desc = join_doc_inline(&f.doc);
            let _ = writeln!(
                out,
                "  [{}], [{}], [{}],",
                typst_raw(&f.name),
                sig_cell,
                desc
            );
        }
        out.push_str("  bottomrule,\n");
        out.push_str(")\n\n");
    }

    // Apparatus declarations
    if !apparatus.is_empty() {
        let _ = writeln!(out, "=== Apparatus Declarations{scope_badge}\n");
        out.push_str("#table(\n");
        out.push_str("  columns: (auto, auto, 1fr),\n");
        out.push_str("  align: (left, left, left),\n");
        out.push_str("  toprule,\n");
        out.push_str("  [*Kind*], [*Declaration*], [*Description*],\n");
        out.push_str("  midrule,\n");
        for (kind, decl, doc) in apparatus {
            let _ = writeln!(
                out,
                "  [{}], [{}], [{}],",
                typst_raw(kind),
                typst_raw(&decl),
                join_doc_inline(&doc)
            );
        }
        out.push_str("  bottomrule,\n");
        out.push_str(")\n\n");
    }

    // Quarantined Q_ext submodules
    for qm in quarantines {
        let _ = writeln!(out, "=== Quarantined Submodule `Q_ext {}`\n", qm.name);
        if !qm.doc.is_empty() {
            out.push_str(&render_doc_paragraphs(&qm.doc));
            out.push('\n');
        }
        render_item_section(out, &qm.items, Some(&qm.name));
    }
}

fn render_struct_doc(out: &mut String, s: &StructDecl, scope_badge: &str) {
    let _ = writeln!(out, "=== Struct {}{scope_badge}\n", typst_raw(&s.name));
    if !s.doc.is_empty() {
        out.push_str(&render_doc_paragraphs(&s.doc));
        out.push('\n');
    }
    out.push_str("#table(\n");
    out.push_str("  columns: (auto, auto, 1fr),\n");
    out.push_str("  align: (left, left, left),\n");
    out.push_str("  toprule,\n");
    out.push_str("  [*Field*], [*Type*], [*Description*],\n");
    out.push_str("  midrule,\n");
    for (fname, fty) in &s.fields {
        let fdesc = s
            .field_docs
            .get(fname)
            .map(|d| join_doc_inline(d))
            .unwrap_or_else(|| "---".to_string());
        let _ = writeln!(
            out,
            "  [{}], [{}], [{}],",
            typst_raw(fname),
            typst_raw(&render_type_expr(fty)),
            fdesc
        );
    }
    out.push_str("  bottomrule,\n");
    out.push_str(")\n\n");
}

fn render_enum_doc(out: &mut String, e: &EnumDecl, scope_badge: &str) {
    let _ = writeln!(out, "=== Enum {}{scope_badge}\n", typst_raw(&e.name));
    if !e.doc.is_empty() {
        out.push_str(&render_doc_paragraphs(&e.doc));
        out.push('\n');
    }
    out.push_str("#table(\n");
    out.push_str("  columns: (auto, auto, 1fr),\n");
    out.push_str("  align: (left, left, left),\n");
    out.push_str("  toprule,\n");
    out.push_str("  [*Variant*], [*Payloads*], [*Description*],\n");
    out.push_str("  midrule,\n");
    for v in &e.variants {
        let payloads = if v.payloads.is_empty() {
            "none".to_string()
        } else {
            let ps: Vec<String> = v.payloads.iter().map(render_type_expr).collect();
            typst_raw(&format!("({})", ps.join(", ")))
        };
        let _ = writeln!(
            out,
            "  [{}], [{}], [{}],",
            typst_raw(&v.name),
            payloads,
            join_doc_inline(&v.doc)
        );
    }
    out.push_str("  bottomrule,\n");
    out.push_str(")\n\n");
}

fn render_fn_signatures_cell(f: &DecFnDecl) -> String {
    let mut rendered_arms = Vec::with_capacity(f.arms.len());
    let mut seen = BTreeSet::new();
    for arm in &f.arms {
        let sig = render_arm_signature(arm);
        if seen.insert(sig.clone()) {
            rendered_arms.push(typst_raw(&sig));
        }
    }
    rendered_arms.join(" \\ ")
}

fn render_arm_signature(arm: &DecArm) -> String {
    let params: Vec<String> = arm.params.iter().map(render_arm_param).collect();
    let mut sig = format!("({})", params.join(", "));
    if arm.guard.is_some() {
        sig.push_str(" where ...");
    }
    if arm.has_arrow || arm.return_type != TypeExpr::Unit {
        sig.push_str(" -> ");
        sig.push_str(&render_type_expr(&arm.return_type));
    }
    sig
}

fn render_arm_param(p: &DecArmParam) -> String {
    match p {
        DecArmParam::TypedVar { name, ty } => format!("{name}: {}", render_type_expr(ty)),
        DecArmParam::TypedPattern { pattern, ty } => {
            format!("{}: {}", render_pattern_brief(pattern), render_type_expr(ty))
        }
        DecArmParam::Pattern(pat) => render_pattern_brief(pat),
    }
}

fn render_pattern_brief(pat: &Pattern) -> String {
    match pat {
        Pattern::Wildcard => "_".to_string(),
        Pattern::Binding(n) => n.clone(),
        Pattern::NullLit => "null".to_string(),
        Pattern::IntLit(n) => n.to_decimal_string(),
        Pattern::TritScalarLit(n) => format!("{}tr", n.to_decimal_string()),
        Pattern::BoolLit(b) => if *b { "true" } else { "false" }.to_string(),
        Pattern::BytesLit(_) => "b\"...\"".to_string(),
        Pattern::B8Lit(b) => format!("b8({})", b.value()),
        Pattern::B64Lit(w) => format!("b64({})", w.value()),
        Pattern::Q4Lit(q) => format!("q4({})", q.value()),
        Pattern::TritLit(t) => format!("{}t", t.value()),
        Pattern::RatioLit(r) => format!("{}/{}r", r.num(), r.den()),
        Pattern::TritRatioLit(r) => r.render(),
        Pattern::Addr8Lit(a) => a.render(),
        Pattern::SupportLit(sf) => sf.render(),
        Pattern::EnumVariant { path, bindings } => {
            if bindings.is_empty() {
                path.join("::")
            } else {
                let bs: Vec<String> = bindings.iter().map(render_pattern_brief).collect();
                format!("{}({})", path.join("::"), bs.join(", "))
            }
        }
        Pattern::Tuple(ps) => {
            let bs: Vec<String> = ps.iter().map(render_pattern_brief).collect();
            format!("({})", bs.join(", "))
        }
    }
}

fn render_type_expr(ty: &TypeExpr) -> String {
    match ty {
        TypeExpr::Unit => "()".to_string(),
        TypeExpr::Named(n) => n.clone(),
        TypeExpr::List(inner) => format!("[{}]", render_type_expr(inner)),
        TypeExpr::Array(inner, n) => format!("[{}; {n}]", render_type_expr(inner)),
        TypeExpr::Map(k, v) => format!("map[{}, {}]", render_type_expr(k), render_type_expr(v)),
        TypeExpr::Tuple(ts) => {
            let ps: Vec<String> = ts.iter().map(render_type_expr).collect();
            format!("({})", ps.join(", "))
        }
        TypeExpr::ReadOnly(arg) => format!("ReadOnly<{}>", render_type_expr(arg)),
        TypeExpr::QExt(arg) => format!("QExt<{}>", render_type_expr(arg)),
    }
}

fn first_doc_sentence(doc: &[String]) -> Option<&str> {
    doc.iter().map(String::as_str).find(|l| !l.trim().is_empty())
}

fn join_doc_inline(doc: &[String]) -> String {
    let joined: Vec<&str> = doc
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if joined.is_empty() {
        "---".to_string()
    } else {
        escape_typst_prose(&joined.join(" "))
    }
}

fn render_doc_paragraphs(doc: &[String]) -> String {
    let mut out = String::new();
    let mut para: Vec<&str> = Vec::new();
    for line in doc {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !para.is_empty() {
                let _ = writeln!(out, "{}\n", escape_typst_prose(&para.join(" ")));
                para.clear();
            }
        } else {
            para.push(trimmed);
        }
    }
    if !para.is_empty() {
        let _ = writeln!(out, "{}", escape_typst_prose(&para.join(" ")));
    }
    out
}

/// Render a code token or type expression safely as Typst inline raw text.
fn typst_raw(code: &str) -> String {
    if !code.contains('`') {
        format!("`{code}`")
    } else {
        format!("#raw(\"{}\")", escape_typst_string(code))
    }
}

fn escape_typst_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

/// Escape prose while preserving matched inline `` `code` `` spans for Typst rendering.
fn escape_typst_prose(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '`' {
            // Find matching closing backtick
            if let Some(rel_end) = chars[i + 1..].iter().position(|&c| c == '`') {
                let end = i + 1 + rel_end;
                let code: String = chars[i + 1..end].iter().collect();
                out.push('`');
                out.push_str(&code);
                out.push('`');
                i = end + 1;
                continue;
            }
            out.push_str("\\`");
            i += 1;
            continue;
        }
        let ch = chars[i];
        match ch {
            '\\' | '#' | '$' | '*' | '_' | '<' | '>' | '@' | '[' | ']' | '~' => {
                out.push('\\');
                out.push(ch);
            }
            '/' if chars.get(i + 1) == Some(&'/') || chars.get(i + 1) == Some(&'*') => {
                out.push_str("\\/");
            }
            '=' if i == 0 || chars[i - 1] == '\n' => {
                out.push_str("\\=");
            }
            c => out.push(c),
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_m4_typst_for_structs_enums_and_functions() {
        let src = r#"##! Balanced-ternary sample module.
##! Demonstrates strict Layer 1 vs Layer 2 separation.

## Hardware-to-ternary boundary constant.
const UNIT_TRIT: trit = 1tr

## Exact balanced-ternary pair.
struct TritPair:
    ## Numerator in balanced ternary.
    num: trit
    ## Denominator in balanced ternary.
    den: trit

## Ternary sign role.
enum SignRole:
    ## Negative polarity `-1t`.
    Neg
    ## Neutral hinge `0_H`.
    Zero
    ## Positive polarity `+1t`.
    Pos(trit)

## Combine a `TritPair` into an exact `trit_ratio`.
dec pair_to_ratio:
    (p: TritPair) -> trit_ratio:
        return p.num / p.den
"#;
        let prog = parse_source(src).expect("parse doc sample");
        let entry = DocModuleEntry {
            display_path: "stdlib/aod/sample.dec".to_string(),
            module_id: "stdlib::aod::sample".to_string(),
            program: prog,
        };
        let typ = render_typst_api_reference(&[entry], &DocGenOptions::default());
        assert!(typ.contains("#import \"/bindings/aod/aod_schema.typ\": *"));
        assert!(typ.contains("= Native Dec API Reference"));
        assert!(typ.contains("== `stdlib::aod::sample` (`stdlib/aod/sample.dec`) <sec:api-stdlib-aod-sample>"));
        assert!(typ.contains("=== Struct `TritPair`"));
        assert!(typ.contains("`num`"));
        assert!(typ.contains("`trit`"));
        assert!(typ.contains("=== Enum `SignRole`"));
        assert!(typ.contains("`Pos`"));
        assert!(typ.contains("`pair_to_ratio`"));
        assert!(typ.contains("`(p: TritPair) -> trit_ratio`"));
        assert!(typ.contains("Balanced-ternary sample module."));
    }
}
