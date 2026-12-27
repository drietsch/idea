//! Strict source-neutral annotation comparator. Independently authored subset,
//! not the original SMCalFlow parser, executor, or a learner. No networking,
//! world/reference execution, ranking, fuzzy matching, or gold-based signatures.
//! Exact syntax/value/type/ordering/dependency equivalence only.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io::Read;
use std::path::Path;

const MAX_BYTES: usize = 32768;
const MAX_NODES: usize = 1024;
const MAX_DEPTH: usize = 40;
const MAX_SYMBOL: usize = 128;
const MAX_STRING: usize = 4096;
const MAX_BINDINGS: usize = 32;
const MAX_REGISTRY_ENTRIES: usize = 128;
const MAX_CANON_BYTES: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Failure { Invalid, Unsupported, Resource, Io, Internal }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ErrCode { kind: Failure, code: &'static str }
type R<T> = Result<T, ErrCode>;
fn invalid(code: &'static str) -> ErrCode { ErrCode { kind: Failure::Invalid, code } }
fn unsupported(code: &'static str) -> ErrCode { ErrCode { kind: Failure::Unsupported, code } }
fn resource(code: &'static str) -> ErrCode { ErrCode { kind: Failure::Resource, code } }
fn internal(code: &'static str) -> ErrCode { ErrCode { kind: Failure::Internal, code } }
fn io() -> ErrCode { ErrCode { kind: Failure::Io, code: "input_file_io" } }

#[derive(Clone, Debug, Eq, PartialEq)]
enum S { Atom(String), Str(String), List(Vec<S>), Meta(Box<S>, Box<S>), Reader(Box<S>) }
struct Parser<'a> { s: &'a str, at: usize, nodes: usize }
impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> { self.s.get(self.at..)?.chars().next() }
    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }
    fn ws(&mut self) {
        while self.peek().is_some_and(|c| c.is_ascii_whitespace()) { self.next(); }
    }
    fn one(&mut self, depth: usize) -> R<S> {
        self.ws();
        if depth > MAX_DEPTH { return Err(resource("syntax_depth_limit")); }
        self.nodes += 1;
        if self.nodes > MAX_NODES { return Err(resource("syntax_node_limit")); }
        match self.next().ok_or(invalid("unexpected_eof"))? {
            '(' => {
                let mut out = Vec::new();
                loop {
                    self.ws();
                    match self.peek() {
                        Some(')') => { self.next(); break; }
                        None => return Err(invalid("unclosed_list")),
                        _ => out.push(self.one(depth + 1)?),
                    }
                }
                Ok(S::List(out))
            }
            ')' => Err(invalid("unexpected_close")),
            '^' => Ok(S::Meta(Box::new(self.one(depth + 1)?), Box::new(self.one(depth + 1)?))),
            '#' => Ok(S::Reader(Box::new(self.one(depth + 1)?))),
            '"' => self.string(),
            c => {
                let mut a = String::new();
                a.push(c);
                while let Some(c) = self.peek() {
                    if c.is_ascii_whitespace() || matches!(c, '(' | ')' | '^' | '#' | '"') { break; }
                    self.next();
                    a.push(c);
                    if a.len() > MAX_SYMBOL { return Err(resource("symbol_byte_limit")); }
                }
                if !a.bytes().all(|b| b.is_ascii_graphic() && b != b'\\') {
                    return Err(unsupported("non_ascii_or_escaped_symbol"));
                }
                Ok(S::Atom(a))
            }
        }
    }
    fn hex4(&mut self) -> R<u16> {
        let mut n = 0u16;
        for _ in 0..4 {
            let c = self.next().ok_or(invalid("short_unicode_escape"))?;
            let d = c.to_digit(16).filter(|_| c.is_ascii()).ok_or(invalid("invalid_unicode_escape"))?;
            n = n * 16 + d as u16;
        }
        Ok(n)
    }
    fn string(&mut self) -> R<S> {
        let mut out = String::new();
        loop {
            let c = self.next().ok_or(invalid("unclosed_string"))?;
            let c = match c {
                '"' => break,
                '\\' => match self.next().ok_or(invalid("short_string_escape"))? {
                    '"' => '"', '\\' => '\\', '/' => '/',
                    'b' => '\u{8}', 'f' => '\u{c}', 'n' => '\n', 'r' => '\r', 't' => '\t',
                    'u' => {
                        let n = self.hex4()?;
                        let u = if (0xd800..=0xdbff).contains(&n) {
                            if self.next() != Some('\\') || self.next() != Some('u') {
                                return Err(invalid("missing_low_surrogate"));
                            }
                            let lo = self.hex4()?;
                            if !(0xdc00..=0xdfff).contains(&lo) { return Err(invalid("invalid_low_surrogate")); }
                            0x10000 + ((u32::from(n) - 0xd800) << 10) + (u32::from(lo) - 0xdc00)
                        } else {
                            if (0xdc00..=0xdfff).contains(&n) { return Err(invalid("unpaired_low_surrogate")); }
                            u32::from(n)
                        };
                        char::from_u32(u).ok_or(invalid("invalid_unicode_scalar"))?
                    }
                    _ => return Err(invalid("unsupported_string_escape")),
                },
                c if c <= '\u{1f}' => return Err(invalid("raw_control_in_string")),
                c => c,
            };
            out.push(c);
            if out.len() > MAX_STRING { return Err(resource("decoded_string_byte_limit")); }
        }
        Ok(S::Str(out))
    }
}
fn parse(s: &str, cap: usize) -> R<S> {
    if s.len() > cap { return Err(resource("input_byte_limit")); }
    let mut p = Parser { s, at: 0, nodes: 0 };
    let v = p.one(0)?;
    p.ws();
    if p.at != s.len() { return Err(invalid("trailing_expression")); }
    Ok(v)
}
fn atom(s: &S) -> R<&str> {
    match s { S::Atom(a) => Ok(a), _ => Err(invalid("symbol_required")) }
}
fn list(s: &S) -> R<&[S]> {
    match s { S::List(v) => Ok(v), _ => Err(invalid("list_required")) }
}
fn ident(s: &str) -> bool {
    !s.is_empty() && s.bytes().next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}
fn looks_like_binder(s: &str) -> bool {
    s.strip_prefix('x').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}
fn binder(s: &str) -> bool {
    looks_like_binder(s) && s.strip_prefix('x').is_some_and(|d| d == "0" || !d.starts_with('0'))
}
fn reserved(s: &str) -> bool {
    matches!(s, "let" | "lambda" | "do" | "ExternalReference" | "true" | "false" | "null")
}
fn name(s: &S) -> R<&str> {
    let a = atom(s)?;
    if !ident(a) || reserved(a) || looks_like_binder(a) { return Err(unsupported("unsupported_or_reserved_identifier")); }
    Ok(a)
}
fn var_name(s: &S) -> R<&str> {
    let a = atom(s)?;
    if !binder(a) { return Err(unsupported("binder_must_be_canonical_x_digits")); }
    Ok(a)
}
fn small_nat(s: &S, max: usize) -> R<usize> {
    let x = atom(s)?;
    if x.is_empty() || !x.bytes().all(|b| b.is_ascii_digit())
        || (x != "0" && x.starts_with('0')) { return Err(invalid("canonical_natural_required")); }
    let n: usize = x.parse().map_err(|_| invalid("natural_out_of_range"))?;
    if n > max { return Err(resource("natural_limit")); }
    Ok(n)
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Ty { name: String, args: Vec<Ty> }
impl Ty {
    fn fmt(&self, out: &mut String) {
        if self.args.is_empty() { out.push_str(&self.name); }
        else {
            out.push('('); out.push_str(&self.name);
            for a in &self.args { out.push(' '); a.fmt(out); }
            out.push(')');
        }
    }
}
#[derive(Clone, Debug)]
enum Params { Pos(Vec<Ty>), Named(Vec<(String, Ty)>) }
#[derive(Clone, Debug)]
struct Signature { params: Params, ret: Ty }
#[derive(Clone, Debug, Default)]
struct Registry {
    ty: BTreeMap<String, usize>,
    ops: BTreeMap<(String, Vec<Ty>), Signature>,
    readers: BTreeMap<String, (Ty, Ty)>,
}
impl Registry {
    fn type_expr(&self, s: &S) -> R<Ty> {
        let (n, children) = match s {
            S::Atom(a) => (a.as_str(), &[][..]),
            S::List(v) if v.len() >= 2 => (atom(&v[0])?, &v[1..]),
            _ => return Err(invalid("invalid_type_expression")),
        };
        let arity = *self.ty.get(n).ok_or(unsupported("undeclared_type"))?;
        if arity != children.len() { return Err(invalid("type_constructor_arity")); }
        let args = children.iter().map(|x| self.type_expr(x)).collect::<R<Vec<_>>>()?;
        Ok(Ty { name: n.into(), args })
    }
    fn primitive(&self, n: &str) -> R<Ty> {
        if self.ty.get(n) != Some(&0) { return Err(unsupported("undeclared_literal_type")); }
        Ok(Ty { name: n.into(), args: vec![] })
    }
    fn load(s: &str) -> R<Self> {
        let tree = parse(s, MAX_BYTES)?;
        let rows = list(&tree)?;
        if rows.first().and_then(|x| atom(x).ok()) != Some("registry") { return Err(invalid("registry_expected")); }
        if rows.len() > MAX_REGISTRY_ENTRIES + 1 { return Err(resource("registry_entry_limit")); }
        let mut r = Self::default();
        for row in &rows[1..] {
            let a = list(row)?;
            if a.first().and_then(|x| atom(x).ok()) == Some("type") {
                if a.len() != 3 { return Err(invalid("type_declaration_arity")); }
                let n = name(&a[1])?;
                let arity = small_nat(&a[2], 8)?;
                if r.ty.insert(n.into(), arity).is_some() { return Err(invalid("duplicate_type_declaration")); }
            }
        }
        // Literal type names are part of the defined representation, not
        // inferred from a corpus or accepted with incorrect constructor arity.
        for n in ["Number", "String", "Boolean", "Long"] {
            if r.ty.get(n).is_some_and(|a| *a != 0) { return Err(invalid("primitive_type_arity")); }
        }
        for row in &rows[1..] {
            let a = list(row)?;
            match a.first().and_then(|x| atom(x).ok()) {
                Some("type") => (),
                Some("reader") => {
                    if a.len() != 4 { return Err(invalid("reader_declaration_arity")); }
                    let n = name(&a[1])?;
                    let underlying = r.type_expr(&a[2])?;
                    if !underlying.args.is_empty() || !matches!(underlying.name.as_str(), "Number" | "String" | "Boolean" | "Long") {
                        return Err(unsupported("reader_underlying_not_primitive"));
                    }
                    let ret = r.type_expr(&a[3])?;
                    if r.readers.insert(n.into(), (underlying, ret)).is_some() { return Err(invalid("duplicate_reader_declaration")); }
                }
                Some("signature") => {
                    if a.len() != 5 { return Err(invalid("signature_declaration_arity")); }
                    let n = name(&a[1])?;
                    let targs = list(&a[2])?.iter().map(|x| r.type_expr(x)).collect::<R<Vec<_>>>()?;
                    let p = list(&a[3])?;
                    let mode = p.first().ok_or(invalid("missing_signature_argument_mode"))?;
                    let params = match atom(mode)? {
                        "pos" => Params::Pos(p[1..].iter().map(|x| r.type_expr(x)).collect::<R<Vec<_>>>()?),
                        "named" => {
                            if !n.as_bytes()[0].is_ascii_uppercase() { return Err(unsupported("named_signature_must_be_struct_name")); }
                            let mut args = Vec::new(); let mut seen = BTreeSet::new();
                            for x in &p[1..] {
                                let kv = list(x)?;
                                if kv.len() != 2 { return Err(invalid("named_parameter_arity")); }
                                let k = name(&kv[0])?;
                                if !seen.insert(k) { return Err(invalid("duplicate_named_parameter")); }
                                args.push((k.into(), r.type_expr(&kv[1])?));
                            }
                            Params::Named(args)
                        }
                        _ => return Err(unsupported("signature_argument_mode")),
                    };
                    let ret = r.type_expr(&a[4])?;
                    if r.ops.insert((n.into(), targs), Signature { params, ret }).is_some() {
                        return Err(invalid("duplicate_operation_specialization"));
                    }
                }
                _ => return Err(invalid("unknown_registry_declaration")),
            }
        }
        Ok(r)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Lit { Number(i64), Long(i64), Boolean(bool), Str(String) }
fn lit(s: &S) -> R<Option<Lit>> {
    match s {
        S::Str(v) => Ok(Some(Lit::Str(v.clone()))),
        S::Atom(a) if a == "true" || a == "false" => Ok(Some(Lit::Boolean(a == "true"))),
        S::Atom(a) => {
            let (n, long) = if let Some(n) = a.strip_suffix('L') { (n, true) } else { (a.as_str(), false) };
            let digits = n.strip_prefix('-').unwrap_or(n);
            if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
                if (digits != "0" && digits.starts_with('0')) || n == "-0" || (long && n.starts_with('-')) {
                    return Err(unsupported("noncanonical_or_unsupported_integer"));
                }
                let v = n.parse().map_err(|_| unsupported("integer_outside_exact_i64_domain"))?;
                Ok(Some(if long { Lit::Long(v) } else { Lit::Number(v) }))
            } else if a.as_bytes().first().is_some_and(|b| b.is_ascii_digit() || *b == b'-' || *b == b'+') {
                Err(unsupported("unsupported_numeric_literal"))
            } else { Ok(None) }
        }
        _ => Ok(None)
    }
}
impl Lit {
    fn type_name(&self) -> &'static str {
        match self { Self::Number(_) => "Number", Self::Long(_) => "Long", Self::Boolean(_) => "Boolean", Self::Str(_) => "String" }
    }
    fn fmt(&self, out: &mut String) {
        match self {
            Self::Number(n) => { let _ = write!(out, "{n}"); },
            Self::Long(n) => { let _ = write!(out, "{n}L"); },
            Self::Boolean(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Str(s) => {
                out.push('"');
                for c in s.chars() {
                    match c {
                        '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
                        c if c <= '\u{1f}' => { let _ = write!(out, "\\u{:04x}", c as u32); },
                        _ => out.push(c),
                    }
                }
                out.push('"');
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Node { ty: Ty, explicitly_typed: bool, kind: Expr }
#[derive(Clone, Debug)]
enum Expr {
    Literal(Lit),
    Reader { schema: String, value: Lit },
    Var { source: String, id: usize },
    Call { op: String, type_args: Vec<Ty>, args: Vec<(Option<String>, Node)> },
    Let { bindings: Vec<(String, usize, Node)>, body: Box<Node> },
}
type Env = BTreeMap<String, (usize, Ty)>;

fn expr(s: &S, r: &Registry, env: &Env, at_root: bool) -> R<Node> {
    if let S::Meta(t, x) = s {
        if matches!(**x, S::Meta(_, _)) { return Err(unsupported("multiple_result_ascriptions")); }
        let ty = r.type_expr(t)?;
        let mut n = expr(x, r, env, at_root)?;
        if matches!(&n.kind, Expr::Var { .. } | Expr::Let { .. }) { return Err(unsupported("ascribed_reference_or_let")); }
        if n.ty != ty { return Err(invalid("result_ascription_type_mismatch")); }
        n.explicitly_typed = true;
        return Ok(n);
    }
    if let Some(v) = lit(s)? { return Ok(Node { ty: r.primitive(v.type_name())?, explicitly_typed: false, kind: Expr::Literal(v) }); }
    match s {
        S::Atom(a) if binder(a) => {
            let (id, ty) = env.get(a).ok_or(invalid("unbound_or_forward_reference"))?;
            Ok(Node { ty: ty.clone(), explicitly_typed: false, kind: Expr::Var { source: a.clone(), id: *id } })
        }
        S::Atom(_) => Err(unsupported("unsupported_bare_symbol_or_literal")),
        S::Reader(x) => {
            let v = list(x)?;
            if v.len() != 2 { return Err(unsupported("reader_requires_exact_schema_and_one_literal")); }
            let n = name(&v[0])?;
            let (underlying, ret) = r.readers.get(n).ok_or(unsupported("undeclared_reader_schema"))?;
            let value = lit(&v[1])?.ok_or(unsupported("reader_nonprimitive_value"))?;
            if r.primitive(value.type_name())? != *underlying { return Err(invalid("reader_underlying_type_mismatch")); }
            Ok(Node { ty: ret.clone(), explicitly_typed: false, kind: Expr::Reader { schema: n.into(), value } })
        }
        S::List(v) => {
            let h = v.first().ok_or(unsupported("unsupported_empty_program"))?;
            if atom(h).ok() == Some("let") {
                if !at_root { return Err(unsupported("nested_let_outside_subset")); }
                if v.len() != 3 { return Err(unsupported("let_requires_one_body")); }
                let pairs = list(&v[1])?;
                if pairs.is_empty() || pairs.len() % 2 != 0 { return Err(invalid("let_binding_pair_census")); }
                if pairs.len() / 2 > MAX_BINDINGS { return Err(resource("let_binding_limit")); }
                let mut scope = env.clone(); let mut bindings = Vec::new();
                for pair in pairs.chunks_exact(2) {
                    let n = var_name(&pair[0])?;
                    if scope.contains_key(n) { return Err(unsupported("shadowing_or_duplicate_binder")); }
                    let value = expr(&pair[1], r, &scope, false)?;
                    let id = bindings.len();
                    scope.insert(n.into(), (id, value.ty.clone()));
                    bindings.push((n.into(), id, value));
                }
                let body = expr(&v[2], r, &scope, false)?;
                return Ok(Node { ty: body.ty.clone(), explicitly_typed: false, kind: Expr::Let { bindings, body: Box::new(body) } });
            }
            let (op, targs) = if let S::Meta(ts, n) = h {
                let ta = list(ts)?;
                if ta.is_empty() { return Err(unsupported("empty_explicit_type_arguments")); }
                (name(n)?, ta.iter().map(|x| r.type_expr(x)).collect::<R<Vec<_>>>()?)
            } else {
                (name(h)?, vec![])
            };
            let sig = r.ops.get(&(op.into(), targs.clone())).ok_or(unsupported("undeclared_operation_specialization"))?;
            let mut args = Vec::new();
            match &sig.params {
                Params::Pos(ps) => {
                    if v.len() != ps.len() + 1 { return Err(invalid("positional_argument_arity")); }
                    for (s, ty) in v[1..].iter().zip(ps) {
                        let x = expr(s, r, env, false)?;
                        if &x.ty != ty { return Err(invalid("positional_argument_type_mismatch")); }
                        args.push((None, x));
                    }
                }
                Params::Named(ps) => {
                    if v.len() != ps.len() * 2 + 1 { return Err(invalid("named_argument_arity")); }
                    let mut seen = BTreeSet::new();
                    for pair in v[1..].chunks_exact(2) {
                        let k = atom(&pair[0])?.strip_prefix(':').ok_or(invalid("named_argument_marker_required"))?;
                        if !ident(k) || !seen.insert(k) { return Err(invalid("duplicate_or_invalid_named_argument")); }
                        let ty = &ps.iter().find(|(n, _)| n == k).ok_or(invalid("unknown_named_argument"))?.1;
                        let x = expr(&pair[1], r, env, false)?;
                        if &x.ty != ty { return Err(invalid("named_argument_type_mismatch")); }
                        // Preserve original named order; no assumed commutativity.
                        args.push((Some(k.into()), x));
                    }
                }
            }
            Ok(Node { ty: sig.ret.clone(), explicitly_typed: false, kind: Expr::Call { op: op.into(), type_args: targs, args } })
        }
        S::Meta(_, _) | S::Str(_) => Err(internal("expression_classification")),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Metrics { calls: usize, literal_nodes: usize, bindings: usize, uses: usize, explicit: usize, value_nodes: usize }
fn metrics(n: &Node, m: &mut Metrics) {
    match &n.kind {
        Expr::Let { bindings, body } => {
            m.bindings += bindings.len();
            for (_, _, v) in bindings { metrics(v, m); }
            metrics(body, m);
        }
        Expr::Var { .. } => m.uses += 1,
        Expr::Literal(_) | Expr::Reader { .. } => {
            m.value_nodes += 1; m.literal_nodes += 1; m.explicit += usize::from(n.explicitly_typed);
        }
        Expr::Call { args, .. } => {
            m.value_nodes += 1; m.calls += 1; m.explicit += usize::from(n.explicitly_typed);
            for (_, v) in args { metrics(v, m); }
        }
    }
}
fn canonical(n: &Node, out: &mut String) -> R<()> {
    match &n.kind {
        Expr::Var { id, .. } => { let _ = write!(out, "x{id}"); }
        Expr::Let { bindings, body } => {
            out.push_str("(let (");
            for (i, (_, id, v)) in bindings.iter().enumerate() {
                if i != 0 { out.push(' '); }
                let _ = write!(out, "x{id} ");
                canonical(v, out)?;
            }
            out.push_str(") "); canonical(body, out)?; out.push(')');
        }
        e => {
            out.push('^'); n.ty.fmt(out); out.push(' ');
            match e {
                Expr::Literal(v) => v.fmt(out),
                Expr::Reader { schema, value } => {
                    out.push_str("#("); out.push_str(schema); out.push(' '); value.fmt(out); out.push(')');
                }
                Expr::Call { op, type_args, args } => {
                    out.push('(');
                    if !type_args.is_empty() {
                        out.push_str("^(");
                        for (i, t) in type_args.iter().enumerate() {
                            if i != 0 { out.push(' '); }
                            t.fmt(out);
                        }
                        out.push_str(") ");
                    }
                    out.push_str(op);
                    for (k, v) in args {
                        out.push(' ');
                        if let Some(k) = k { out.push(':'); out.push_str(k); out.push(' '); }
                        canonical(v, out)?;
                    }
                    out.push(')');
                }
                _ => unreachable!("outer invariant"),
            }
        }
    }
    if out.len() > MAX_CANON_BYTES { return Err(resource("canonical_output_byte_limit")); }
    Ok(())
}
// Independent structural comparison uses paired source binders rather than
// the numeric IDs assigned by canonical serialization. Both preserve order,
// sharing, let paths, type identities, literal kind and exact scalar text.
fn alpha_equal(a: &Node, b: &Node, pairs: &mut Vec<(String, String)>) -> bool {
    if a.ty != b.ty { return false; }
    match (&a.kind, &b.kind) {
        (Expr::Literal(x), Expr::Literal(y)) => x == y,
        (Expr::Reader { schema: x, value: v }, Expr::Reader { schema: y, value: w }) => x == y && v == w,
        (Expr::Var { source: x, .. }, Expr::Var { source: y, .. }) =>
            pairs.iter().rev().find(|(l, _)| l == x).is_some_and(|(_, r)| r == y),
        (Expr::Call { op: x, type_args: t, args: p }, Expr::Call { op: y, type_args: u, args: q }) =>
            x == y && t == u && p.len() == q.len() && p.iter().zip(q).all(|((k,v),(l,w))| k == l && alpha_equal(v,w,pairs)),
        (Expr::Let { bindings: p, body: x }, Expr::Let { bindings: q, body: y }) => {
            if p.len() != q.len() { return false; }
            let prior = pairs.len();
            for ((l, _, v), (r, _, w)) in p.iter().zip(q) {
                if !alpha_equal(v,w,pairs) { pairs.truncate(prior); return false; }
                pairs.push((l.clone(),r.clone()));
            }
            let same = alpha_equal(x,y,pairs);
            pairs.truncate(prior);
            same
        }
        _ => false,
    }
}
struct Checked { node: Node, canonical: String, metrics: Metrics }
fn check(text: &str, registry: &Registry) -> R<Checked> {
    let s = parse(text, MAX_BYTES)?;
    let node = expr(&s, registry, &Env::new(), true)?;
    let mut rendered = String::new();
    canonical(&node, &mut rendered)?;
    if rendered.len() > MAX_CANON_BYTES { return Err(resource("canonical_output_byte_limit")); }
    // Canonical output can exceed input cap but not resource bounds; every
    // canonical string must reparse within the same node/depth limits.
    let parsed = parse(&rendered, MAX_CANON_BYTES)?;
    let round = expr(&parsed, registry, &Env::new(), true)?;
    let mut again = String::new();
    canonical(&round, &mut again)?;
    if again != rendered || !alpha_equal(&node, &round, &mut Vec::new()) { return Err(internal("canonical_roundtrip_disagreement")); }
    let mut m = Metrics::default(); metrics(&node, &mut m);
    Ok(Checked { node, canonical: rendered, metrics: m })
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CompareKind { TypedAnnotation, SourcePair }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Comparison { exact: bool, left: Metrics, right: Metrics }
fn require_typed_source(c: &Checked) -> R<()> {
    if c.metrics.explicit != c.metrics.value_nodes {
        return Err(unsupported("typed_source_has_missing_value_ascriptions"));
    }
    Ok(())
}
fn compare_checked(a: &Checked, b: &Checked, mode: CompareKind) -> R<Comparison> {
    if mode == CompareKind::SourcePair { require_typed_source(b)?; }
    let serial = a.canonical == b.canonical;
    let structural = alpha_equal(&a.node, &b.node, &mut Vec::new());
    if serial != structural { return Err(internal("independent_comparison_disagreement")); }
    Ok(Comparison { exact: serial, left: a.metrics, right: b.metrics })
}
#[cfg(test)]
fn compare(registry: &Registry, left: &str, right: &str, mode: CompareKind) -> R<Comparison> {
    let a = check(left, registry)?;
    let b = check(right, registry)?;
    compare_checked(&a, &b, mode)
}
fn read_bounded(path: &Path) -> R<String> {
    let m = fs::symlink_metadata(path).map_err(|_| io())?;
    if !m.file_type().is_file() { return Err(io()); }
    if m.len() > MAX_BYTES as u64 { return Err(resource("input_byte_limit")); }
    let mut bytes = Vec::new();
    fs::File::open(path).map_err(|_| io())?.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|_| io())?;
    if bytes.len() > MAX_BYTES { return Err(resource("input_byte_limit")); }
    String::from_utf8(bytes).map_err(|_| invalid("input_not_utf8"))
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Side { Validated(Metrics), Refused(ErrCode) }
enum CliOutcome {
    Compared(Comparison),
    SidesRefused { left: Side, right: Side },
}
fn side(c: &R<Checked>) -> Side {
    match c { Ok(c) => Side::Validated(c.metrics), Err(e) => Side::Refused(*e) }
}
fn cli(args: &[std::ffi::OsString]) -> R<CliOutcome> {
    if args.len() != 4 { return Err(invalid("expected_mode_registry_left_right")); }
    let mode = match args[0].to_str() {
        Some("compare") => CompareKind::TypedAnnotation,
        Some("source-pair") => CompareKind::SourcePair,
        _ => return Err(invalid("unknown_mode")),
    };
    let registry = Registry::load(&read_bounded(Path::new(&args[1]))?)?;
    // Each side is assessed even if the other refuses. Gold/source invalidity
    // and candidate refusal are distinct and never receive match credit.
    let a = read_bounded(Path::new(&args[2])).and_then(|s|check(&s,&registry));
    let b = read_bounded(Path::new(&args[3])).and_then(|s|check(&s,&registry)).and_then(|c|{
        if mode == CompareKind::SourcePair { require_typed_source(&c)?; }
        Ok(c)
    });
    match (&a,&b) {
        (Ok(a),Ok(b)) => Ok(CliOutcome::Compared(compare_checked(a,b,mode)?)),
        _ => Ok(CliOutcome::SidesRefused { left:side(&a),right:side(&b) }),
    }
}
fn failure_name(kind: Failure) -> &'static str {
    match kind { Failure::Invalid => "invalid", Failure::Unsupported => "unsupported", Failure::Resource => "resource_refusal", Failure::Io => "input_error", Failure::Internal => "internal_disagreement" }
}
fn print_metrics(m: Metrics) -> String {
    format!("{{\"calls\":{},\"literal_nodes\":{},\"bindings\":{},\"binding_uses\":{},\"explicit_value_ascriptions\":{},\"value_nodes\":{}}}",
        m.calls, m.literal_nodes, m.bindings, m.uses, m.explicit, m.value_nodes)
}
fn print_side(s: Side) -> String {
    match s {
        Side::Validated(m) => format!("{{\"status\":\"validated\",\"metrics\":{}}}",print_metrics(m)),
        Side::Refused(e) => format!("{{\"status\":\"{}\",\"reason\":\"{}\"}}",failure_name(e.kind),e.code),
    }
}
fn main() {
    // All output is fixed-schema aggregate metadata. No source literals, gold
    // labels, registry strings, canonical program or partial AST are printed.
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match cli(&args) {
        Ok(CliOutcome::Compared(v)) => println!("{{\"schema\":\"idea-a14-strict-annotation-comparator-v1\",\"status\":\"{}\",\"exact_typed_annotation_match\":{},\"roundtrip_verified\":true,\"independent_structural_comparison_agreed\":true,\"left\":{},\"right\":{},\"world_execution\":false,\"reference_identity_verified\":false,\"human_semantics_verified\":false}}",
            if v.exact { "exact_match" } else { "different" }, v.exact, print_metrics(v.left), print_metrics(v.right)),
        Ok(CliOutcome::SidesRefused{left,right}) => {
            println!("{{\"schema\":\"idea-a14-strict-annotation-comparator-v1\",\"status\":\"comparison_refused\",\"left\":{},\"right\":{},\"exact_typed_annotation_match\":null,\"world_execution\":false,\"reference_identity_verified\":false,\"human_semantics_verified\":false}}",print_side(left),print_side(right));
            std::process::exit(2);
        }
        Err(e) => {
            println!("{{\"schema\":\"idea-a14-strict-annotation-comparator-v1\",\"status\":\"{}\",\"reason\":\"{}\",\"exact_typed_annotation_match\":null,\"world_execution\":false,\"reference_identity_verified\":false,\"human_semantics_verified\":false}}",failure_name(e.kind),e.code);
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Entirely invented identifiers. No documented or corpus programs.
    const REG: &str = r#"(registry
      (type String 0) (type Number 0) (type Boolean 0) (type Long 0)
      (type Marker 0) (type Bundle 2) (type Boxed 1)
      (reader MarkerText String Marker)
      (signature pairwise () (pos Number Number) Number)
      (signature textpair () (pos String String) String)
      (signature numeral () (pos) Number)
      (signature joinmarker () (pos Marker Marker) Marker)
      (signature cell (String) (pos String) (Boxed String))
      (signature cell (Number) (pos Number) (Boxed Number))
      (signature Packet () (named (size Number) (tag String)) (Bundle Number String))
      (signature bindcheck () (pos Number Number) Boolean)
    )"#;
    fn reg() -> Registry { Registry::load(REG).unwrap() }
    fn same(a: &str, b: &str) -> bool { compare(&reg(), a, b, CompareKind::TypedAnnotation).unwrap().exact }
    fn err(a: &str) -> ErrCode { check(a, &reg()).err().expect("expected strict refusal") }

    #[test]
    fn exact_typed_structure_and_actual_prefix_type_sugar() {
        assert!(same("(pairwise 7 9)", "^Number (pairwise ^Number 7 ^Number 9)"));
        assert!(same("(numeral)", "^Number (numeral)"));
        assert!(same("(^ (String) cell \"s\")", "^(Boxed String) (^(String) cell ^String \"s\")"));
        assert_eq!(err("^String (pairwise 1 2)").code, "result_ascription_type_mismatch");
        // Type arguments are never erased or inferred from a missing head.
        assert_eq!(err("(cell 4)").code, "undeclared_operation_specialization");
        assert_eq!(err("(^(String) cell 4)").code, "positional_argument_type_mismatch");
        assert!(!same("(^(String) cell \"5\")", "(^(Number) cell 5)"));
    }

    #[test]
    fn exact_positional_and_named_order_preservation() {
        assert!(!same("(pairwise 7 9)", "(pairwise 9 7)"));
        assert!(same("(Packet :size 9 :tag \"q\")", "^(Bundle Number String) (Packet :size ^Number 9 :tag ^String \"q\")"));
        assert!(!same("(Packet :size 9 :tag \"q\")", "(Packet :tag \"q\" :size 9)"));
        assert_eq!(err("(Packet :tag \"q\" :tag \"q\")").code, "duplicate_or_invalid_named_argument");
        assert_eq!(err("(Packet :size 9 :name \"q\")").code, "unknown_named_argument");
        assert_eq!(err("(Packet 9 \"q\")").code, "named_argument_arity");
        assert_eq!(err("(pairwise :first 7 :second 9)").code, "positional_argument_arity");
    }

    #[test]
    fn exact_alpha_renaming_and_dependency_sharing_never_inlined() {
        let a = "(let (x8 7 x5 (pairwise x8 9)) (pairwise x5 x8))";
        let b = "(let (x0 ^Number 7 x1 ^Number (pairwise x0 ^Number 9)) ^Number (pairwise x1 x0))";
        assert!(same(a,b));
        assert!(!same(a, "(pairwise (pairwise 7 9) 7)"));
        assert!(!same(a, "(let (x8 7 x5 (pairwise x8 9)) (pairwise x8 x5))"));
        assert!(!same("(let (x0 7) (pairwise x0 x0))", "(let (x0 7 x1 7) (pairwise x0 x1))"));
        assert!(!same("(let (x0 7 x1 8) x0)", "(let (x0 7) x0)"));
        let c = check(a, &reg()).unwrap();
        assert_eq!(c.metrics.bindings,2); assert_eq!(c.metrics.uses,3);
    }

    #[test]
    fn binder_scope_and_unsupported_lambda_external_reference() {
        assert_eq!(err("(let (x0 x1 x1 7) x0)").code, "unbound_or_forward_reference");
        assert_eq!(err("(let (x0 x0) x0)").code, "unbound_or_forward_reference");
        assert_eq!(err("(let (x0 7 x0 9) x0)").code, "shadowing_or_duplicate_binder");
        assert_eq!(err("(pairwise (let (x0 7) x0) x0)").code, "nested_let_outside_subset");
        assert_eq!(err("(let (x0 7) x0 8)").code, "let_requires_one_body");
        assert_eq!(err("(let (x01 7) x01)").code, "binder_must_be_canonical_x_digits");
        assert!(err("(lambda (^Number x0) x0)").kind == Failure::Unsupported);
        assert!(err("(ExternalReference 7)").kind == Failure::Unsupported);
        assert!(err("(refer 7)").kind == Failure::Unsupported);
        assert_eq!(err("(let (x0 7) ^Number x0)").code, "ascribed_reference_or_let");
    }

    #[test]
    fn exact_string_escapes_utf8_no_normalization() {
        assert!(same(r#"(textpair "é" "🍎")"#, r#"(textpair "\u00e9" "\ud83c\udf4e")"#));
        assert!(!same(r#"(textpair "é" "a")"#, r#"(textpair "e\u0301" "a")"#));
        assert!(same(r#"(textpair "a\"b" "\\" )"#, r#"(textpair "a\u0022b" "\u005c")"#));
        assert!(same(r#"(textpair "\n" "\t")"#, r#"(textpair "\u000a" "\u0009")"#));
        for v in [r#""\ud800""#,r#""\udfff""#,r#""\ud800\u0000""#,r#""\x20""#,r#""\u12""#] {
            assert_eq!(err(v).kind,Failure::Invalid);
        }
        assert_eq!(err("\"abc\u{1}xyz\"").code,"raw_control_in_string");
    }

    #[test]
    fn exact_reader_schema_and_literal_kind() {
        assert!(same(r#"#(MarkerText "invented")"#,r#"^Marker #(MarkerText "invented")"#));
        assert!(same(r#"(joinmarker #(MarkerText "left") #(MarkerText "right"))"#,r#"^Marker (joinmarker ^Marker #(MarkerText "left") ^Marker #(MarkerText "right"))"#));
        assert!(!same(r#"#(MarkerText "a")"#, r#" "a" "#));
        assert!(!same("7","7L"));
        assert!(!same("7","true"));
        assert_eq!(err("#(MarkerText 7)").code,"reader_underlying_type_mismatch");
        assert_eq!(err("#(Unspecified \"x\")").code,"undeclared_reader_schema");
        assert_eq!(err("#(MarkerText \"x\" \"y\")").code,"reader_requires_exact_schema_and_one_literal");
    }

    #[test]
    fn raw_full_typed_pair_requires_full_explicit_value_type_census() {
        let r = reg();
        let a = "(let (x8 7) (pairwise x8 9))";
        let b = "(let (x0 ^Number 7) ^Number (pairwise x0 ^Number 9))";
        let c = compare(&r,a,b,CompareKind::SourcePair).unwrap();
        assert!(c.exact); assert_eq!(c.left.explicit,0); assert_eq!(c.right.explicit,c.right.value_nodes);
        assert_eq!(compare(&r,a,"(let (x0 ^Number 7) ^Number (pairwise x0 9))",CompareKind::SourcePair).unwrap_err().code,
            "typed_source_has_missing_value_ascriptions");
        assert!(!compare(&r,a,"(let (x0 ^Number 8) ^Number (pairwise x0 ^Number 9))",CompareKind::SourcePair).unwrap().exact);
    }

    #[test]
    fn malformed_forms_and_unsupported_precision_refuse_without_prefix() {
        for s in ["(pairwise 7 9","(pairwise 7 9))","(pairwise 7 9) 3","^Number","(",")","^Number ^Number 7"] {
            assert!(check(s,&reg()).is_err(),"{s}");
        }
        for s in ["1.0","1e0","+7","07","-0","-7L","999999999999999999999999999999","null","(1 2)","[]"] {
            assert!(check(s,&reg()).is_err(),"{s}");
        }
        assert!(same("-9223372036854775808","^Number -9223372036854775808"));
        assert!(same("9223372036854775807L","^Long 9223372036854775807L"));
        assert_eq!(err("^Missing 5").code,"undeclared_type");
        assert_eq!(err("^(Boxed Number String) 7").code,"type_constructor_arity");
    }

    #[test]
    fn registry_requires_exact_declared_signature_and_types() {
        for s in [
            "(registry (type Number 1))",
            "(registry (type Number 0) (type Number 0))",
            "(registry (type Number 0) (signature x00 () (pos) Number))",
            "(registry (type Number 0) (signature lambda () (pos) Number))",
            "(registry (type Number 0) (signature a () (pos T) Number))",
            "(registry (type Number 0) (signature a () (pos) Number) (signature a () (pos) Number))",
            "(registry (type Number 0) (signature R () (named (x Number) (x Number)) Number))",
            "(registry (type Number 0) (signature lowercase () (named (x Number)) Number))",
            "(registry (type Number 0) (reader Q Missing Number))",
        ] { assert!(Registry::load(s).is_err(),"{s}"); }
        assert_eq!(check("7",&Registry::load("(registry)").unwrap()).err().unwrap().code,"undeclared_literal_type");
    }

    #[test]
    fn fixed_resource_limits() {
        assert_eq!(err(&" ".repeat(MAX_BYTES+1)).kind,Failure::Resource);
        assert_eq!(err(&format!("\"{}\"", "x".repeat(MAX_STRING+1))).code,"decoded_string_byte_limit");
        assert_eq!(err(&"a".repeat(MAX_SYMBOL+1)).code,"symbol_byte_limit");
        assert_eq!(err(&format!("{}7{}", "(".repeat(MAX_DEPTH+1), ")".repeat(MAX_DEPTH+1))).code,"syntax_depth_limit");
        assert_eq!(err(&format!("({})", "7 ".repeat(MAX_NODES))).code,"syntax_node_limit");
        let s=(0..MAX_BINDINGS+1).map(|i|format!("x{i} 1")).collect::<Vec<_>>().join(" ");
        assert_eq!(err(&format!("(let ({s}) x0)")).code,"let_binding_limit");
    }

    #[test]
    fn exhaustive_authored_alpha_oracle_and_contrast() {
        // Independent expected identity from two selector bits and three
        // typed literal values. Names differ, structural edge choice does not.
        let r=reg(); let mut checked=0;
        for a in 2..5 {
            for b in 7..10 {
                for p in 0..2 {
                    for q in 0..2 {
                        let lhs=format!("(let (x8 {a} x9 {b}) (pairwise x{} x{}))",8+p,8+q);
                        for u in 0..2 {
                            for v in 0..2 {
                                let rhs=format!("(let (x44 {a} x32 {b}) (pairwise x{} x{}))",if u==0{44}else{32},if v==0{44}else{32});
                                let c=compare(&r,&lhs,&rhs,CompareKind::TypedAnnotation).unwrap();
                                assert_eq!(c.exact,(p,q)==(u,v));
                                checked+=1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(checked,144);
    }
}
