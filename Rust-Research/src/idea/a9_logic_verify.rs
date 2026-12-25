//! Independent A9e typed logic receipt checker. No calls into solver,
//! DPLL search, shared normalization, lexical priors or world-model state.
//! SAT checks original closed formulas directly; UNSAT reconstructs an
//! equality-free, function-free EPR ground CNF, then checks the proof tree.
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

type VResult<T>=Result<T,String>;
const MAX_REQUEST:usize=128*1024;
const MAX_RESULT:usize=32*1024*1024;
const MAX_CERT:usize=4*1024*1024;
const MAX_AST:usize=512;
const MAX_DEPTH:usize=32;
const MAX_NNF:usize=4096;
const MAX_DOMAIN:usize=16;
const MAX_GROUND:usize=45000;
const MAX_CNF_PAIRS:usize=1_000_000;
const MAX_CLAUSES:usize=4096;
const MAX_LITERALS:usize=256;
const MAX_PROOF:usize=25000;
const MAX_PROOF_DEPTH:usize=512;
const MAX_MODEL_EVAL:usize=1_000_000;

fn keys(v:&Value,expected:&[&str])->VResult<()>{
    let o=v.as_object().ok_or("expected JSON object")?;
    if o.len()!=expected.len()||expected.iter().any(|k|!o.contains_key(*k)){return Err("unexpected or absent object field".into())}Ok(())
}
fn str_field<'a>(v:&'a Value,k:&str)->VResult<&'a str>{v[k].as_str().ok_or_else(||format!("invalid string field {k}"))}
fn array_field<'a>(v:&'a Value,k:&str)->VResult<&'a Vec<Value>>{v[k].as_array().ok_or_else(||format!("invalid array field {k}"))}
fn unsigned(v:&Value)->VResult<usize>{v.as_u64().ok_or("expected nonnegative integer")?.try_into().map_err(|_|"integer out of range".into())}
fn binder(v:&Value)->VResult<u32>{v.as_u64().ok_or("expected binder ID")?.try_into().map_err(|_|"binder out of range".into())}
fn symbol(s:&str)->bool{
    let mut b=s.bytes();
    s.len()<=64&&b.next().is_some_and(|c|c.is_ascii_alphabetic()||c==b'_')&&b.all(|c|c.is_ascii_alphanumeric()||c==b'_')
}
fn identifier(v:&Value)->VResult<String>{
    let s=v.as_str().ok_or("expected symbol")?;
    if !symbol(s){return Err("invalid symbol spelling".into())}Ok(s.into())
}
fn increment(n:&mut usize,max:usize,what:&str)->VResult<()>{
    *n=n.checked_add(1).ok_or("resource counter overflow")?;
    if *n>max{return Err(format!("{what} resource limit"))}Ok(())
}
#[derive(Clone,Debug)]
enum Term{Var(u32),Const(String)}
#[derive(Clone,Copy,Debug)]
enum Binary{Implies,Iff,Xor}
#[derive(Clone,Debug)]
enum Formula{
    Atom(String,Vec<Term>),Not(Box<Formula>),And(Vec<Formula>),Or(Vec<Formula>),
    Bin(Binary,Box<Formula>,Box<Formula>),Quant{all:bool,id:u32,body:Box<Formula>},
}
#[derive(Clone,Debug)]
struct Signature {predicates:BTreeMap<String,usize>,constants:Vec<String>}
#[derive(Clone,Debug)]
struct Request {signature:Signature,premises:Vec<Formula>,conclusion:Formula}
fn parse_term(v:&Value,s:&Signature,scope:&BTreeSet<u32>)->VResult<Term>{
    match str_field(v,"kind")?{
        "var"=>{keys(v,&["kind","binder"])?;let id=binder(&v["binder"])?;if !scope.contains(&id){return Err("unbound variable".into())}Ok(Term::Var(id))}
        "const"=>{keys(v,&["kind","symbol"])?;let name=identifier(&v["symbol"])?;if !s.constants.contains(&name){return Err("undeclared constant".into())}Ok(Term::Const(name))}
        _=>Err("unsupported term kind".into())
    }
}
fn parse_formula(v:&Value,s:&Signature,scope:&mut BTreeSet<u32>,seen:&mut BTreeSet<u32>,count:&mut usize,depth:usize)->VResult<Formula>{
    increment(count,MAX_AST,"AST")?;
    if depth>MAX_DEPTH{return Err("formula depth limit".into())}
    let op=str_field(v,"op")?;
    Ok(match op{
        "atom"=>{
            keys(v,&["op","predicate","args"])?;
            let p=identifier(&v["predicate"])?;
            let a=array_field(v,"args")?;
            if s.predicates.get(&p)!=Some(&a.len()){return Err("predicate undeclared or wrong arity".into())}
            Formula::Atom(p,a.iter().map(|t|parse_term(t,s,scope)).collect::<VResult<_>>()?)
        }
        "not"=>{keys(v,&["op","body"])?;Formula::Not(Box::new(parse_formula(&v["body"],s,scope,seen,count,depth+1)?))}
        "and"|"or"=>{
            keys(v,&["op","items"])?;
            let a=array_field(v,"items")?;
            let mut out=vec![];
            for f in a{out.push(parse_formula(f,s,scope,seen,count,depth+1)?)}
            if op=="and"{Formula::And(out)}else{Formula::Or(out)}
        }
        "implies"|"iff"|"xor"=>{
            keys(v,&["op","left","right"])?;
            let b=match op{"implies"=>Binary::Implies,"iff"=>Binary::Iff,_=>Binary::Xor};
            let l=Box::new(parse_formula(&v["left"],s,scope,seen,count,depth+1)?);
            let r=Box::new(parse_formula(&v["right"],s,scope,seen,count,depth+1)?);
            Formula::Bin(b,l,r)
        }
        "all"|"exists"=>{
            keys(v,&["op","binder","body"])?;
            let id=binder(&v["binder"])?;
            if !seen.insert(id)||!scope.insert(id){return Err("duplicate binder ID within formula".into())}
            let body=Box::new(parse_formula(&v["body"],s,scope,seen,count,depth+1)?);
            scope.remove(&id);Formula::Quant{all:op=="all",id,body}
        }
        _=>return Err("unsupported formula operation".into()),
    })
}
fn parse_request(v:&Value)->VResult<Request>{
    // Bound serialized payload before recursive parsing. The application
    // also enforces request transport size/depth; this checker checks shape.
    if serde_json::to_vec(v).map_err(|e|e.to_string())?.len()>MAX_REQUEST{return Err("request byte limit".into())}
    keys(v,&["schema","signature","premises","conclusion"])?;
    if v["schema"]!="idea-a9e-typed-v1"{return Err("wrong typed-request schema".into())}
    let sig=&v["signature"];keys(sig,&["predicates","constants"])?;
    let po=sig["predicates"].as_object().ok_or("invalid predicate signature")?;
    if po.len()>16{return Err("predicate count limit".into())}
    let mut predicates=BTreeMap::new();
    for (p,a) in po{
        let n=unsigned(a)?;
        if !symbol(p)||!(1..=2).contains(&n){return Err("invalid predicate signature entry".into())}
        predicates.insert(p.clone(),n);
    }
    let ca=array_field(sig,"constants")?;
    if ca.len()>16{return Err("constant count limit".into())}
    let mut constants=BTreeSet::new();
    for c in ca{if !constants.insert(identifier(c)?){return Err("duplicate constant".into())}}
    let signature=Signature{predicates,constants:constants.into_iter().collect()};
    let raw=array_field(v,"premises")?;
    if raw.len()>16{return Err("premise count limit".into())}
    let mut count=0;let mut premises=vec![];
    for f in raw{premises.push(parse_formula(f,&signature,&mut BTreeSet::new(),&mut BTreeSet::new(),&mut count,1)?)}
    let conclusion=parse_formula(&v["conclusion"],&signature,&mut BTreeSet::new(),&mut BTreeSet::new(),&mut count,1)?;
    Ok(Request{signature,premises,conclusion})
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Branch{Premises,Positive,Negative}
impl Branch{
    fn parse(s:&str)->VResult<Self>{match s{"premises"=>Ok(Self::Premises),"positive"=>Ok(Self::Positive),"negative"=>Ok(Self::Negative),_=>Err("invalid branch name".into())}}
    fn name(self)->&'static str{match self{Self::Premises=>"premises",Self::Positive=>"positive",Self::Negative=>"negative"}}
    fn formulas(self,r:&Request)->Vec<(&Formula,bool)>{
        let mut v:Vec<_>=r.premises.iter().map(|f|(f,false)).collect();
        if self!=Self::Premises{v.push((&r.conclusion,self==Self::Negative))}v
    }
}
// Checker-owned polarity conversion, not the solver's normalization.
// Normal form preserves connective order exactly for witness enumeration.
#[derive(Clone,Debug)]
enum Normal{Lit{predicate:String,args:Vec<Term>,neg:bool},And(Vec<Normal>),Or(Vec<Normal>),Quant{all:bool,id:u32,body:Box<Normal>}}
fn normal(f:&Formula,neg:bool,count:&mut usize)->VResult<Normal>{
    // Count every traversed formula occurrence, even a discarded Not,
    // plus generated connective wrappers for iff/xor expansion.
    increment(count,MAX_NNF,"NNF")?;
    if let Formula::Not(b)=f{return normal(b,!neg,count)}
    Ok(match f{
        Formula::Atom(p,a)=>Normal::Lit{predicate:p.clone(),args:a.clone(),neg},
        Formula::And(v)|Formula::Or(v)=>{
            let mut n=vec![];
            for b in v{n.push(normal(b,neg,count)?)}
            let and=matches!(f,Formula::And(_))!=neg;
            if and{Normal::And(n)}else{Normal::Or(n)}
        }
        Formula::Bin(Binary::Implies,l,r)=>{
            if neg{Normal::And(vec![normal(l,false,count)?,normal(r,true,count)?])}
            else{Normal::Or(vec![normal(l,true,count)?,normal(r,false,count)?])}
        }
        Formula::Bin(b,l,r)=>{
            let neq=neg!=matches!(b,Binary::Xor);
            // Iff+ And(Or(!L,R), Or(!R,L)).
            // Iff- Or(And(L,!R), And(!L,R)). Xor reverses polarity.
            increment(count,MAX_NNF,"NNF")?;
            let a=if neq{Normal::And(vec![normal(l,false,count)?,normal(r,true,count)?])}
                else{Normal::Or(vec![normal(l,true,count)?,normal(r,false,count)?])};
            increment(count,MAX_NNF,"NNF")?;
            let b=if neq{Normal::And(vec![normal(l,true,count)?,normal(r,false,count)?])}
                else{Normal::Or(vec![normal(r,true,count)?,normal(l,false,count)?])};
            if neq{Normal::Or(vec![a,b])}else{Normal::And(vec![a,b])}
        }
        Formula::Quant{all,id,body}=>Normal::Quant{all:*all!=neg,id:*id,body:Box::new(normal(body,neg,count)?)},
        Formula::Not(_)=>unreachable!(),
    })
}
fn branch_nnf(r:&Request,b:Branch)->VResult<Vec<Normal>>{
    let mut count=0;let mut out=vec![];
    for (f,n) in b.formulas(r){out.push(normal(f,n,&mut count)?)}Ok(out)
}
fn is_epr(n:&Normal,under_universal:bool)->bool{
    match n{
        Normal::Lit{..}=>true,
        Normal::And(xs)|Normal::Or(xs)=>xs.iter().all(|n|is_epr(n,under_universal)),
        Normal::Quant{all,body,..}=> (*all||!under_universal)&&is_epr(body,under_universal||*all),
    }
}
#[derive(Clone,Debug)]
enum GTerm{Var(u32),Index(usize)}
#[derive(Clone,Debug)]
enum Groundable{Lit{predicate:String,args:Vec<GTerm>,neg:bool},And(Vec<Groundable>),Or(Vec<Groundable>),All{binder:u32,body:Box<Groundable>}}
fn skolemize(n:&Normal,s:&Signature,witness:&mut usize,env:&mut BTreeMap<u32,usize>)->VResult<Groundable>{
    Ok(match n{
        Normal::Lit{predicate,args,neg}=>{
            let mut a=vec![];
            for t in args{a.push(match t{
                Term::Const(c)=>GTerm::Index(s.constants.binary_search(c).map_err(|_|"missing constant")?),
                Term::Var(v)=>env.get(v).map_or(GTerm::Var(*v),|i|GTerm::Index(*i)),
            })}
            Groundable::Lit{predicate:predicate.clone(),args:a,neg:*neg}
        }
        Normal::And(v)|Normal::Or(v)=>{
            let mut out=vec![];for b in v{out.push(skolemize(b,s,witness,env)?)}
            if matches!(n,Normal::And(_)){Groundable::And(out)}else{Groundable::Or(out)}
        }
        Normal::Quant{all:true,id,body}=>Groundable::All{binder:*id,body:Box::new(skolemize(body,s,witness,env)?)},
        Normal::Quant{all:false,id,body}=>{
            let index=s.constants.len()+*witness;
            if index>=MAX_DOMAIN{return Err("Skolem domain resource limit".into())}
            *witness+=1;
            if env.insert(*id,index).is_some(){return Err("duplicate active witness binder".into())}
            let g=skolemize(body,s,witness,env)?;
            env.remove(id);g
        }
    })
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Atom {predicate:String,args:Vec<usize>}
fn atom_map(s:&Signature,n:usize)->Vec<Atom>{
    let mut out=vec![];
    for (p,a) in &s.predicates{
        for i in 0..n{
            if *a==1{out.push(Atom{predicate:p.clone(),args:vec![i]})}
            else{for j in 0..n{out.push(Atom{predicate:p.clone(),args:vec![i,j]})}}
        }
    }out
}
type Clause=Vec<i32>;
type Cnf=Vec<Clause>;
fn clause(mut l:Clause)->VResult<Option<Clause>>{
    l.sort_unstable();l.dedup();
    if l.iter().any(|x|l.binary_search(&(-*x)).is_ok()){return Ok(None)}
    if l.len()>MAX_LITERALS{return Err("CNF clause width limit".into())}Ok(Some(l))
}
fn canonical(mut c:Cnf)->VResult<Cnf>{
    c.sort();c.dedup();
    if c.len()>MAX_CLAUSES{return Err("CNF clause count limit".into())}Ok(c)
}
fn ground_work(steps:&mut usize,amount:usize)->VResult<()>{
    *steps=steps.checked_add(amount).ok_or("ground work overflow")?;
    if *steps>MAX_GROUND{return Err("grounding resource limit".into())}Ok(())
}
fn conjunction(mut a:Cnf,b:Cnf,steps:&mut usize)->VResult<Cnf>{
    ground_work(steps,a.len().checked_add(b.len()).ok_or("CNF merge overflow")?)?;
    a.extend(b);canonical(a)
}
fn disjunction(a:Cnf,b:Cnf,steps:&mut usize,pairs:&mut usize)->VResult<Cnf>{
    let mut set=BTreeSet::new();
    for x in &a{for y in &b{
        increment(pairs,MAX_CNF_PAIRS,"CNF distribution")?;
        ground_work(steps,1)?;
        let mut l=x.clone();l.extend(y);
        if let Some(l)=clause(l)?{set.insert(l);if set.len()>MAX_CLAUSES{return Err("CNF clause count limit".into())}}
    }}Ok(set.into_iter().collect())
}
fn ground(g:&Groundable,n:usize,atoms:&[Atom],env:&mut BTreeMap<u32,usize>,steps:&mut usize,pairs:&mut usize)->VResult<Cnf>{
    increment(steps,MAX_GROUND,"grounding")?;
    match g{
        Groundable::Lit{predicate,args,neg}=>{
            let mut tuple=vec![];
            for arg in args{let index=match arg{GTerm::Index(i)=>*i,GTerm::Var(v)=>*env.get(v).ok_or("unbound ground variable")?};
                if index>=n{return Err("ground constant outside domain".into())}tuple.push(index)}
            let a=Atom{predicate:predicate.clone(),args:tuple};
            let id=i32::try_from(atoms.binary_search(&a).map_err(|_|"unmapped ground atom")?+1).map_err(|_|"ground ID overflow")?;
            Ok(vec![vec![if *neg{-id}else{id}]])
        }
        Groundable::And(xs)|Groundable::Or(xs)=>{
            let and=matches!(g,Groundable::And(_));
            let mut out=if and{vec![]}else{vec![vec![]]};
            for x in xs{
                let b=ground(x,n,atoms,env,steps,pairs)?;
                out=if and{conjunction(out,b,steps)?}else{disjunction(out,b,steps,pairs)?};
            }Ok(out)
        }
        Groundable::All{binder,body}=>{
            let mut out=vec![];
            for i in 0..n{
                if env.insert(*binder,i).is_some(){return Err("duplicate active universal binder".into())}
                let c=ground(body,n,atoms,env,steps,pairs)?;
                env.remove(binder);out=conjunction(out,c,steps)?;
            }Ok(out)
        }
    }
}
struct Reconstruction{domain:usize,witness_count:usize,atoms:Vec<Atom>,clauses:Cnf,ground_steps:usize}
fn reconstruct(r:&Request,b:Branch)->VResult<Reconstruction>{
    let nnf=branch_nnf(r,b)?;
    if nnf.iter().any(|n|!is_epr(n,false)){return Err("unsupported non-EPR branch".into())}
    let mut w=0;let mut gs=vec![];
    for n in &nnf{gs.push(skolemize(n,&r.signature,&mut w,&mut BTreeMap::new())?)}
    let domain=(r.signature.constants.len()+w).max(1);
    if domain>MAX_DOMAIN{return Err("ground domain resource limit".into())}
    let atoms=atom_map(&r.signature,domain);
    let mut ground_steps=0;let mut pairs=0;let mut clauses=vec![];
    for g in &gs{
        let c=ground(g,domain,&atoms,&mut BTreeMap::new(),&mut ground_steps,&mut pairs)?;
        clauses=conjunction(clauses,c,&mut ground_steps)?;
    }
    Ok(Reconstruction{domain,witness_count:w,atoms,clauses,ground_steps})
}

struct Model {domain:usize,constants:BTreeMap<String,usize>,relations:BTreeMap<String,BTreeSet<Vec<usize>>>}
fn model(s:&Signature,c:&Value)->VResult<Model>{
    keys(c,&["kind","domain_size","constants","relations"])?;
    if c["kind"]!="model"{return Err("wrong model certificate kind".into())}
    let domain=unsigned(&c["domain_size"])?;
    if domain==0||domain>MAX_DOMAIN{return Err("invalid finite model domain".into())}
    let cc=c["constants"].as_object().ok_or("invalid model constants")?;
    if cc.len()!=s.constants.len(){return Err("incomplete or extraneous constant map".into())}
    let mut constants=BTreeMap::new();
    for name in &s.constants{
        let index=unsigned(cc.get(name).ok_or("missing interpreted constant")?)?;
        if index>=domain{return Err("constant outside model domain".into())}
        constants.insert(name.clone(),index);
    }
    let rr=c["relations"].as_object().ok_or("invalid model relations")?;
    if rr.len()!=s.predicates.len(){return Err("incomplete or extraneous relation map".into())}
    let mut relations=BTreeMap::new();
    for (p,a) in &s.predicates{
        let rows=rr.get(p).and_then(Value::as_array).ok_or("missing interpreted predicate")?;
        if rows.len()>domain.pow(*a as u32){return Err("relation tuple count exceeds universe".into())}
        let mut tuples=BTreeSet::new();
        for row in rows{
            let row=row.as_array().ok_or("invalid relation tuple")?;
            if row.len()!=*a{return Err("wrong model tuple arity".into())}
            let t:Vec<_>=row.iter().map(unsigned).collect::<VResult<_>>()?;
            if t.iter().any(|i|*i>=domain){return Err("tuple index outside model domain".into())}
            if !tuples.insert(t){return Err("duplicate model tuple".into())}
        }
        relations.insert(p.clone(),tuples);
    }
    Ok(Model{domain,constants,relations})
}
fn original_eval(f:&Formula,m:&Model,env:&mut BTreeMap<u32,usize>,steps:&mut usize)->VResult<bool>{
    increment(steps,MAX_MODEL_EVAL,"direct model evaluation")?;
    match f{
        Formula::Atom(p,args)=>{
            let mut tuple=vec![];
            for a in args{tuple.push(match a{
                Term::Const(s)=>*m.constants.get(s).ok_or("missing interpreted constant")?,
                Term::Var(v)=>*env.get(v).ok_or("missing quantified variable")?,
            })}
            Ok(m.relations.get(p).ok_or("missing interpreted predicate")?.contains(&tuple))
        }
        Formula::Not(b)=>Ok(!original_eval(b,m,env,steps)?),
        Formula::And(v)=>{
            for b in v{if !original_eval(b,m,env,steps)?{return Ok(false)}}Ok(true)
        }
        Formula::Or(v)=>{
            for b in v{if original_eval(b,m,env,steps)?{return Ok(true)}}Ok(false)
        }
        Formula::Bin(op,l,r)=>{
            let a=original_eval(l,m,env,steps)?;
            match op{
                Binary::Implies=>if !a{Ok(true)}else{original_eval(r,m,env,steps)},
                Binary::Iff=>Ok(a==original_eval(r,m,env,steps)?),
                Binary::Xor=>Ok(a!=original_eval(r,m,env,steps)?),
            }
        }
        Formula::Quant{all,id,body}=>{
            // Enumerate the actual model domain, not the solver's Skolem
            // witness choice. Short-circuit only when classical semantics allows.
            for i in 0..m.domain{
                if env.insert(*id,i).is_some(){return Err("duplicate active quantified binder".into())}
                let value=original_eval(body,m,env,steps)?;
                env.remove(id);
                if value!=*all{return Ok(!*all)}
            }Ok(*all)
        }
    }
}
fn check_model(r:&Request,b:Branch,c:&Value)->VResult<Value>{
    // The first A9e slice issues only EPR branch receipts. Direct evaluation
    // remains mathematically sound beyond EPR, but that is not this API scope.
    if branch_nnf(r,b)?.iter().any(|n|!is_epr(n,false)){return Err("model outside supported EPR receipt scope".into())}
    let m=model(&r.signature,c)?;
    let mut steps=0;
    for (f,negate) in b.formulas(r){
        let value=original_eval(f,&m,&mut BTreeMap::new(),&mut steps)?;
        if value==negate{return Err("model does not satisfy original branch formula".into())}
    }
    Ok(json!({"certificate_checked":true,"kind":"model","verification":"direct_original_formula_evaluation","domain_size":m.domain,"formula_evaluation_steps":steps}))
}
#[derive(Clone,Copy,Debug)]
enum Node {Conflict(usize),Unit{clause:usize,lit:i32,next:usize},Split{var:usize,when_false:usize,when_true:usize}}
fn signed_literal(v:&Value,n:usize)->VResult<i32>{
    let x=i32::try_from(v.as_i64().ok_or("unsigned or noninteger literal")?).map_err(|_|"literal outside i32")?;
    if x==0||x.unsigned_abs() as usize>n{return Err("literal outside atom map".into())}Ok(x)
}
fn parse_nodes(c:&Value,atoms:usize,clauses:usize)->VResult<(Vec<Node>,usize)>{
    keys(c,&["nodes","root"])?;
    let raw=array_field(c,"nodes")?;let root=unsigned(&c["root"])?;
    if raw.is_empty()||raw.len()>MAX_PROOF||root!=raw.len()-1{return Err("proof size or root mismatch".into())}
    let mut out=vec![];let mut parents=vec![0usize;raw.len()];
    for (i,p) in raw.iter().enumerate(){
        let mut child=|x:usize|->VResult<()>{
            if x>=i{return Err("forward, cyclic or out of range proof child".into())}
            parents[x]+=1;if parents[x]>1{return Err("shared proof child not permitted".into())}Ok(())
        };
        let node=match str_field(p,"op")?{
            "conflict"=>{
                keys(p,&["op","clause"])?;let c=unsigned(&p["clause"])?;
                if c>=clauses{return Err("proof conflict clause out of range".into())}Node::Conflict(c)
            }
            "unit"=>{
                keys(p,&["op","clause","literal","next"])?;
                let c=unsigned(&p["clause"])?;let lit=signed_literal(&p["literal"],atoms)?;let next=unsigned(&p["next"])?;
                if c>=clauses{return Err("proof unit clause out of range".into())}child(next)?;
                Node::Unit{clause:c,lit,next}
            }
            "split"=>{
                keys(p,&["op","var","when_false","when_true"])?;
                let var=unsigned(&p["var"])?;let when_false=unsigned(&p["when_false"])?;let when_true=unsigned(&p["when_true"])?;
                if var==0||var>atoms||when_false==when_true{return Err("invalid proof split".into())}
                child(when_false)?;child(when_true)?;
                Node::Split{var,when_false,when_true}
            }
            _=>return Err("unsupported proof node".into()),
        };
        out.push(node);
    }
    if parents[root]!=0||parents[..root].iter().any(|p|*p!=1){return Err("orphaned proof node or invalid root".into())}
    Ok((out,root))
}
// Assignment entries: -1 false, 0 unassigned, +1 true. Signed literal
// evaluation returns in that same ternary domain.
fn literal_value(l:i32,assignment:&[i8])->i8{
    let a=assignment[l.unsigned_abs() as usize];
    if l<0{-a}else{a}
}
enum Step{Visit(usize,usize),Assign(usize,i8),Unassign(usize)}
fn check_tree(nodes:&[Node],root:usize,clauses:&Cnf,atom_count:usize)->VResult<usize>{
    // Iterative replay; each child inherits exactly the assumptions of its
    // parent path. Split branches are checked separately, not merged.
    let mut assignment=vec![0i8;atom_count+1];
    let mut stack=vec![Step::Visit(root,1)];
    let mut visited=0usize;let mut deepest=0usize;
    while let Some(step)=stack.pop(){
        match step{
            Step::Assign(id,value)=>{
                if assignment[id]!=0||!matches!(value,-1|1){return Err("proof reassigns active atom".into())}
                assignment[id]=value;
            }
            Step::Unassign(id)=>{
                if assignment[id]==0{return Err("proof assumption stack mismatch".into())}
                assignment[id]=0;
            }
            Step::Visit(i,depth)=>{
                increment(&mut visited,MAX_PROOF,"proof traversal")?;
                if depth>MAX_PROOF_DEPTH{return Err("proof depth resource limit".into())}
                deepest=deepest.max(depth);
                match nodes[i]{
                    Node::Conflict(c)=>{
                        if !clauses[c].iter().all(|l|literal_value(*l,&assignment)==-1){
                            return Err("conflict clause is not fully false on its proof path".into())
                        }
                    }
                    Node::Unit{clause:c,lit,next}=>{
                        let var=lit.unsigned_abs() as usize;
                        if assignment[var]!=0||!clauses[c].contains(&lit)||
                            clauses[c].iter().filter(|l|**l!=lit).any(|l|literal_value(*l,&assignment)!=-1){
                            return Err("unit step not implied by its cited clause".into())
                        }
                        stack.push(Step::Unassign(var));
                        stack.push(Step::Visit(next,depth+1));
                        stack.push(Step::Assign(var,if lit>0{1}else{-1}));
                    }
                    Node::Split{var,when_false,when_true}=>{
                        if assignment[var]!=0{return Err("split atom already assigned on path".into())}
                        stack.push(Step::Unassign(var));
                        stack.push(Step::Visit(when_true,depth+1));
                        stack.push(Step::Assign(var,1));
                        stack.push(Step::Unassign(var));
                        stack.push(Step::Visit(when_false,depth+1));
                        stack.push(Step::Assign(var,-1));
                    }
                }
            }
        }
    }
    if visited!=nodes.len()||assignment.iter().any(|a|*a!=0){return Err("incomplete proof replay".into())}
    Ok(deepest)
}
fn check_refutation(r:&Request,b:Branch,c:&Value)->VResult<Value>{
    keys(c,&["kind","domain_size","witness_count","atom_map","clauses","proof"])?;
    if c["kind"]!="epr_refutation"{return Err("wrong refutation certificate kind".into())}
    let g=reconstruct(r,b)?;
    if unsigned(&c["domain_size"])?!=g.domain||unsigned(&c["witness_count"])?!=g.witness_count{
        return Err("ground domain or existential witness count mismatch".into())
    }
    let atoms=array_field(c,"atom_map")?;
    if atoms.len()!=g.atoms.len(){return Err("ground atom table size mismatch".into())}
    // Check exact 1-based signed-literal ID mapping (order is semantic).
    for (a,e) in atoms.iter().zip(&g.atoms){
        keys(a,&["predicate","args"])?;
        if str_field(a,"predicate")?!=e.predicate||
            array_field(a,"args")?.iter().map(unsigned).collect::<VResult<Vec<_>>>()?!=e.args{
            return Err("ground atom table mismatch".into())
        }
    }
    let clauses=array_field(c,"clauses")?;
    if clauses.len()!=g.clauses.len()||clauses.len()>MAX_CLAUSES{return Err("ground clause count mismatch".into())}
    for (a,e) in clauses.iter().zip(&g.clauses){
        let row=a.as_array().ok_or("invalid clause row")?;
        if row.len()>MAX_LITERALS||row.iter().map(|l|signed_literal(l,g.atoms.len())).collect::<VResult<Vec<_>>>()?!=*e{
            return Err("reconstructed ground clause mismatch".into())
        }
    }
    let (nodes,root)=parse_nodes(&c["proof"],g.atoms.len(),g.clauses.len())?;
    let depth=check_tree(&nodes,root,&g.clauses,g.atoms.len())?;
    Ok(json!({"certificate_checked":true,"kind":"epr_refutation","verification":"independent_epr_ground_cnf_and_proof_replay",
        "domain_size":g.domain,"witness_count":g.witness_count,"ground_atoms":g.atoms.len(),
        "ground_clauses":g.clauses.len(),"ground_steps":g.ground_steps,"proof_nodes":nodes.len(),"proof_depth":depth}))
}
fn check_certificate(r:&Request,b:Branch,c:&Value)->VResult<Value>{
    match str_field(c,"kind")?{
        "model"=>check_model(r,b,c),
        "epr_refutation"=>check_refutation(r,b,c),
        _=>Err("unsupported certificate kind".into()),
    }
}
/// Check one branch certificate without trusting producer formula/grounding.
pub(super) fn verify(request:&Value,branch:&str,certificate:&Value)->VResult<Value>{
    if serde_json::to_vec(certificate).map_err(|e|e.to_string())?.len()>MAX_CERT{return Err("certificate byte resource limit".into())}
    let r=parse_request(request)?;check_certificate(&r,Branch::parse(branch)?,certificate)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Checked{Sat,Unsat,Unsupported,Limited}
fn derive_status(v:[Checked;3])->VResult<&'static str>{
    use Checked::*;
    let [p,h,nh]=v;
    if (p==Unsat&&(h==Sat||nh==Sat))||(p==Sat&&h==Unsat&&nh==Unsat){return Err("logically inconsistent branch statuses".into())}
    Ok(if p==Unsat{"inconsistent_premises"}
        else if nh==Unsat&&(p==Sat||h==Sat){"entailed"}
        else if h==Unsat&&(p==Sat||nh==Sat){"refuted"}
        else if h==Sat&&nh==Sat{"underdetermined"}
        else if v.contains(&Unsupported){"unsupported_fragment"}
        else{"unknown_resource_limit"})
}
/// Pure checker for complete typed-result envelope. Verification certifies
/// every admitted branch fact and independently recomputes aggregate status.
/// Null resource-limit receipt carries no SAT/UNSAT claim and does not prove
/// that a particular producer really consumed all its resources.
pub(super) fn verify_typed_result(request:&Value,result:&Value)->VResult<Value>{
    let r=parse_request(request)?;
    if serde_json::to_vec(result).map_err(|e|e.to_string())?.len()>MAX_RESULT{return Err("result byte resource limit".into())}
    keys(result,&["schema","request_sha256","formal_status","branches"])?;
    if result["schema"]!="idea-a9e-typed-result-v1"{return Err("wrong result schema".into())}
    let digest=format!("{:x}",Sha256::digest(serde_json::to_vec(request).map_err(|e|e.to_string())?));
    if result["request_sha256"]!=digest{return Err("typed request fingerprint mismatch".into())}
    let branches=array_field(result,"branches")?;
    if branches.len()!=3{return Err("must check exactly three branches".into())}
    let mut statuses=vec![];let mut checked=vec![];
    for (row,b) in branches.iter().zip([Branch::Premises,Branch::Positive,Branch::Negative]){
        keys(row,&["branch","status","certificate"])?;
        if row["branch"]!=b.name(){return Err("missing, reordered or duplicate branch".into())}
        let status=str_field(row,"status")?;let cert=&row["certificate"];
        if serde_json::to_vec(cert).map_err(|e|e.to_string())?.len()>MAX_CERT{return Err("certificate byte resource limit".into())}
        let (kind,meta)=match status{
            "sat" if cert["kind"]=="model"=>(Checked::Sat,check_model(&r,b,cert)?),
            "unsat" if cert["kind"]=="epr_refutation"=>(Checked::Unsat,check_refutation(&r,b,cert)?),
            "unsupported_non_epr" if cert.is_null()=>{
                let nnf=branch_nnf(&r,b)?;
                if nnf.iter().all(|n|is_epr(n,false)){return Err("claimed non-EPR branch is inside supported syntactic fragment".into())}
                (Checked::Unsupported,json!({"certificate_checked":false,"verification":"independent_non_epr_fragment_check","claim":"abstention_only"}))
            }
            "resource_limit" if cert.is_null()=>(Checked::Limited,json!({"certificate_checked":false,"verification":"null_certificate_abstention_only","producer_resource_exhaustion_proven":false})),
            _=>return Err("branch status/certificate kind mismatch".into()),
        };
        statuses.push(kind);checked.push(json!({"branch":b.name(),"status":status,"receipt":meta}));
    }
    let statuses:[Checked;3]=statuses.try_into().map_err(|_|"wrong branch count")?;
    let status=derive_status(statuses)?;
    if result["formal_status"]!=status{return Err("formal status does not follow from verified branches".into())}
    Ok(json!({"verified":true,"formal_status":status,"request_sha256":digest,"branches":checked,
        "checker":"independent_a9e_rust_typed_v1","scope":"formal_assumptions_only",
        "english_interpretation_verified":false,"world_commitment":false}))
}

#[cfg(test)]
mod tests{
    use super::*;
    fn atom(p:&str,args:Vec<Value>)->Value{json!({"op":"atom","predicate":p,"args":args})}
    fn c(s:&str)->Value{json!({"kind":"const","symbol":s})}
    fn v(i:u32)->Value{json!({"kind":"var","binder":i})}
    fn all(i:u32,body:Value)->Value{json!({"op":"all","binder":i,"body":body})}
    fn exists(i:u32,body:Value)->Value{json!({"op":"exists","binder":i,"body":body})}
    fn imply(left:Value,right:Value)->Value{json!({"op":"implies","left":left,"right":right})}
    fn request(predicates:Value,constants:Value,premises:Vec<Value>,conclusion:Value)->Value{
        json!({"schema":"idea-a9e-typed-v1","signature":{"predicates":predicates,"constants":constants},
            "premises":premises,"conclusion":conclusion})
    }
    fn receipt(r:&Value,status:&str,branches:Vec<Value>)->Value{json!({"schema":"idea-a9e-typed-result-v1",
        "request_sha256":format!("{:x}",Sha256::digest(serde_json::to_vec(r).unwrap())),"formal_status":status,"branches":branches})}
    fn branch(name:&str,status:&str,certificate:Value)->Value{json!({"branch":name,"status":status,"certificate":certificate})}
    fn model_cert(n:usize,constants:Value,relations:Value)->Value{json!({"kind":"model","domain_size":n,"constants":constants,"relations":relations})}
    fn proof_cert(n:usize,w:usize,atoms:Value,clauses:Value,nodes:Vec<Value>)->Value{
        json!({"kind":"epr_refutation","domain_size":n,"witness_count":w,"atom_map":atoms,"clauses":clauses,"proof":{"root":nodes.len()-1,"nodes":nodes}})
    }
    fn atom_entry(p:&str,args:&[usize])->Value{json!({"predicate":p,"args":args})}
    // Authored formal fixture, no producer certificate or corpus used.
    fn hierarchy()->(Value,Value){
        let r=request(json!({"Cabin":1,"House":1,"Building":1}),json!(["a"]),vec![
            all(0,imply(atom("Cabin",vec![v(0)]),atom("House",vec![v(0)]))),
            all(1,imply(atom("House",vec![v(1)]),atom("Building",vec![v(1)]))),
            atom("Cabin",vec![c("a")])
        ],atom("Building",vec![c("a")]));
        let m=model_cert(1,json!({"a":0}),json!({"Building":[[0]],"Cabin":[[0]],"House":[[0]]}));
        // Ground atom IDs: Building=1,Cabin=2,House=3.
        // Cabin(a), Cabin->House, House->Building, not Building(a).
        let u=proof_cert(1,0,json!([atom_entry("Building",&[0]),atom_entry("Cabin",&[0]),atom_entry("House",&[0])]),
          json!([[-3,1],[-2,3],[-1],[2]]),vec![
            json!({"op":"conflict","clause":2}),
            json!({"op":"unit","clause":0,"literal":1,"next":0}),
            json!({"op":"unit","clause":1,"literal":3,"next":1}),
            json!({"op":"unit","clause":3,"literal":2,"next":2})]);
        let result=receipt(&r,"entailed",vec![branch("premises","sat",m.clone()),branch("positive","sat",m),branch("negative","unsat",u)]);
        (r,result)
    }
    #[test]
    fn independently_authored_entailment_and_tamper_rejection(){
        let (r,out)=hierarchy();
        let checked=verify_typed_result(&r,&out).unwrap();
        assert_eq!(checked["formal_status"],"entailed");
        assert_eq!(checked["branches"][2]["receipt"]["proof_nodes"],4);
        assert!(verify(&r,"negative",&out["branches"][2]["certificate"]).is_ok());
        let mut bad=out.clone();bad["formal_status"]=json!("refuted");assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["request_sha256"]=json!("tampered");assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][1]["branch"]=json!("negative");assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][2]["certificate"]["atom_map"].as_array_mut().unwrap().swap(0,1);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][2]["certificate"]["clauses"][0]=json!([-3,2]);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][2]["certificate"]["proof"]["nodes"][2]["literal"]=json!(-3);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][2]["certificate"]["proof"]["nodes"][3]["next"]=json!(3);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][2]["certificate"]["proof"]["nodes"][3]["next"]=json!(0);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][2]["certificate"]["proof"]["nodes"][0]["clause"]=json!(3);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][0]["certificate"]["relations"]["Cabin"]=json!([]);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][0]["certificate"]["relations"]["Cabin"]=json!([[0],[0]]);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][0]["certificate"]["constants"]["a"]=json!(1);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["branches"][0]["certificate"]["relations"]["Other"]=json!([]);assert!(verify_typed_result(&r,&bad).is_err());
        let mut bad=out.clone();bad["proof_verification"]=json!(true);assert!(verify_typed_result(&r,&bad).is_err());
    }
    #[test]
    fn existential_witness_and_dual_countermodels(){
        let r=request(json!({"P":1}),json!([]),vec![exists(0,atom("P",vec![v(0)]))],exists(0,atom("P",vec![v(0)])));
        let m=model_cert(1,json!({}),json!({"P":[[0]]}));
        let u=proof_cert(1,1,json!([atom_entry("P",&[0])]),json!([[-1],[1]]),
            vec![json!({"op":"conflict","clause":0}),json!({"op":"unit","clause":1,"literal":1,"next":0})]);
        let out=receipt(&r,"entailed",vec![branch("premises","sat",m.clone()),branch("positive","sat",m),branch("negative","unsat",u)]);
        assert!(verify_typed_result(&r,&out).is_ok());
        let mut bad=out.clone();bad["branches"][2]["certificate"]["witness_count"]=json!(0);assert!(verify_typed_result(&r,&bad).is_err());
        let r2=request(json!({"P":1}),json!(["a"]),vec![],atom("P",vec![c("a")]));
        let yes=model_cert(1,json!({"a":0}),json!({"P":[[0]]}));let no=model_cert(1,json!({"a":0}),json!({"P":[]}));
        let dual=receipt(&r2,"underdetermined",vec![branch("premises","sat",no.clone()),branch("positive","sat",yes),branch("negative","sat",no)]);
        assert_eq!(verify_typed_result(&r2,&dual).unwrap()["formal_status"],"underdetermined");
        let mut wrong=dual;wrong["branches"][2]["certificate"]["relations"]["P"]=json!([[0]]);
        assert!(verify_typed_result(&r2,&wrong).is_err());
    }
    #[test]
    fn split_tree_checks_both_branches_and_inconsistent_premises(){
        let p=atom("P",vec![c("a")]);let q=atom("Q",vec![c("a")]);
        let np=json!({"op":"not","body":p});let nq=json!({"op":"not","body":q});
        let r=request(json!({"P":1,"Q":1}),json!(["a"]),vec![
            json!({"op":"or","items":[p,q]}),json!({"op":"or","items":[p,nq]}),
            json!({"op":"or","items":[np,q]}),json!({"op":"or","items":[np,nq]})
        ],json!({"op":"and","items":[]}));
        // Clauses sorted: [-2,-1],[-2,1],[-1,2],[1,2].
        // Split P then Q on both paths; each leaf cites actual false clause.
        let u=proof_cert(1,0,json!([atom_entry("P",&[0]),atom_entry("Q",&[0])]),
            json!([[-2,-1],[-2,1],[-1,2],[1,2]]),vec![
                json!({"op":"conflict","clause":3}),json!({"op":"conflict","clause":1}),
                json!({"op":"split","var":2,"when_false":0,"when_true":1}),
                json!({"op":"conflict","clause":2}),json!({"op":"conflict","clause":0}),
                json!({"op":"split","var":2,"when_false":3,"when_true":4}),
                json!({"op":"split","var":1,"when_false":2,"when_true":5})]);
        assert!(verify(&r,"premises",&u).is_ok());
        let mut bad=u.clone();bad["proof"]["nodes"][6]["when_true"]=json!(2);assert!(verify(&r,"premises",&bad).is_err());
        let mut bad=u.clone();bad["proof"]["nodes"][5]["var"]=json!(1);assert!(verify(&r,"premises",&bad).is_err());
        // With P itself refuted, missing other receipts carry no answer claim.
        let out=receipt(&r,"inconsistent_premises",vec![branch("premises","unsat",u),
            branch("positive","resource_limit",Value::Null),branch("negative","resource_limit",Value::Null)]);
        assert_eq!(verify_typed_result(&r,&out).unwrap()["formal_status"],"inconsistent_premises");
    }
    #[test]
    fn fragment_invalid_binding_and_empty_domain_checks(){
        let r=request(json!({"R":2}),json!([]),vec![],all(0,exists(1,atom("R",vec![v(0),v(1)]))));
        let m=model_cert(1,json!({}),json!({"R":[]}));
        let out=receipt(&r,"unsupported_fragment",vec![branch("premises","sat",m.clone()),
            branch("positive","unsupported_non_epr",Value::Null),branch("negative","sat",m)]);
        assert_eq!(verify_typed_result(&r,&out).unwrap()["formal_status"],"unsupported_fragment");
        let mut bad=out.clone();bad["branches"][0]=branch("premises","unsupported_non_epr",Value::Null);assert!(verify_typed_result(&r,&bad).is_err());
        let mut invalid=r.clone();invalid["conclusion"]["body"]["binder"]=json!(0);
        assert!(verify_typed_result(&invalid,&out).is_err());
        let mut invalid=r.clone();invalid["conclusion"]["body"]["body"]["args"][0]=v(99);
        assert!(verify_typed_result(&invalid,&out).is_err());
        let mut bad=out.clone();bad["branches"][2]["certificate"]["domain_size"]=json!(0);
        assert!(verify_typed_result(&r,&bad).is_err());
        // Empty conjunction true, empty disjunction false.
        let r=request(json!({"P":1}),json!([]),vec![json!({"op":"or","items":[]})],json!({"op":"and","items":[]}));
        let u=proof_cert(1,0,json!([atom_entry("P",&[0])]),json!([[]]),vec![json!({"op":"conflict","clause":0})]);
        assert!(verify(&r,"premises",&u).is_ok());
    }
    #[test]
    fn proof_size_depth_and_signed_literal_resource_rejections(){
        let (r,out)=hierarchy();let cert=&out["branches"][2]["certificate"];
        let mut bad=cert.clone();bad["proof"]["nodes"][2]["literal"]=json!(i32::MIN);
        assert!(verify(&r,"negative",&bad).is_err());
        let mut bad=cert.clone();bad["proof"]["nodes"]=json!(vec![json!({"op":"conflict","clause":0});MAX_PROOF+1]);
        bad["proof"]["root"]=json!(MAX_PROOF);
        assert!(verify(&r,"negative",&bad).is_err());
        // Direct tree with a long logically harmless sequence of valid units:
        // verifier must reject on depth even though each cited unit is valid.
        let n=MAX_PROOF_DEPTH+1;
        let mut clauses:Cnf=(1..n).map(|i|vec![i as i32]).collect();clauses.push(vec![]);
        let mut nodes=vec![Node::Conflict(n-1)];
        for i in (0..n-1).rev(){nodes.push(Node::Unit{clause:i,lit:(i+1) as i32,next:nodes.len()-1})}
        assert!(check_tree(&nodes,nodes.len()-1,&clauses,n).is_err());
    }
}
