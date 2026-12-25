//! A9e typed equality-free relational EPR solver and checkable certificates.
//! Adapted from Phase31's typed logic/EPR grounding/DPLL design. No English
//! interpretation, implicit graph axioms or world commitment. Verification is
//! a separate implementation in a9_logic_verify.
use super::{Res,Store};
use serde::Deserialize;
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

type R<T>=Result<T,String>;
const MAX_REQUEST:usize=128*1024;
const MAX_PREMISES:usize=16;
const MAX_SYMBOLS:usize=16;
const MAX_AST:usize=512;
const MAX_DEPTH:usize=32;
const MAX_NNF:usize=4096;
const MAX_DOMAIN:usize=16;
const MAX_GROUND:usize=45_000;
const MAX_CLAUSES:usize=4096;
const MAX_CLAUSE_LEN:usize=256;
const MAX_PROOF:usize=25_000;
const MAX_PROOF_DEPTH:usize=512;
const MAX_SEARCH:usize=3_000_000;
const MAX_CERT:usize=4*1024*1024;
const MAX_MODEL_EVAL:usize=1_000_000;

#[derive(Clone,Debug,Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Term{Var{binder:u32},Const{symbol:String}}
#[derive(Clone,Debug,Deserialize)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum Formula{
    Atom{predicate:String,args:Vec<Term>},
    Not{body:Box<Formula>},
    And{items:Vec<Formula>},
    Or{items:Vec<Formula>},
    Implies{left:Box<Formula>,right:Box<Formula>},
    Iff{left:Box<Formula>,right:Box<Formula>},
    Xor{left:Box<Formula>,right:Box<Formula>},
    All{binder:u32,body:Box<Formula>},
    Exists{binder:u32,body:Box<Formula>},
}
#[derive(Clone,Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Signature {predicates:BTreeMap<String,usize>,constants:Vec<String>}
#[derive(Clone,Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {schema:String,signature:Signature,premises:Vec<Formula>,conclusion:Formula}
fn symbol(s:&str)->bool{
    !s.is_empty()&&s.len()<=64&&(s.as_bytes()[0].is_ascii_alphabetic()||s.as_bytes()[0]==b'_')
        &&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')
}
fn valid_formula(f:&Formula,s:&Signature,known:&BTreeSet<String>,active:&mut BTreeSet<u32>,ever:&mut BTreeSet<u32>,total:&mut usize,depth:usize)->R<()>{
    *total+=1;
    if *total>MAX_AST||depth>MAX_DEPTH{return Err("formula size/depth budget".into())}
    match f{
        Formula::Atom{predicate,args}=>{
            if s.predicates.get(predicate)!=Some(&args.len()){return Err("unknown predicate or arity mismatch".into())}
            for t in args{
                match t{
                    Term::Var{binder} if active.contains(binder)=>{},
                    Term::Const{symbol} if known.contains(symbol)=>{},
                    _=>return Err("unbound variable or undeclared constant".into())
                }
            }
        },
        Formula::Not{body}=>valid_formula(body,s,known,active,ever,total,depth+1)?,
        Formula::And{items}|Formula::Or{items}=>for x in items{valid_formula(x,s,known,active,ever,total,depth+1)?},
        Formula::Implies{left,right}|Formula::Iff{left,right}|Formula::Xor{left,right}=>{
            valid_formula(left,s,known,active,ever,total,depth+1)?;
            valid_formula(right,s,known,active,ever,total,depth+1)?;
        },
        Formula::All{binder,body}|Formula::Exists{binder,body}=>{
            if !ever.insert(*binder)||!active.insert(*binder){return Err("duplicate binder ID".into())}
            valid_formula(body,s,known,active,ever,total,depth+1)?;
            active.remove(binder);
        }
    }
    Ok(())
}
fn parse_request(v:&Value)->R<Request>{
    if serde_json::to_vec(v).map_err(|e|e.to_string())?.len()>MAX_REQUEST{return Err("request byte budget".into())}
    let mut r:Request=serde_json::from_value(v.clone()).map_err(|e|e.to_string())?;
    if r.schema!="idea-a9e-typed-v1"||r.premises.len()>MAX_PREMISES||
       r.signature.predicates.len()>MAX_SYMBOLS||r.signature.constants.len()>MAX_SYMBOLS{
        return Err("unsupported schema or signature/premise budget".into())
    }
    if r.signature.predicates.iter().any(|(s,a)|!symbol(s)||!(1..=2).contains(a))||
        r.signature.constants.iter().any(|s|!symbol(s)){
        return Err("invalid symbol or predicate arity".into())
    }
    let known:BTreeSet<_>=r.signature.constants.iter().cloned().collect();
    if known.len()!=r.signature.constants.len(){return Err("duplicate constant".into())}
    let mut total=0;
    for f in r.premises.iter().chain(std::iter::once(&r.conclusion)){
        valid_formula(f,&r.signature,&known,&mut BTreeSet::new(),&mut BTreeSet::new(),&mut total,1)?;
    }
    r.signature.constants.sort();
    Ok(r)
}
fn digest(v:&Value)->R<String>{
    Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(v).map_err(|e|e.to_string())?)))
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Stop{NonEpr,Limit}
type BResult<T>=Result<T,Stop>;
#[derive(Clone,Debug)]
enum GroundTerm{Var(u32),Element(usize)}
#[derive(Clone,Debug)]
enum Nnf{Literal{predicate:String,args:Vec<GroundTerm>,positive:bool},And(Vec<Nnf>),Or(Vec<Nnf>),All(u32,Box<Nnf>)}
struct Normalize<'a>{constants:&'a BTreeMap<String,usize>,witnesses:usize,steps:usize}
impl<'a> Normalize<'a>{
    fn count(&mut self,n:usize)->BResult<()>{
        self.steps=self.steps.checked_add(n).ok_or(Stop::Limit)?;
        if self.steps>MAX_NNF{Err(Stop::Limit)}else{Ok(())}
    }
    fn form(&mut self,f:&Formula,positive:bool,env:&mut BTreeMap<u32,usize>,univ:usize)->BResult<Nnf>{
        self.count(1)?;
        Ok(match f{
            Formula::Atom{predicate,args}=>Nnf::Literal{
                predicate:predicate.clone(),positive,
                args:args.iter().map(|t|match t{
                    Term::Var{binder}=>env.get(binder).map_or(GroundTerm::Var(*binder),|&x|GroundTerm::Element(x)),
                    Term::Const{symbol}=>GroundTerm::Element(self.constants[symbol])
                }).collect()
            },
            Formula::Not{body}=>self.form(body,!positive,env,univ)?,
            Formula::And{items}|Formula::Or{items}=>{
                let conj=matches!(f,Formula::And{..})==positive;
                let cs=items.iter().map(|x|self.form(x,positive,env,univ)).collect::<BResult<Vec<_>>>()?;
                if conj{Nnf::And(cs)}else{Nnf::Or(cs)}
            },
            Formula::Implies{left,right}=>{
                let a=self.form(left,!positive,env,univ)?;
                let b=self.form(right,positive,env,univ)?;
                if positive{Nnf::Or(vec![a,b])}else{Nnf::And(vec![a,b])}
            },
            Formula::Iff{left,right}|Formula::Xor{left,right}=>{
                let iff=matches!(f,Formula::Iff{..})==positive;
                self.count(2)?;
                if iff{
                    let a=self.form(left,false,env,univ)?;
                    let b=self.form(right,true,env,univ)?;
                    let c=self.form(right,false,env,univ)?;
                    let d=self.form(left,true,env,univ)?;
                    Nnf::And(vec![Nnf::Or(vec![a,b]),Nnf::Or(vec![c,d])])
                }else{
                    let a=self.form(left,true,env,univ)?;
                    let b=self.form(right,false,env,univ)?;
                    let c=self.form(left,false,env,univ)?;
                    let d=self.form(right,true,env,univ)?;
                    Nnf::Or(vec![Nnf::And(vec![a,b]),Nnf::And(vec![c,d])])
                }
            },
            Formula::All{binder,body}|Formula::Exists{binder,body}=>{
                let universal=matches!(f,Formula::All{..})==positive;
                if universal{Nnf::All(*binder,Box::new(self.form(body,positive,env,univ+1)?))}
                else{
                    if univ!=0{return Err(Stop::NonEpr)}
                    let idx=self.constants.len()+self.witnesses;
                    if idx>=MAX_DOMAIN{return Err(Stop::Limit)}
                    self.witnesses+=1;
                    env.insert(*binder,idx);
                    let x=self.form(body,positive,env,univ)?;
                    env.remove(binder);
                    x
                }
            }
        })
    }
}
type Clause=Vec<i32>;
type Cnf=Vec<Clause>;
type AtomKey=(String,Vec<usize>);
struct Grounded{
    domain:usize,witness_count:usize,constants:BTreeMap<String,usize>,
    atoms:Vec<AtomKey>,clauses:Cnf,
}
fn atom_table(s:&Signature,n:usize)->Vec<AtomKey>{
    let mut out=Vec::new();
    for (p,a) in &s.predicates{
        for i in 0..n{
            if *a==1{out.push((p.clone(),vec![i]));}
            else{for j in 0..n{out.push((p.clone(),vec![i,j]));}}
        }
    }
    out
}
fn canonical_clause(mut c:Clause)->BResult<Option<Clause>>{
    c.sort_unstable();c.dedup();
    if c.iter().any(|x|c.binary_search(&-x).is_ok()){return Ok(None)}
    if c.len()>MAX_CLAUSE_LEN{return Err(Stop::Limit)}
    Ok(Some(c))
}
fn canonical_cnf(mut c:Cnf)->BResult<Cnf>{
    c.sort();c.dedup();
    if c.len()>MAX_CLAUSES{return Err(Stop::Limit)}Ok(c)
}
struct Ground<'a>{n:usize,index:&'a BTreeMap<AtomKey,i32>,steps:usize}
impl<'a> Ground<'a>{
    fn count(&mut self,n:usize)->BResult<()>{
        self.steps=self.steps.checked_add(n).ok_or(Stop::Limit)?;
        if self.steps>MAX_GROUND{Err(Stop::Limit)}else{Ok(())}
    }
    fn and(&mut self,a:Cnf,b:Cnf)->BResult<Cnf>{
        self.count(a.len()+b.len())?;
        let mut a=a;a.extend(b);canonical_cnf(a)
    }
    fn or(&mut self,a:Cnf,b:Cnf)->BResult<Cnf>{
        self.count(a.len().checked_mul(b.len()).ok_or(Stop::Limit)?)?;
        let mut out=BTreeSet::new();
        for x in &a{
            for y in &b{
                let mut c=x.clone();c.extend(y);
                if let Some(c)=canonical_clause(c)?{
                    out.insert(c);
                    if out.len()>MAX_CLAUSES{return Err(Stop::Limit)}
                }
            }
        }
        Ok(out.into_iter().collect())
    }
    fn form(&mut self,f:&Nnf,env:&mut BTreeMap<u32,usize>)->BResult<Cnf>{
        self.count(1)?;
        Ok(match f{
            Nnf::Literal{predicate,args,positive}=>{
                let args=args.iter().map(|x|match x{
                    GroundTerm::Var(v)=>env.get(v).copied().ok_or(Stop::Limit),
                    GroundTerm::Element(i)=>Ok(*i)
                }).collect::<BResult<Vec<_>>>()?;
                let id=*self.index.get(&(predicate.clone(),args)).ok_or(Stop::Limit)?;
                vec![vec![if *positive{id}else{-id}]]
            },
            Nnf::And(items)=>{
                let mut acc=vec![];
                for f in items{let v=self.form(f,env)?;acc=self.and(acc,v)?;}acc
            },
            Nnf::Or(items)=>{
                let mut acc=vec![vec![]];
                for f in items{let v=self.form(f,env)?;acc=self.or(acc,v)?;}acc
            },
            Nnf::All(binder,body)=>{
                let mut acc=vec![];
                for i in 0..self.n{
                    env.insert(*binder,i);
                    let v=self.form(body,env)?;acc=self.and(acc,v)?;
                }
                env.remove(binder);
                acc
            }
        })
    }
}
// Bound all effective branch expansion work before early non-EPR refusal;
// the independent checker still needs to classify a null non-EPR receipt.
fn norm_cost(f:&Formula)->usize{
    let cap=MAX_NNF+1;
    let add=|a:usize,b:usize|a.saturating_add(b).min(cap);
    match f{
        Formula::Atom{..}=>1,
        Formula::Not{body}|Formula::All{body,..}|Formula::Exists{body,..}=>add(1,norm_cost(body)),
        Formula::And{items}|Formula::Or{items}=>items.iter().fold(1,|a,x|add(a,norm_cost(x))),
        Formula::Implies{left,right}=>add(1,add(norm_cost(left),norm_cost(right))),
        Formula::Iff{left,right}|Formula::Xor{left,right}=>add(3,add(norm_cost(left),norm_cost(right)).saturating_mul(2))
    }
}
fn ground(r:&Request,branch:&str)->BResult<Grounded>{
    let work=r.premises.iter().map(norm_cost).sum::<usize>()
        +if branch=="premises"{0}else{norm_cost(&r.conclusion)};
    if work>MAX_NNF{return Err(Stop::Limit)}
    let constants:BTreeMap<_,_>=r.signature.constants.iter().enumerate().map(|(i,s)|(s.clone(),i)).collect();
    let mut norm=Normalize{constants:&constants,witnesses:0,steps:0};
    let mut fs=Vec::new();
    for f in &r.premises{fs.push(norm.form(f,true,&mut BTreeMap::new(),0)?);}
    if branch!="premises"{fs.push(norm.form(&r.conclusion,branch=="positive",&mut BTreeMap::new(),0)?);}
    let n=(constants.len()+norm.witnesses).max(1);
    let witness_count=norm.witnesses;
    let atoms=atom_table(&r.signature,n);
    let index=atoms.iter().enumerate().map(|(i,k)|(k.clone(),(i+1)as i32)).collect();
    let mut g=Ground{n,index:&index,steps:0};let mut clauses=Vec::new();
    for f in &fs{let c=g.form(f,&mut BTreeMap::new())?;clauses=g.and(clauses,c)?;}
    Ok(Grounded{domain:n,witness_count,constants,atoms,clauses})
}
enum SearchResult{Model(Vec<i8>),Proof(usize),Limit}
struct Search<'a>{clauses:&'a Cnf,nodes:Vec<Value>,budget:usize}
enum Scan{Conflict(usize),Unit(usize,i32),Split(usize),Satisfied,Limit}
impl<'a> Search<'a>{
    fn scan(&mut self,a:&[i8])->Scan{
        let mut unit=None;let mut best=None::<(usize,usize)>;
        for (i,c) in self.clauses.iter().enumerate(){
            if self.budget==0{return Scan::Limit}self.budget-=1;
            let mut first=0;let mut free=0;let mut satisfied=false;
            for &l in c{
                let v=a[l.unsigned_abs()as usize];
                if v==0{if first==0{first=l;}free+=1;}
                else if (v>0)==(l>0){satisfied=true;break;}
            }
            if satisfied{continue}
            if free==0{return Scan::Conflict(i)}
            if free==1&&unit.is_none(){unit=Some((i,first));}
            if best.is_none_or(|(n,_)|free<n){best=Some((free,first.unsigned_abs()as usize));}
        }
        if let Some((c,l))=unit{Scan::Unit(c,l)}
        else if let Some((_,v))=best{Scan::Split(v)}
        else{Scan::Satisfied}
    }
    fn node(&mut self,v:Value)->SearchResult{
        if self.nodes.len()>=MAX_PROOF{return SearchResult::Limit}
        let n=self.nodes.len();self.nodes.push(v);SearchResult::Proof(n)
    }
    fn solve(&mut self,mut a:Vec<i8>,depth:usize)->SearchResult{
        if depth>MAX_PROOF_DEPTH||self.budget==0{return SearchResult::Limit}
        match self.scan(&a){
            Scan::Conflict(c)=>self.node(json!({"op":"conflict","clause":c})),
            Scan::Satisfied=>SearchResult::Model(a),
            Scan::Limit=>SearchResult::Limit,
            Scan::Unit(c,l)=>{
                let v=l.unsigned_abs()as usize;a[v]=if l>0{1}else{-1};
                match self.solve(a,depth+1){
                    SearchResult::Proof(n)=>self.node(json!({"op":"unit","clause":c,"literal":l,"next":n})),
                    x=>x
                }
            },
            Scan::Split(v)=>{
                a[v]=-1;
                let left=self.solve(a.clone(),depth+1);
                if let SearchResult::Model(_)=left{return left}
                a[v]=1;
                let right=self.solve(a,depth+1);
                if let SearchResult::Model(_)=right{return right}
                match (left,right){
                    (SearchResult::Proof(f),SearchResult::Proof(t))=>self.node(json!({"op":"split","var":v,"when_false":f,"when_true":t})),
                    _=>SearchResult::Limit
                }
            }
        }
    }
}
// Conservatively bound direct original-formula model replay, independent of
// the normalized EPR ground search. The verifier may short circuit; this
// upper bound never relies on that for admission.
fn model_cost(f:&Formula,n:usize)->usize{
    let cap=MAX_MODEL_EVAL+1;
    let add=|a:usize,b:usize|a.saturating_add(b).min(cap);
    match f{
        Formula::Atom{..}=>1,
        Formula::Not{body}=>add(1,model_cost(body,n)),
        Formula::And{items}|Formula::Or{items}=>items.iter().fold(1,|a,b|add(a,model_cost(b,n))),
        Formula::Implies{left,right}|Formula::Iff{left,right}|Formula::Xor{left,right}=>add(1,add(model_cost(left,n),model_cost(right,n))),
        Formula::All{body,..}|Formula::Exists{body,..}=>add(1,n.saturating_mul(model_cost(body,n)).min(cap))
    }
}
fn model_replay_bound(r:&Request,branch:&str,n:usize)->bool{
    let mut total=0usize;
    for f in &r.premises{total=total.saturating_add(model_cost(f,n));}
    if branch!="premises"{total=total.saturating_add(model_cost(&r.conclusion,n)).saturating_add(1);}
    total<=MAX_MODEL_EVAL
}
fn stop(branch:&str,status:&str)->Value{json!({"branch":branch,"status":status,"certificate":Value::Null})}
fn solve_branch(r:&Request,branch:&str)->Value{
    let g=match ground(r,branch){
        Ok(x)=>x,Err(Stop::NonEpr)=>return stop(branch,"unsupported_non_epr"),Err(Stop::Limit)=>return stop(branch,"resource_limit")
    };
    let mut search=Search{clauses:&g.clauses,nodes:Vec::new(),budget:MAX_SEARCH};
    let (status,certificate)=match search.solve(vec![0;g.atoms.len()+1],1){
        SearchResult::Limit=>return stop(branch,"resource_limit"),
        SearchResult::Model(a)=>{
            if !model_replay_bound(r,branch,g.domain){return stop(branch,"resource_limit")}
            let mut relations:BTreeMap<String,Vec<Vec<usize>>>=r.signature.predicates.keys().map(|p|(p.clone(),vec![])).collect();
            for(i,(p,args))in g.atoms.iter().enumerate(){if a[i+1]>0{relations.get_mut(p).expect("known predicate").push(args.clone());}}
            ("sat",json!({"kind":"model","domain_size":g.domain,"constants":g.constants,"relations":relations}))
        },
        SearchResult::Proof(root)=>{
            let atom_map:Vec<_>=g.atoms.iter().map(|(p,a)|json!({"predicate":p,"args":a})).collect();
            ("unsat",json!({"kind":"epr_refutation","domain_size":g.domain,
                "witness_count":g.witness_count,"atom_map":atom_map,"clauses":g.clauses,
                "proof":{"nodes":search.nodes,"root":root}}))
        }
    };
    if serde_json::to_vec(&certificate).map_or(true,|x|x.len()>MAX_CERT){return stop(branch,"resource_limit")}
    json!({"branch":branch,"status":status,"certificate":certificate})
}
fn classify(b:&[Value])->R<&'static str>{
    let p=b[0]["status"].as_str().ok_or("missing branch status")?;
    let t=b[1]["status"].as_str().ok_or("missing branch status")?;
    let f=b[2]["status"].as_str().ok_or("missing branch status")?;
    if p=="unsat"{
        if t=="sat"||f=="sat"{return Err("inconsistent solver certificates".into())}
        return Ok("inconsistent_premises")
    }
    if t=="unsat"&&f=="unsat"&&p=="sat"{return Err("inconsistent solver certificates".into())}
    if f=="unsat"&&(p=="sat"||t=="sat"){return Ok("entailed")}
    if t=="unsat"&&(p=="sat"||f=="sat"){return Ok("refuted")}
    if t=="sat"&&f=="sat"{return Ok("underdetermined")}
    if [p,t,f].contains(&"unsupported_non_epr"){Ok("unsupported_fragment")}
    else{Ok("unknown_resource_limit")}
}
/// Pure certificate production. No status is independently verified until
/// the separate verifier has checked every emitted certificate and mapping.
pub(super) fn solve_typed(request:&Value)->R<Value>{
    let r=parse_request(request)?;
    let branches:Vec<_>=["premises","positive","negative"].iter().map(|b|solve_branch(&r,b)).collect();
    let status=classify(&branches)?;
    Ok(json!({"schema":"idea-a9e-typed-result-v1","request_sha256":digest(request)?,
        "formal_status":status,"branches":branches}))
}
impl Store{
    /// Check typed hypothetical assumptions, not natural-language semantics.
    pub fn a9e_logic_check_typed(&self,request:Value)->Res<Value>{
        let mut result=solve_typed(&request)?;
        let verified=super::a9_logic_verify::verify_typed_result(&request,&result)?;
        result["proof_verification"]=verified;
        result["world_commitment"]=json!(false);
        result["asserted_world_fact"]=json!(false);
        Ok(result)
    }
    /// Independently replay the result against the explicit typed request.
    pub fn a9e_logic_verify(&self,request:Value,mut receipt:Value)->Res<Value>{
        let obj=receipt.as_object_mut().ok_or("typed result object required")?;
        for key in ["world_commitment","asserted_world_fact"]{
            if let Some(v)=obj.remove(key){if v!=false{return Err("unexpected world commitment".into())}}
        }
        obj.remove("proof_verification");
        let verified=super::a9_logic_verify::verify_typed_result(&request,&receipt)?;
        Ok(json!({"verification":verified,"world_commitment":false,"asserted_world_fact":false}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn var(i:u32)->Value{json!({"kind":"var","binder":i})}
    fn con(s:&str)->Value{json!({"kind":"const","symbol":s})}
    fn atom(p:&str,args:Vec<Value>)->Value{json!({"op":"atom","predicate":p,"args":args})}
    fn n(f:Value)->Value{json!({"op":"not","body":f})}
    fn both(fs:Vec<Value>)->Value{json!({"op":"and","items":fs})}
    fn either(fs:Vec<Value>)->Value{json!({"op":"or","items":fs})}
    fn imp(a:Value,b:Value)->Value{json!({"op":"implies","left":a,"right":b})}
    fn all(i:u32,f:Value)->Value{json!({"op":"all","binder":i,"body":f})}
    fn ex(i:u32,f:Value)->Value{json!({"op":"exists","binder":i,"body":f})}
    fn unary(p:&str,i:u32)->Value{atom(p,vec![var(i)])}
    fn rule(a:&str,b:&str)->Value{all(0,imp(unary(a,0),unary(b,0)))}
    fn req(p:Vec<Value>,h:Value)->Value{json!({"schema":"idea-a9e-typed-v1",
        "signature":{"predicates":{"P":1,"Q":1,"R":1,"Rel":2},"constants":["z","a"]},
        "premises":p,"conclusion":h})}
    fn checked(x:&Value,status:&str)->Value{
        let r=solve_typed(x).unwrap();
        assert_eq!(r["formal_status"],status,"{r}");
        let v=super::super::a9_logic_verify::verify_typed_result(x,&r).unwrap();
        assert_eq!(v["formal_status"],status,"{v}");
        r
    }
    #[test]
    fn actual_checked_positive_negative_unknown_and_inconsistent(){
        let pa=atom("P",vec![con("a")]);let ra=atom("R",vec![con("a")]);
        let x=req(vec![rule("P","Q"),rule("Q","R"),pa.clone()],ra.clone());
        let y=checked(&x,"entailed");
        assert_eq!(y["branches"][2]["certificate"]["kind"],"epr_refutation");
        assert_eq!(y["branches"][1]["certificate"]["kind"],"model");
        let x=req(vec![rule("P","Q"),rule("Q","R"),pa.clone()],n(ra.clone()));
        checked(&x,"refuted");
        let x=req(vec![rule("P","Q")],ex(1,unary("P",1)));
        let y=checked(&x,"underdetermined");
        assert_eq!(y["branches"][1]["certificate"]["kind"],"model");
        assert_eq!(y["branches"][2]["certificate"]["kind"],"model");
        checked(&req(vec![pa.clone(),n(pa)],ra),"inconsistent_premises");
    }
    #[test]
    fn quantifier_duals_empty_classes_no_existential_import(){
        let existence=ex(1,unary("P",1));
        checked(&req(vec![rule("P","Q")],existence.clone()),"underdetermined");
        let disjoint=all(0,imp(unary("P",0),n(unary("Q",0))));
        let witness=ex(1,both(vec![unary("P",1),unary("Q",1)]));
        checked(&req(vec![disjoint],witness),"refuted");
        checked(&req(vec![],both(vec![])),"entailed");
        checked(&req(vec![],either(vec![])),"refuted");
        let x=req(vec![ex(0,unary("P",0))],n(all(1,n(unary("P",1)))));
        checked(&x,"entailed");
    }
    #[test]
    fn conjunction_disjunction_iff_xor_and_binary_grounding(){
        let pa=atom("P",vec![con("a")]);let qa=atom("Q",vec![con("a")]);
        let iff=json!({"op":"iff","left":pa.clone(),"right":qa.clone()});
        checked(&req(vec![iff,pa.clone()],qa.clone()),"entailed");
        let xor=json!({"op":"xor","left":pa.clone(),"right":qa.clone()});
        checked(&req(vec![xor,pa.clone()],qa.clone()),"refuted");
        checked(&req(vec![either(vec![pa.clone(),qa.clone()])],pa),"underdetermined");
        let r=atom("Rel",vec![con("a"),con("z")]);
        let s=atom("Rel",vec![con("z"),con("a")]);
        checked(&req(vec![r],s),"underdetermined");
    }
    #[test]
    fn non_epr_and_invalid_requests_fail_closed(){
        let f=all(0,ex(1,atom("Rel",vec![var(0),var(1)])));
        let x=req(vec![],f);let r=checked(&x,"unsupported_fragment");
        assert_eq!(r["branches"][1]["status"],"unsupported_non_epr");
        assert!(r["branches"][1]["certificate"].is_null());
        for f in [unary("P",0),atom("P",vec![con("missing")]),all(0,all(0,unary("P",0))),atom("P",vec![])]{
            assert!(solve_typed(&req(vec![],f)).is_err());
        }
        let mut x=req(vec![],both(vec![]));x["signature"]["constants"]=json!(["a","a"]);
        assert!(solve_typed(&x).is_err());
        x=req(vec![],both(vec![]));x["extra"]=json!(true);
        assert!(solve_typed(&x).is_err());
    }
    #[test]
    fn actual_resource_refusal_and_quantified_iff_witness_order(){
        let pa=atom("P",vec![con("a")]);
        let mut f=pa.clone();
        for _ in 0..15{f=json!({"op":"iff","left":f,"right":pa.clone()});}
        let r=checked(&req(vec![],f),"unknown_resource_limit");
        for i in [1,2]{assert_eq!(r["branches"][i]["status"],"resource_limit");assert!(r["branches"][i]["certificate"].is_null());}
        let mut x=req(vec![],ex(0,unary("P",0)));
        x["signature"]["constants"]=json!((0..16).map(|i|format!("a{i}")).collect::<Vec<_>>());
        let r=checked(&x,"unknown_resource_limit");
        assert_eq!(r["branches"][1]["status"],"resource_limit");
        let p=ex(1,unary("P",1));let q=ex(2,unary("Q",2));
        let iff=json!({"op":"iff","left":p.clone(),"right":q.clone()});
        let r=checked(&req(vec![iff,p],q),"entailed");
        assert_eq!(r["branches"][2]["certificate"]["witness_count"],3);
    }
    #[test]
    fn real_proof_split_required_and_deterministic(){
        let p=atom("P",vec![con("a")]);let q=atom("Q",vec![con("a")]);
        // Four clauses collectively impossible with no initial unit clause.
        let x=req(vec![either(vec![p.clone(),q.clone()]),
            either(vec![p.clone(),n(q.clone())]),
            either(vec![n(p.clone()),q.clone()]),
            either(vec![n(p),n(q)])],both(vec![]));
        let y=checked(&x,"inconsistent_premises");
        let proof=&y["branches"][0]["certificate"]["proof"]["nodes"];
        assert!(proof.as_array().unwrap().iter().any(|v|v["op"]=="split"));
        assert!(proof.as_array().unwrap().iter().any(|v|v["op"]=="unit"));
        assert_eq!(solve_typed(&x).unwrap(),y);
    }
}
