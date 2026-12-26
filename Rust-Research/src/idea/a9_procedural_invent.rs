//! A9j bounded typed-AST procedural invention. The finite grammar and primitive
//! operations are supplied, not a catalog of quantifier families or target
//! formulas. Complete finite behavioral coverage is independently checked by
//! enumerating every literal AST, quotienting only after exhaustive evaluation
//! on the frozen finite domain, and composing every pair of literal behavior
//! classes. No claim of unbounded equivalence, English meaning, or world truth.
use super::{Book,Res,Store,rec,sha,valid_id};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::OnceLock;

const SCHEMA:&str="idea-a9j-procedural-spec-v1";
const GRAMMAR:&str="a9j-complete-two-literal-set-grammar-v1";
const DOMAIN:&str="finite_complete_set_world_1_to_4_v1";
const MAX_UNIVERSE:usize=4;
const MAX_WORLD_INPUT:usize=64;
const WORLDS:usize=340;
const SIGNATURES:usize=69;
const WORDS:usize=(WORLDS+63)/64;
const MAX_GENERATED_ASTS:usize=50_000;
const MAX_LITERAL_NODE_STEPS:u64=5_000_000;
const MAX_COMPOSITION_CHECKS:u64=12_000_000;
const MAX_COMPOSITION_WORDS:u64=250_000;
const MAX_AST_NODES:usize=21;
const MAX_AST_DEPTH:usize=6;
const MAX_SELECTION_PROBES:u64=5_000_000;
const MAX_EVENTS:usize=64;
const MAX_FILTER_PROBES:u64=1_200_000;

fn strict_id(s:&str)->Res<()>{
    valid_id(s)?;
    if s.len()>80||!s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'-'|b'.')){
        return Err("procedural identifiers must be 1..80 ASCII alphanumeric/dot/dash/underscore bytes".into())
    }Ok(())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct World{
    universe:Vec<String>,
    restrictor:Vec<String>,
    scope:Vec<String>,
    complete_membership:bool,
}
impl World{
    fn normalize(mut self)->Res<Self>{
        if self.universe.is_empty()||self.universe.len()>MAX_WORLD_INPUT||
            self.restrictor.len()>self.universe.len()||self.scope.len()>self.universe.len(){
            return Err("nonempty bounded finite universe and membership required".into())
        }
        for xs in [&mut self.universe,&mut self.restrictor,&mut self.scope]{
            for x in xs.iter(){strict_id(x)?}xs.sort();
            if xs.windows(2).any(|p|p[0]==p[1]){return Err("duplicate element in finite set".into())}
        }
        if self.restrictor.iter().chain(&self.scope).any(|x|self.universe.binary_search(x).is_err()){
            return Err("membership outside supplied universe".into())
        }Ok(self)
    }
    fn decode(v:&Value)->Res<Self>{serde_json::from_value::<Self>(v.clone())?.normalize()}
    fn in_domain(&self)->bool{self.complete_membership&&self.universe.len()<=MAX_UNIVERSE}
    fn masks(&self)->Res<[u8;3]>{
        if !self.in_domain(){return Err("world outside frozen complete size-1..4 domain".into())}
        let mut r=0u8;let mut s=0u8;
        for (i,x) in self.universe.iter().enumerate(){
            if self.restrictor.binary_search(x).is_ok(){r|=1<<i}
            if self.scope.binary_search(x).is_ok(){s|=1<<i}
        }
        Ok([(1u8<<self.universe.len())-1,r,s])
    }
    /// Signature by number of elements in neither, R only, S only, and both.
    /// It is not identity across worlds. Invariance of every generated literal
    /// across all matching signatures is exhaustively checked in catalog build.
    fn signature(&self)->Res<[u8;4]>{
        let [u,r,s]=self.masks()?;
        Ok([(u&!(r|s)).count_ones() as u8,(r&!s).count_ones() as u8,
            (s&!r).count_ones() as u8,(r&s).count_ones() as u8])
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Experiment{id:String,world:World}
fn pool()->Res<Vec<Experiment>>{
    let mut result=Vec::new();let mut ids=BTreeSet::new();
    for n in 1..=MAX_UNIVERSE{
        let universe=(0..n).map(|i|format!("j{i}")).collect::<Vec<_>>();
        for code in 0..4usize.pow(n as u32){
            let mut k=code;let mut r=Vec::new();let mut s=Vec::new();
            for x in &universe{
                let bits=k%4;k/=4;if bits&1!=0{r.push(x.clone())}if bits&2!=0{s.push(x.clone())}
            }
            let world=World{universe:universe.clone(),restrictor:r,scope:s,complete_membership:true}.normalize()?;
            let id=format!("astworld-{}",&sha(&world)?[..32]);
            if !ids.insert(id.clone()){return Err("experiment digest collision".into())}
            result.push(Experiment{id,world});
        }
    }
    if result.len()!=WORLDS{return Err("frozen world pool inventory mismatch".into())}Ok(result)
}

// The grammar is intentionally finite and typed. It has arbitrary
// combinations of its primitives, but does not permit recursive set terms,
// arbitrary arithmetic, functions, identity tests, or deeper Boolean trees.
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
enum SetVar{Universe,Restrictor,Scope}
const VARS:[SetVar;3]=[SetVar::Universe,SetVar::Restrictor,SetVar::Scope];
impl SetVar{
    fn index(self)->usize{match self{Self::Universe=>0,Self::Restrictor=>1,Self::Scope=>2}}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum SetExpr{
    Variable{var:SetVar},
    Intersection{left:SetVar,right:SetVar},
    Union{left:SetVar,right:SetVar},
    Difference{left:SetVar,right:SetVar},
}
impl SetExpr{
    fn nodes(&self)->usize{match self{Self::Variable{..}=>1,_=>3}}
    fn depth(&self)->usize{match self{Self::Variable{..}=>1,_=>2}}
    fn valid(&self)->bool{match self{
        Self::Variable{..}=>true,
        Self::Intersection{left,right}|Self::Union{left,right}=>left<right,
        Self::Difference{left,right}=>left!=right,
    }}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum NatExpr{
    Cardinality{set:SetExpr},
    Constant{value:u8},
}
impl NatExpr{
    fn nodes(&self)->usize{match self{Self::Cardinality{set}=>1+set.nodes(),Self::Constant{..}=>1}}
    fn depth(&self)->usize{match self{Self::Cardinality{set}=>1+set.depth(),Self::Constant{..}=>1}}
    fn valid(&self)->bool{match self{Self::Cardinality{set}=>set.valid(),Self::Constant{value}=>*value<=2}}
    fn is_constant(&self)->bool{matches!(self,Self::Constant{..})}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum Atom{
    Equal{left:NatExpr,right:NatExpr},
    GreaterThan{left:NatExpr,right:NatExpr},
}
impl Atom{
    fn args(&self)->(&NatExpr,&NatExpr){match self{Self::Equal{left,right}|Self::GreaterThan{left,right}=>(left,right)}}
    fn nodes(&self)->usize{let (a,b)=self.args();1+a.nodes()+b.nodes()}
    fn depth(&self)->usize{let (a,b)=self.args();1+a.depth().max(b.depth())}
    fn valid(&self)->bool{
        let (a,b)=self.args();a.valid()&&b.valid()&&a!=b&&!(a.is_constant()&&b.is_constant())&&
            (!matches!(self,Self::Equal{..})||a<b)
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum Literal{
    Atom{atom:Atom},
    Not{atom:Atom},
}
impl Literal{
    fn atom(&self)->&Atom{match self{Self::Atom{atom}|Self::Not{atom}=>atom}}
    fn nodes(&self)->usize{self.atom().nodes()+usize::from(matches!(self,Self::Not{..}))}
    fn depth(&self)->usize{self.atom().depth()+usize::from(matches!(self,Self::Not{..}))}
    fn valid(&self)->bool{self.atom().valid()}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum Program{
    Literal{literal:Literal},
    And{left:Literal,right:Literal},
    Or{left:Literal,right:Literal},
}
impl Program{
    fn nodes(&self)->usize{match self{Self::Literal{literal}=>literal.nodes(),Self::And{left,right}|Self::Or{left,right}=>1+left.nodes()+right.nodes()}}
    fn depth(&self)->usize{match self{Self::Literal{literal}=>literal.depth(),Self::And{left,right}|Self::Or{left,right}=>1+left.depth().max(right.depth())}}
    fn composite(&self)->bool{!matches!(self,Self::Literal{..})}
    fn valid(&self)->bool{
        self.nodes()<=MAX_AST_NODES&&self.depth()<=MAX_AST_DEPTH&&match self{
            Self::Literal{literal}=>literal.valid(),
            Self::And{left,right}|Self::Or{left,right}=>left.valid()&&right.valid()&&left<right,
        }
    }
}
fn literals()->Vec<Literal>{
    let mut sets=VARS.into_iter().map(|var|SetExpr::Variable{var}).collect::<Vec<_>>();
    for (i,a) in VARS.into_iter().enumerate(){
        for b in VARS.into_iter().skip(i+1){
            sets.push(SetExpr::Intersection{left:a,right:b});sets.push(SetExpr::Union{left:a,right:b});
            sets.push(SetExpr::Difference{left:a,right:b});sets.push(SetExpr::Difference{left:b,right:a});
        }
    }
    let mut terms=sets.into_iter().map(|set|NatExpr::Cardinality{set}).collect::<Vec<_>>();
    terms.extend((0..=2).map(|value|NatExpr::Constant{value}));terms.sort();
    let mut result=Vec::new();
    for (i,a) in terms.iter().enumerate(){
        for b in terms.iter().skip(i+1){
            if a.is_constant()&&b.is_constant(){continue}
            for atom in [
                Atom::Equal{left:a.clone(),right:b.clone()},
                Atom::GreaterThan{left:a.clone(),right:b.clone()},
                Atom::GreaterThan{left:b.clone(),right:a.clone()},
            ]{
                result.push(Literal::Atom{atom:atom.clone()});result.push(Literal::Not{atom});
            }
        }
    }result
}

// Learner evaluation over small finite bit masks. Every literal's exact AST
// node work is accounted for; no short-circuit hides a primitive evaluation.
fn set_mask(e:&SetExpr,m:[u8;3])->u8{match e{
    SetExpr::Variable{var}=>m[var.index()],
    SetExpr::Intersection{left,right}=>m[left.index()]&m[right.index()],
    SetExpr::Union{left,right}=>m[left.index()]|m[right.index()],
    SetExpr::Difference{left,right}=>m[left.index()]&!m[right.index()],
}}
fn nat_mask(e:&NatExpr,m:[u8;3])->u32{match e{
    NatExpr::Cardinality{set}=>set_mask(set,m).count_ones(),
    NatExpr::Constant{value}=>*value as u32,
}}
fn literal_mask(e:&Literal,m:[u8;3])->bool{
    let (a,b)=e.atom().args();let (a,b)=(nat_mask(a,m),nat_mask(b,m));
    let t=match e.atom(){Atom::Equal{..}=>a==b,Atom::GreaterThan{..}=>a>b};
    if matches!(e,Literal::Not{..}){!t}else{t}
}
fn program_mask(e:&Program,m:[u8;3])->bool{match e{
    Program::Literal{literal}=>literal_mask(literal,m),
    Program::And{left,right}=>literal_mask(left,m)&literal_mask(right,m),
    Program::Or{left,right}=>literal_mask(left,m)|literal_mask(right,m),
}}
// Independent direct interpreter: operate on local entity ID sets, not the
// learner bit arithmetic, behavior vectors, or candidate enumeration.
fn ids<'a>(v:SetVar,w:&'a World)->&'a [String]{match v{SetVar::Universe=>&w.universe,SetVar::Restrictor=>&w.restrictor,SetVar::Scope=>&w.scope}}
fn set_direct<'a>(e:&SetExpr,w:&'a World)->BTreeSet<&'a str>{
    match e{
        SetExpr::Variable{var}=>ids(*var,w).iter().map(String::as_str).collect(),
        SetExpr::Intersection{left,right}=>ids(*left,w).iter().filter(|x|ids(*right,w).contains(x)).map(String::as_str).collect(),
        SetExpr::Union{left,right}=>ids(*left,w).iter().chain(ids(*right,w)).map(String::as_str).collect(),
        SetExpr::Difference{left,right}=>ids(*left,w).iter().filter(|x|!ids(*right,w).contains(x)).map(String::as_str).collect(),
    }
}
fn nat_direct(e:&NatExpr,w:&World)->usize{match e{
    NatExpr::Cardinality{set}=>set_direct(set,w).len(),
    NatExpr::Constant{value}=>*value as usize,
}}
fn literal_direct(e:&Literal,w:&World)->bool{
    let t=match e.atom(){
        Atom::Equal{left,right}=>nat_direct(left,w)==nat_direct(right,w),
        Atom::GreaterThan{left,right}=>nat_direct(left,w)>nat_direct(right,w),
    };
    match e{Literal::Atom{..}=>t,Literal::Not{..}=>!t}
}
fn program_direct(e:&Program,w:&World)->bool{match e{
    Program::Literal{literal}=>literal_direct(literal,w),
    Program::And{left,right}=>{let a=literal_direct(left,w);let b=literal_direct(right,w);a&&b},
    Program::Or{left,right}=>{let a=literal_direct(left,w);let b=literal_direct(right,w);a||b},
}}

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Bits([u64;WORDS]);
impl Bits{
    fn empty()->Self{Self([0;WORDS])}
    fn get(&self,i:usize)->bool{((self.0[i/64]>>(i%64))&1)!=0}
    fn set(&mut self,i:usize,t:bool){if t{self.0[i/64]|=1<<(i%64)}}
    fn pair(self,b:Self,and:bool)->Self{
        let mut v=[0;WORDS];for i in 0..WORDS{v[i]=if and{self.0[i]&b.0[i]}else{self.0[i]|b.0[i]}}Self(v)
    }
    fn hex(&self)->String{self.0.iter().map(|x|format!("{x:016x}")).collect()}
}
#[derive(Clone,Debug)]
struct LiteralClass{representative:Literal,order:String,checker_bits:Bits,members:Vec<String>}
#[derive(Clone,Debug)]
struct Accumulator{representative:Program,order:String,checker_bits:Bits,members:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct CandidateDescription{
    behavior_id:String,
    representative_ast:Program,
    representative_ast_sha256:String,
    nodes:usize,
    depth:usize,
    composite:bool,
    generated_equivalent_representative_forms:usize,
    equivalent_generated_forms_sha256:String,
    finite_behavior_sha256:String,
}
#[derive(Clone,Debug)]
struct Candidate{description:CandidateDescription,behavior:Bits,checker_behavior:Bits}
#[derive(Debug)]
struct Catalog{
    pool:Vec<Experiment>,
    groups:Vec<Vec<usize>>,
    signature_first:BTreeMap<[u8;4],usize>,
    candidates:Vec<Candidate>,
    by_id:BTreeMap<String,usize>,
    summary:Value,
    catalog_sha256:String,
}
impl Catalog{
    fn index(&self,id:&str)->Res<usize>{self.by_id.get(id).copied().ok_or_else(||"unknown finite behavior ID".into())}
    fn world_index(&self,w:&World)->Res<usize>{self.signature_first.get(&w.signature()?).copied().ok_or_else(||"world signature outside frozen pool".into())}
}
fn canonical_order<T:Serialize>(v:&T)->Res<String>{Ok(serde_json::to_string(v)?)}
fn add_program(m:&mut BTreeMap<Bits,Accumulator>,b:Bits,check:Bits,p:Program)->Res<()>{
    if !p.valid()||b!=check{return Err("typed program or independent finite behavior mismatch".into())}
    let order=canonical_order(&p)?;let member=sha(&p)?;
    if let Some(old)=m.get_mut(&b){
        if old.checker_bits!=check{return Err("independent finite equivalence mismatch".into())}
        if (p.nodes(),&order)<(old.representative.nodes(),&old.order){old.representative=p;old.order=order;}
        old.members.push(member);
    }else{m.insert(b,Accumulator{representative:p,order,checker_bits:check,members:vec![member]});}
    Ok(())
}
fn grammar_contract()->Value{json!({
    "grammar_version":GRAMMAR,
    "sets":"U,R,S or one union/intersection over distinct unordered variables or one directed difference over distinct variables",
    "natural_terms":"cardinality of a set term or literal 0,1,2",
    "boolean_atoms":"equal over distinct canonically ordered terms or directed greater-than over distinct terms; at least one cardinality term",
    "literals":"atom or one logical not of atom",
    "programs":"one literal or conjunction/disjunction of two distinct literals; commutative operands canonical",
    "complete_finite_quotient":"enumerate all literal ASTs; independently evaluate every world; quotient exact finite literals; compose every unordered pair of distinct literal behaviors with and/or; same behavior pair is idempotent and already covered",
    "no_recursive_sets_or_boolean_programs":true,"max_nodes":MAX_AST_NODES,"max_depth":MAX_AST_DEPTH,
    "literal_ast_order":"typed structural canonicalization; minimum nodes then canonical JSON lexical representative",
    "behavior_scope":DOMAIN,"unbounded_equivalence_claimed":false
})}
fn build_catalog()->Res<Catalog>{
    let p=pool()?;let mut by_signature=BTreeMap::<[u8;4],Vec<usize>>::new();
    for (i,e) in p.iter().enumerate(){by_signature.entry(e.world.signature()?).or_default().push(i);}
    let groups=by_signature.values().cloned().collect::<Vec<_>>();
    let signature_first=by_signature.iter().map(|(k,v)|(*k,v[0])).collect::<BTreeMap<_,_>>();
    if groups.len()!=SIGNATURES{return Err("frozen membership-signature inventory mismatch".into())}
    let masks=p.iter().map(|e|e.world.masks()).collect::<Res<Vec<_>>>()?;
    let literals=literals();if literals.len()!=900||literals.iter().collect::<BTreeSet<_>>().len()!=900{return Err("literal grammar inventory mismatch".into())}
    let mut lit_classes=BTreeMap::<Bits,LiteralClass>::new();let mut programs=BTreeMap::<Bits,Accumulator>::new();
    let mut literal_steps=0u64;let mut symmetry_checks=0u64;
    for l in &literals{
        if !l.valid(){return Err("generated ill-typed literal".into())}
        let mut b=Bits::empty();let mut check=Bits::empty();
        for (i,e) in p.iter().enumerate(){
            literal_steps=literal_steps.checked_add(2*l.nodes() as u64).ok_or("literal work overflow")?;
            if literal_steps>MAX_LITERAL_NODE_STEPS{return Err("complete literal catalog exceeds independent evaluation budget".into())}
            b.set(i,literal_mask(l,masks[i]));check.set(i,literal_direct(l,&e.world));
        }
        if b!=check{return Err("independent literal evaluation mismatch".into())}
        for g in &groups{
            for i in g{
                symmetry_checks+=1;
                if b.get(*i)!=b.get(g[0])||check.get(*i)!=check.get(g[0]){
                    return Err("membership-signature invariance not independently established".into())
                }
            }
        }
        let order=canonical_order(l)?;let member=sha(l)?;
        if let Some(old)=lit_classes.get_mut(&b){
            if old.checker_bits!=check{return Err("independent literal equivalence mismatch".into())}
            if (l.nodes(),&order)<(old.representative.nodes(),&old.order){old.representative=l.clone();old.order=order;}
            old.members.push(member);
        }else{lit_classes.insert(b,LiteralClass{representative:l.clone(),order,checker_bits:check,members:vec![member]});}
        add_program(&mut programs,b,check,Program::Literal{literal:l.clone()})?;
    }
    if lit_classes.len()!=182||literal_steps!=4_847_040{return Err("literal finite equivalence/work inventory mismatch".into())}
    let classes=lit_classes.into_iter().collect::<Vec<_>>();
    let mut literal_receipts=Vec::new();
    for (b,c) in &classes{
        let mut members=c.members.clone();members.sort();
        literal_receipts.push(json!({"finite_behavior":b.hex(),"representative":c.representative,
            "literal_members":members.len(),"literal_members_sha256":sha(&members)?}));
    }
    // Completeness argument: all literal syntax forms evaluated. Every
    // same-domain equivalent literal is substitutable in pure AND/OR. Thus
    // every distinct pair of behavior representatives covers every possible
    // pair behavior; identical-class pairs are idempotent and already present.
    let mut composites=0usize;let mut generated=literals.len();
    let mut boolean_checks=0u64;let mut word_ops=0u64;
    for (i,(a,x)) in classes.iter().enumerate(){
        for (b,y) in classes.iter().skip(i+1){
            let (left,right)=if x.representative<y.representative{(x.representative.clone(),y.representative.clone())}
                else{(y.representative.clone(),x.representative.clone())};
            for and in [true,false]{
                composites+=1;generated+=1;word_ops+=WORDS as u64;
                if generated>MAX_GENERATED_ASTS||word_ops>MAX_COMPOSITION_WORDS{return Err("complete composition catalog exceeds generation budget".into())}
                let behavior=a.pair(*b,and);
                // Independent truth-table composition over separately direct
                // evaluated literal vectors. Never use learner's bitwise pair.
                let mut check=Bits::empty();
                for j in 0..WORLDS{
                    boolean_checks+=1;
                    if boolean_checks>MAX_COMPOSITION_CHECKS{return Err("complete composition catalog exceeds independent check budget".into())}
                    let (u,v)=(x.checker_bits.get(j),y.checker_bits.get(j));
                    check.set(j,if and{u&&v}else{u||v});
                }
                let p=if and{Program::And{left:left.clone(),right:right.clone()}}else{Program::Or{left:left.clone(),right:right.clone()}};
                add_program(&mut programs,behavior,check,p)?;
            }
        }
    }
    if composites!=32_942||generated!=33_842||programs.len()!=17_496||boolean_checks!=11_200_280{
        return Err("complete finite composition inventory mismatch".into())
    }
    let mut candidates=Vec::new();let mut by_id=BTreeMap::new();let mut catalog_receipts=Vec::new();
    let mut max_nodes=0;let mut max_depth=0;
    for (behavior,mut a) in programs{
        a.members.sort();
        if a.members.windows(2).any(|p|p[0]==p[1]){return Err("duplicate generated AST member digest".into())}
        let finite_hash=sha(&behavior.hex())?;let id=format!("b-{finite_hash}");
        let d=CandidateDescription{behavior_id:id.clone(),representative_ast_sha256:sha(&a.representative)?,
            nodes:a.representative.nodes(),depth:a.representative.depth(),composite:a.representative.composite(),
            representative_ast:a.representative,generated_equivalent_representative_forms:a.members.len(),
            equivalent_generated_forms_sha256:sha(&a.members)?,finite_behavior_sha256:finite_hash};
        max_nodes=max_nodes.max(d.nodes);max_depth=max_depth.max(d.depth);
        if by_id.insert(id,candidates.len()).is_some(){return Err("finite behavior ID digest collision".into())}
        catalog_receipts.push(json!({"candidate":d,"finite_behavior":behavior.hex()}));
        candidates.push(Candidate{description:d,behavior,checker_behavior:a.checker_bits});
    }
    let catalog_sha256=sha(&catalog_receipts)?;
    let summary=json!({
        "schema":"idea-a9j-procedural-catalog-v1","grammar":grammar_contract(),
        "grammar_sha256":sha(&grammar_contract())?,"experiment_pool_sha256":sha(&p)?,
        "experiment_world_count":p.len(),"membership_signature_count":groups.len(),
        "set_ast_count":15,"nat_ast_count":18,"atom_count":450,"literal_ast_count":literals.len(),
        "literal_behavior_classes":classes.len(),"literal_equivalence_receipt_sha256":sha(&literal_receipts)?,
        "representative_compositions":composites,"generated_ast_count":generated,
        "finite_behavior_classes":candidates.len(),"catalog_sha256":catalog_sha256,
        "max_representative_nodes":max_nodes,"max_representative_depth":max_depth,
        "work":{"independent_and_learner_literal_node_steps":literal_steps,"literal_signature_checks":symmetry_checks,
            "independent_composition_boolean_checks":boolean_checks,"learner_composition_word_operations":word_ops},
        "limits":{"max_generated_asts":MAX_GENERATED_ASTS,"max_literal_node_steps":MAX_LITERAL_NODE_STEPS,
            "max_composition_boolean_checks":MAX_COMPOSITION_CHECKS,"max_composition_word_operations":MAX_COMPOSITION_WORDS,
            "max_selection_probes_per_inquiry":MAX_SELECTION_PROBES,"max_observations_per_inquiry":MAX_EVENTS},
        "complete_finite_behavior_catalog":true,"all_literal_syntax_forms_enumerated":true,
        "all_literal_behavior_pairs_composed":true,"unquotiented_pair_syntax_forms_not_enumerated":true,
        "independent_finite_behavior_checker_passed":true,
        "human_semantics_acquired":false,"raw_english_mapping_acquired":false,
        "unbounded_equivalence_claimed":false,"world_commitment":false
    });
    Ok(Catalog{pool:p,groups,signature_first,candidates,by_id,summary,catalog_sha256})
}
static CATALOG:OnceLock<Result<Catalog,String>>=OnceLock::new();
fn catalog()->Res<&'static Catalog>{
    CATALOG.get_or_init(||build_catalog().map_err(|e|e.to_string())).as_ref().map_err(|e|e.clone().into())
}

// The authored simulator executes opaque operational controllers. It never
// gives the learner an AST or behavior ID. The profile is provenance checked
// against a separate imperative count-based observation function; the version
// space below uses only world + Boolean/unknown observations.
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum SimulatorProfile{
    AllPass,AnyPass,NoOverlap,HasFailedMember,AllNonempty,ExactlyOnePass,
    MixedRequired,TwoPassAndFailure,BothOverlapAndExternalScope,OneOrNoFailure,
}
fn simulator(profile:SimulatorProfile,w:&World)->bool{
    let mut passed=0usize;let mut failed=0usize;let mut external=0usize;
    for member in &w.restrictor{
        if w.scope.contains(member){passed+=1}else{failed+=1}
    }
    for item in &w.scope{if !w.restrictor.contains(item){external+=1}}
    match profile{
        SimulatorProfile::AllPass=>failed==0,
        SimulatorProfile::AnyPass=>passed>0,
        SimulatorProfile::NoOverlap=>passed==0,
        SimulatorProfile::HasFailedMember=>failed>0,
        SimulatorProfile::AllNonempty=>failed==0&&passed>0,
        SimulatorProfile::ExactlyOnePass=>passed==1,
        SimulatorProfile::MixedRequired=>passed>0&&failed>0,
        SimulatorProfile::TwoPassAndFailure=>passed>=2&&failed>0,
        SimulatorProfile::BothOverlapAndExternalScope=>passed>0&&external>0,
        SimulatorProfile::OneOrNoFailure=>passed==1||failed==0,
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Source{
    CallerAttested{measurement_id:String,complete_world_attested:bool},
    ControlledSimulator{measurement_id:String,complete_world_attested:bool,profile:SimulatorProfile},
}
impl Source{
    fn measurement_id(&self)->&str{match self{
        Self::CallerAttested{measurement_id,..}|Self::ControlledSimulator{measurement_id,..}=>measurement_id
    }}
    fn kind(&self)->&'static str{match self{
        Self::CallerAttested{..}=>"caller_attested",Self::ControlledSimulator{..}=>"controlled_simulator"
    }}
    fn verify(&self,w:&World,truth:Option<bool>)->Res<()>{
        strict_id(self.measurement_id())?;
        if !w.in_domain(){return Err("observation requires complete membership in frozen size-1..4 domain".into())}
        match self{
            Self::CallerAttested{complete_world_attested,..}=>{
                if !complete_world_attested{return Err("caller must explicitly attest complete membership".into())}
            },
            Self::ControlledSimulator{complete_world_attested,profile,..}=>{
                if *complete_world_attested{super::a10_work::truth(1)?;}
                if !complete_world_attested||truth!=Some(simulator(*profile,w)){
                    return Err("controlled simulator measurement does not replay".into())
                }
            }
        }Ok(())
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Spec{
    schema:String,
    operator_symbol:String,
    closed_grammar_domain_attested:bool,
    operational_domain:String,
    grammar_version:String,
}
impl Spec{
    fn validate(&self)->Res<()>{
        strict_id(&self.operator_symbol)?;
        if self.schema!=SCHEMA||self.operational_domain!=DOMAIN||self.grammar_version!=GRAMMAR||!self.closed_grammar_domain_attested{
            return Err("explicit closed frozen grammar and finite operational domain attestation required".into())
        }Ok(())
    }
}
fn root_key(id:&str)->String{format!("procedural-acquisition:{id}")}
fn obs_key(id:&str,i:usize)->String{format!("{}:obs:{i:08}",root_key(id))}
fn policy_key(id:&str,i:usize)->String{format!("{}:policy:{i:08}",root_key(id))}
fn root_record(spec:&Spec,c:&Catalog)->Res<super::Record>{
    spec.validate()?;
    Ok(rec("IdeaProceduralAcquisitionInquiry",json!({
        "schema":SCHEMA,"spec":spec,"catalog":c.summary,
        "source_assumption":"caller attests operational behavior is within complete frozen finite grammar-domain; no human meaning or unbounded equivalence",
        "activation_requires":["unique_finite_behavior_class","both_truth_outcomes","confirmed_empty_restrictor","at_least_two_distinct_confirmed_worlds","no_unresolved_same_world_conflict","independent_direct_AST_behavior_replay"],
        "human_semantics_acquired":false,"raw_english_mapping_acquired":false,"world_commitment":false
    }),&[]))
}

#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum SelectionKind{Distinguish,ConfirmEmptyRestrictor,ConfirmBothOutcomes,ConfirmDistinctWorlds}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Selection{
    kind:SelectionKind,experiment:Experiment,
    predicted_true_count:usize,predicted_false_count:usize,
    true_witness_behavior_id:Option<String>,false_witness_behavior_id:Option<String>,
    guaranteed_elimination:usize,guarantee_condition:String,
    partition_probes:u64,cumulative_partition_probes_after:u64,
    surviving_catalog_indices_sha256:String,active_evidence_sha256:String,
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Mode{Active,Challenge}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Entry{
    key:String,mode:Mode,request:Value,request_sha256:String,
    previous_history_sha256:String,world:World,world_sha256:String,
    truth:Option<bool>,source:Source,supersedes:Option<String>,
    selection:Option<Selection>,
}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Feedback{experiment_id:String,truth:Option<bool>,source:Source}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct Challenge{world:Value,truth:Option<bool>,source:Source,supersedes:Option<String>}
#[derive(Clone,Debug,Default)]
struct Bucket{positive:Vec<String>,negative:Vec<String>,unknown:Vec<String>}
impl Bucket{
    fn contradictory(&self)->bool{!self.positive.is_empty()&&!self.negative.is_empty()}
    fn confirmed(&self)->Option<bool>{
        if self.contradictory()||!self.unknown.is_empty(){None}
        else if !self.positive.is_empty(){Some(true)}else if !self.negative.is_empty(){Some(false)}else{None}
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct SupportSummary{
    confirmed_worlds:usize,confirmed_true_worlds:usize,confirmed_false_worlds:usize,
    confirmed_empty_restrictor_worlds:usize,unknown_worlds:usize,contradictory_worlds:usize,
}
impl SupportSummary{
    fn sufficient(&self)->bool{
        self.confirmed_worlds>=2&&self.confirmed_true_worlds>0&&self.confirmed_false_worlds>0&&
            self.confirmed_empty_restrictor_worlds>0&&self.contradictory_worlds==0
    }
}
#[derive(Clone,Debug)]
struct Analysis{
    buckets:BTreeMap<World,Bucket>,
    survivors:Vec<usize>,
    support:SupportSummary,
    active_evidence_sha256:String,
    filter_probes:u64,
}
impl Analysis{
    fn eligible(&self)->bool{self.survivors.len()==1&&self.support.sufficient()}
}
fn active_entries(entries:&[Entry])->Vec<&Entry>{
    let superseded:BTreeSet<_>=entries.iter().filter_map(|x|x.supersedes.as_deref()).collect();
    entries.iter().filter(|x|!superseded.contains(x.key.as_str())).collect()
}
fn prior_partition_probes(entries:&[Entry])->Res<u64>{
    entries.iter().filter_map(|e|e.selection.as_ref()).try_fold(0u64,|sum,s|{
        sum.checked_add(s.partition_probes).ok_or_else(||"partition work overflow".into())
    })
}
fn analyze(c:&Catalog,entries:&[Entry],independent:bool)->Res<Analysis>{
    let active=active_entries(entries);let mut buckets=BTreeMap::<World,Bucket>::new();
    for x in &active{
        let b=buckets.entry(x.world.clone()).or_default();
        match x.truth{Some(true)=>b.positive.push(x.key.clone()),Some(false)=>b.negative.push(x.key.clone()),None=>b.unknown.push(x.key.clone())}
    }
    let mut support=SupportSummary{confirmed_worlds:0,confirmed_true_worlds:0,confirmed_false_worlds:0,
        confirmed_empty_restrictor_worlds:0,unknown_worlds:0,contradictory_worlds:0};
    let mut constraints=Vec::new();
    for (w,b) in &buckets{
        if b.contradictory(){support.contradictory_worlds+=1}
        if !b.unknown.is_empty(){support.unknown_worlds+=1}
        if let Some(t)=b.confirmed(){
            support.confirmed_worlds+=1;if t{support.confirmed_true_worlds+=1}else{support.confirmed_false_worlds+=1}
            if w.restrictor.is_empty(){support.confirmed_empty_restrictor_worlds+=1}
            constraints.push((c.world_index(w)?,t))
        }
    }
    let mut survivors=Vec::new();let mut filter_probes=0u64;
    // Both independently calculated truth tables are retained in the immutable
    // catalog. Replay constraints against each, not against candidate names.
    // Confirmed worlds may share a symmetry signature; disagreeing labels then
    // exhaust this invariant grammar rather than being mistaken for agreement.
    for (i,p) in c.candidates.iter().enumerate(){
        let b=if independent{p.checker_behavior}else{p.behavior};
        let mut ok=true;
        for (index,t) in &constraints{
            filter_probes+=1;if filter_probes>MAX_FILTER_PROBES{return Err("complete version-space filter exceeds budget".into())}
            if b.get(*index)!=*t{ok=false;break}
        }
        if ok{survivors.push(i)}
    }
    Ok(Analysis{buckets,survivors,support,active_evidence_sha256:sha(&active)?,filter_probes})
}
fn checked_analysis(c:&Catalog,entries:&[Entry])->Res<Analysis>{
    let a=analyze(c,entries,false)?;let b=analyze(c,entries,true)?;
    if a.survivors!=b.survivors||a.support!=b.support||a.active_evidence_sha256!=b.active_evidence_sha256||
        a.filter_probes!=b.filter_probes{return Err("independent version-space filter disagreement".into())}Ok(a)
}
fn available_signature_representatives(c:&Catalog,a:&Analysis)->Vec<usize>{
    // Every literal symmetry group was independently exhaustively checked;
    // Boolean composition preserves that equivalence. Within a group choose
    // first available exact authored world, then sort by original pool order.
    // This has the same deterministic split/tie-break as scanning all 340.
    let mut r=c.groups.iter().filter_map(|g|g.iter().copied().find(|i|!a.buckets.contains_key(&c.pool[*i].world))).collect::<Vec<_>>();
    r.sort();r
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct NextDecision{status:&'static str,selection:Option<Selection>,required_partition_probes:u64,remaining_partition_probes:u64}
fn choose(c:&Catalog,entries:&[Entry],independent:bool)->Res<NextDecision>{
    let a=analyze(c,entries,independent)?;let spent=prior_partition_probes(entries)?;
    if spent>MAX_SELECTION_PROBES{return Err("stored partition budget exceeded".into())}
    let remaining=MAX_SELECTION_PROBES-spent;
    let no=|status,needed|NextDecision{status,selection:None,required_partition_probes:needed,remaining_partition_probes:remaining};
    if a.support.contradictory_worlds>0{return Ok(no("abstain_conflicting_measurements",0))}
    if a.survivors.is_empty(){return Ok(no("abstain_no_surviving_behavior",0))}
    if a.eligible(){return Ok(no("ready_for_activation",0))}
    if entries.len()>=MAX_EVENTS{return Ok(no("resource_limit_observation_budget",0))}
    let kind=if a.survivors.len()>1{SelectionKind::Distinguish}
        else if a.support.confirmed_empty_restrictor_worlds==0{SelectionKind::ConfirmEmptyRestrictor}
        else if a.support.confirmed_true_worlds==0||a.support.confirmed_false_worlds==0{SelectionKind::ConfirmBothOutcomes}
        else{SelectionKind::ConfirmDistinctWorlds};
    let avail=available_signature_representatives(c,&a);
    if avail.is_empty(){return Ok(no("no_distinguishing_or_confirmation_experiment",0))}
    let needed=(avail.len() as u64).checked_mul(a.survivors.len() as u64).ok_or("partition probe overflow")?;
    // Never choose from a truncated experiment scan. Full declared symmetry
    // coverage is required; any remaining-budget failure is explicit.
    if needed>remaining{return Ok(no("resource_limit_complete_partition_budget",needed))}
    let mut counts=vec![0usize;avail.len()];
    let mut yes=vec![None;avail.len()];let mut false_witness=vec![None;avail.len()];
    if !independent{
        for (j,pool_i) in avail.iter().enumerate(){
            for i in &a.survivors{
                if c.candidates[*i].behavior.get(*pool_i){counts[j]+=1;if yes[j].is_none(){yes[j]=Some(*i)}}
                else if false_witness[j].is_none(){false_witness[j]=Some(*i)}
            }
        }
    }else{
        // Independent transposed count over the direct-checked behavior
        // vectors. Recompute the same complete partition and first witnesses.
        for i in &a.survivors{
            let b=c.candidates[*i].checker_behavior;
            for (j,pool_i) in avail.iter().enumerate(){
                if b.get(*pool_i){counts[j]+=1;if yes[j].is_none(){yes[j]=Some(*i)}}
                else if false_witness[j].is_none(){false_witness[j]=Some(*i)}
            }
        }
    }
    let mut best:Option<(usize,usize)>=None;
    for (j,pool_i) in avail.iter().enumerate(){
        let g=counts[j].min(a.survivors.len()-counts[j]);
        let useful=match kind{
            SelectionKind::Distinguish=>g>0,
            SelectionKind::ConfirmEmptyRestrictor=>c.pool[*pool_i].world.restrictor.is_empty(),
            SelectionKind::ConfirmBothOutcomes=>(a.support.confirmed_true_worlds==0&&counts[j]>0)||
                (a.support.confirmed_false_worlds==0&&counts[j]<a.survivors.len()),
            SelectionKind::ConfirmDistinctWorlds=>true,
        };
        if useful&&best.is_none_or(|(_,old)|g>old){best=Some((j,g));}
    }
    let Some((j,g))=best else{return Ok(no("no_distinguishing_or_confirmation_experiment",needed))};
    let e=c.pool[avail[j]].clone();
    // Concrete counterexample witnesses: independently execute at least the
    // two representative programs on the distinguishing world itself.
    for (witness,truth) in [(yes[j],true),(false_witness[j],false)]{
        if let Some(i)=witness{
            let p=&c.candidates[i].description.representative_ast;
            super::a10_work::truth(2)?;
            if program_direct(p,&e.world)!=truth||program_mask(p,e.world.masks()?)!=truth{
                return Err("active counterexample witness execution mismatch".into())
            }
        }
    }
    let s=Selection{kind,experiment:e,predicted_true_count:counts[j],
        predicted_false_count:a.survivors.len()-counts[j],
        true_witness_behavior_id:yes[j].map(|i|c.candidates[i].description.behavior_id.clone()),
        false_witness_behavior_id:false_witness[j].map(|i|c.candidates[i].description.behavior_id.clone()),
        guaranteed_elimination:g,guarantee_condition:"resolved_boolean_feedback_only".into(),
        partition_probes:needed,cumulative_partition_probes_after:spent+needed,
        surviving_catalog_indices_sha256:sha(&a.survivors)?,active_evidence_sha256:a.active_evidence_sha256};
    Ok(NextDecision{status:"ask",selection:Some(s),required_partition_probes:needed,remaining_partition_probes:remaining})
}
fn checked_selection(c:&Catalog,entries:&[Entry])->Res<NextDecision>{
    let a=choose(c,entries,false)?;let b=choose(c,entries,true)?;
    if a!=b{return Err("independent complete partition selection mismatch".into())}Ok(a)
}
fn construct_entry(id:&str,c:&Catalog,entries:&[Entry],mode:Mode,request:Value)->Res<Entry>{
    if entries.len()>=MAX_EVENTS{return Err("procedural observation budget".into())}
    if request.get("truth").is_none(){return Err("explicit true, false or null truth required".into())}
    let (world,truth,source,supersedes,selection)=match mode{
        Mode::Active=>{
            let x:Feedback=serde_json::from_value(request.clone())?;strict_id(&x.experiment_id)?;
            let next=checked_selection(c,entries)?;
            let chosen=next.selection.ok_or_else(||format!("no complete current experiment: {}",next.status))?;
            if x.experiment_id!=chosen.experiment.id{return Err("feedback does not match current complete experiment".into())}
            (chosen.experiment.world.clone(),x.truth,x.source,None,Some(chosen))
        },
        Mode::Challenge=>{
            let x:Challenge=serde_json::from_value(request.clone())?;
            let world=World::decode(&x.world)?;
            if let Some(key)=x.supersedes.as_ref(){
                let prior=active_entries(entries).into_iter().find(|e|e.key==*key).ok_or("supersession must reference an active earlier observation in this inquiry")?;
                if prior.world!=world{return Err("correction must retain exact canonical membership world".into())}
            }
            (world,x.truth,x.source,x.supersedes,None)
        }
    };
    source.verify(&world,truth)?;
    if entries.iter().any(|e|e.source.measurement_id()==source.measurement_id()){
        return Err("measurement identifier previously used; correction requires new evidence".into())
    }
    Ok(Entry{key:obs_key(id,entries.len()),mode,request_sha256:sha(&request)?,request,
        previous_history_sha256:sha(&entries)?,world_sha256:sha(&world)?,world,truth,source,supersedes,selection})
}
fn observation_record(id:&str,i:usize,e:&Entry)->Res<super::Record>{
    let root=root_key(id);let previous=(i>0).then(||obs_key(id,i-1));
    let mut links=vec![("IN_PROCEDURAL_INQUIRY",root.as_str())];
    if let Some(p)=previous.as_ref(){links.push(("PREVIOUS_OBSERVATION",p))}
    if let Some(p)=e.supersedes.as_ref(){links.push(("SUPERSEDES_MEASUREMENT",p))}
    Ok(rec("IdeaProceduralAcquisitionObservation",serde_json::to_value(e)?,&links))
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct FiniteProgramProof{
    worlds_checked:usize,
    direct_and_learner_ast_node_steps:u64,
    finite_behavior_sha256:String,
    representative_ast_sha256:String,
    complete_frozen_domain_equivalence:bool,
    unbounded_equivalence_claimed:bool,
}
fn verify_candidate(c:&Catalog,i:usize)->Res<FiniteProgramProof>{
    // Catalog is immutable source-level verified grammar. Complete exact AST
    // and pool content key, not hash identity alone.
    let candidate=c.candidates.get(i).ok_or("invalid catalog index")?;
    super::a10_work::memo_res("a9j-representative-proof-v1",&(i,&candidate.description,&c.pool),||verify_candidate_uncached(c,i))
}
fn verify_candidate_uncached(c:&Catalog,i:usize)->Res<FiniteProgramProof>{
    let candidate=c.candidates.get(i).ok_or("invalid catalog index")?;
    let d=&candidate.description;let p=&d.representative_ast;
    if !p.valid()||sha(p)?!=d.representative_ast_sha256{return Err("invalid representative AST receipt".into())}
    let mut b=Bits::empty();let mut check=Bits::empty();let mut steps=0u64;
    for (j,e) in c.pool.iter().enumerate(){
        super::a10_work::truth(2)?;
        steps+=2*p.nodes() as u64;
        b.set(j,program_mask(p,e.world.masks()?));check.set(j,program_direct(p,&e.world));
    }
    if b!=candidate.behavior||check!=candidate.checker_behavior||b!=check||sha(&b.hex())?!=d.finite_behavior_sha256{
        return Err("direct representative AST finite behavior replay mismatch".into())
    }
    Ok(FiniteProgramProof{worlds_checked:c.pool.len(),direct_and_learner_ast_node_steps:steps,
        finite_behavior_sha256:d.finite_behavior_sha256.clone(),representative_ast_sha256:d.representative_ast_sha256.clone(),
        complete_frozen_domain_equivalence:true,unbounded_equivalence_claimed:false})
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Policy{
    version:usize,through_events:usize,catalog_sha256:String,history_sha256:String,active_evidence_sha256:String,
    candidate:CandidateDescription,finite_program_proof:FiniteProgramProof,support:SupportSummary,
    cumulative_partition_probes:u64,
    independent_acquisition_replay:bool,human_semantics_acquired:bool,raw_english_mapping_acquired:bool,world_commitment:bool,
}
fn build_policy(c:&Catalog,entries:&[Entry],version:usize)->Res<Policy>{
    let a=checked_analysis(c,entries)?;
    if !a.eligible(){return Err("unique finite behavior and complete contrast support required for activation".into())}
    let i=*a.survivors.first().ok_or("missing unique catalog behavior")?;
    let probes=prior_partition_probes(entries)?;
    if probes>MAX_SELECTION_PROBES{return Err("activation partition budget mismatch".into())}
    Ok(Policy{version,through_events:entries.len(),catalog_sha256:c.catalog_sha256.clone(),
        history_sha256:sha(&entries)?,active_evidence_sha256:a.active_evidence_sha256,
        candidate:c.candidates[i].description.clone(),finite_program_proof:verify_candidate(c,i)?,support:a.support,
        cumulative_partition_probes:probes,independent_acquisition_replay:true,human_semantics_acquired:false,
        raw_english_mapping_acquired:false,world_commitment:false})
}
fn policy_record(id:&str,p:&Policy)->Res<super::Record>{
    let root=root_key(id);let prior=(p.version>0).then(||policy_key(id,p.version-1));
    let last=p.through_events.checked_sub(1).map(|n|obs_key(id,n)).ok_or("activation without observation")?;
    let mut links=vec![("ACQUIRED_FROM_INQUIRY",root.as_str()),("LAST_ACTIVATION_OBSERVATION",last.as_str())];
    if let Some(p)=prior.as_ref(){links.push(("REPLACES_POLICY",p))}
    Ok(rec("IdeaProceduralAcquisitionPolicy",serde_json::to_value(p)?,&links))
}
#[derive(Debug,Clone,Serialize)]
struct Loaded{spec:Spec,entries:Vec<Entry>,policies:Vec<Policy>}
impl Loaded{
    fn current_policy(&self)->Option<&Policy>{self.policies.last().filter(|p|p.through_events==self.entries.len())}
}

impl Store{
    fn procedural_load(&self,id:&str,c:&Catalog)->Res<Loaded>{
        super::a10_work::memo_res("a9j-policy-load-v1",&(id,&c.catalog_sha256),||{let k=root_key(id);let p=format!("{k}:");super::a10_work::historical(std::iter::once(k.clone()).chain(self.book.range(p.clone()..).take_while(|(x,_)|x.starts_with(&p)).map(|(x,_)|x.clone())))?;self.procedural_load_uncached(id,c)})
    }
    fn procedural_load_uncached(&self,id:&str,c:&Catalog)->Res<Loaded>{
        strict_id(id)?;let key=root_key(id);
        let r=self.book.get(&key).ok_or("unknown procedural inquiry")?;
        let spec:Spec=serde_json::from_value(r.value["spec"].clone())?;
        if *r!=root_record(&spec,c)?{return Err("procedural inquiry grammar/catalog provenance mismatch".into())}
        let obs_prefix=format!("{key}:obs:");let policy_prefix=format!("{key}:policy:");
        let mut entries=Vec::new();
        for (i,(k,r)) in self.book.range(obs_prefix.clone()..).take_while(|(k,_)|k.starts_with(&obs_prefix)).enumerate(){
            let e:Entry=serde_json::from_value(r.value.clone())?;
            if k!=&obs_key(id,i)||e!=construct_entry(id,c,&entries,e.mode,e.request.clone())?||
                *r!=observation_record(id,i,&e)?{return Err("procedural observation/selection provenance replay mismatch".into())}
            entries.push(e);
        }
        let mut policies:Vec<Policy>=Vec::new();
        for (i,(k,r)) in self.book.range(policy_prefix.clone()..).take_while(|(k,_)|k.starts_with(&policy_prefix)).enumerate(){
            let p:Policy=serde_json::from_value(r.value.clone())?;
            if k!=&policy_key(id,i)||p.version!=i||p.through_events>entries.len()||
                policies.last().is_some_and(|x|x.through_events>=p.through_events)||
                p!=build_policy(c,&entries[..p.through_events],i)?||*r!=policy_record(id,&p)?{
                return Err("procedural activation policy replay mismatch".into())
            }
            policies.push(p);
        }
        let prefix=format!("{key}:");
        if self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).map(|(k,_)|k).any(|k|!k.starts_with(&obs_prefix)&&!k.starts_with(&policy_prefix)){
            return Err("unexpected record in procedural namespace".into())
        }
        checked_analysis(c,&entries)?;
        Ok(Loaded{spec,entries,policies})
    }
    pub fn procedural_catalog_summary(&self)->Res<Value>{Ok(catalog()?.summary.clone())}
    pub fn procedural_start(&mut self,id:&str,spec:Value)->Res<Value>{
        strict_id(id)?;let c=catalog()?;let spec:Spec=serde_json::from_value(spec)?;
        self.append(Book::from([(root_key(id),root_record(&spec,c)?)]))?;
        self.procedural_status(id)
    }
    pub fn procedural_status(&self,id:&str)->Res<Value>{
        let c=catalog()?;let l=self.procedural_load(id,c)?;let a=checked_analysis(c,&l.entries)?;
        let spent=prior_partition_probes(&l.entries)?;
        let needed=available_signature_representatives(c,&a).len() as u64*a.survivors.len() as u64;
        let state=if a.support.contradictory_worlds>0{"contradictory_evidence"}
            else if a.survivors.is_empty(){"no_surviving_behavior"}
            else if l.current_policy().is_some(){"active"}
            else if !l.policies.is_empty(){"challenged"}
            else if a.eligible(){"eligible"}
            else if l.entries.len()>=MAX_EVENTS{"resource_limit_observation_budget"}
            else if needed>MAX_SELECTION_PROBES.saturating_sub(spent){"resource_limit_complete_partition_budget"}
            else{"inquiry"};
        let unresolved=a.buckets.iter().filter_map(|(w,b)|(!b.unknown.is_empty()||b.contradictory()).then_some(json!({
            "world":w,"positive_measurements":b.positive,"negative_measurements":b.negative,
            "unknown_measurements":b.unknown,"truth":null,"same_world_conflict":b.contradictory()
        }))).collect::<Vec<_>>();
        let unique=if a.survivors.len()==1{Some(&c.candidates[a.survivors[0]].description)}else{None};
        Ok(json!({"schema":"idea-a9j-procedural-status-v1","status":state,"id":id,"operator_symbol":l.spec.operator_symbol,
            "catalog_sha256":c.catalog_sha256,"complete_initial_finite_behaviors":c.candidates.len(),
            "event_count":l.entries.len(),"active_measurement_count":active_entries(&l.entries).len(),
            "history_sha256":sha(&l.entries)?,"active_evidence_sha256":a.active_evidence_sha256,
            "survivor_count":a.survivors.len(),"surviving_catalog_indices_sha256":sha(&a.survivors)?,
            "surviving_candidate_sample":a.survivors.iter().take(4).map(|i|&c.candidates[*i].description).collect::<Vec<_>>(),
            "candidate_sample_not_selection":true,"unique_candidate":unique,"support":a.support,"eligible_for_activation":a.eligible(),
            "filter_probes_per_complete_replay":a.filter_probes,"cumulative_partition_probes":spent,
            "remaining_partition_probes":MAX_SELECTION_PROBES-spent,
            "next_complete_partition_probes_required_if_not_eligible":if a.eligible(){0}else{needed},
            "active_policy":l.current_policy(),"historical_policy_count":l.policies.len(),
            "latest_historical_policy":l.policies.last(),"unresolved_measurement_worlds":unresolved,
            "independent_acquisition_replay":true,"complete_finite_grammar":true,"human_semantics_acquired":false,
            "raw_english_mapping_acquired":false,"unbounded_equivalence_claimed":false,"world_commitment":false}))
    }
    pub fn procedural_measurement_history(&self,id:&str)->Res<Value>{
        let c=catalog()?;let l=self.procedural_load(id,c)?;let a=checked_analysis(c,&l.entries)?;
        let superseded:BTreeSet<_>=l.entries.iter().filter_map(|e|e.supersedes.as_deref()).collect();
        let measurements=l.entries.iter().map(|e|json!({
            "measurement_id":e.source.measurement_id(),"world":e.world,"truth":e.truth,"source_kind":e.source.kind(),
            "observation_key":e.key,"superseded":superseded.contains(e.key.as_str()),"mode":e.mode,"supersedes":e.supersedes,
            "world_sha256":e.world_sha256,"request_sha256":e.request_sha256
        })).collect::<Vec<_>>();
        Ok(json!({"schema":"idea-a9j-procedural-history-v1","id":id,"operator_symbol":l.spec.operator_symbol,
            "catalog_sha256":c.catalog_sha256,"history_sha256":sha(&l.entries)?,"active_evidence_sha256":a.active_evidence_sha256,
            "measurements":measurements,"active_policy":l.current_policy(),"historical_policy_count":l.policies.len(),
            "independent_acquisition_replay":true,"human_semantics_acquired":false,"world_commitment":false}))
    }
    pub fn procedural_next(&self,id:&str)->Res<Value>{
        let c=catalog()?;let l=self.procedural_load(id,c)?;let a=checked_analysis(c,&l.entries)?;
        let next=checked_selection(c,&l.entries)?;
        let state=if next.status=="ready_for_activation"&&l.current_policy().is_some(){"active"}else{next.status};
        let true_candidate=match next.selection.as_ref().and_then(|s|s.true_witness_behavior_id.as_deref()){
            Some(id)=>Some(&c.candidates[c.index(id)?].description),None=>None};
        let false_candidate=match next.selection.as_ref().and_then(|s|s.false_witness_behavior_id.as_deref()){
            Some(id)=>Some(&c.candidates[c.index(id)?].description),None=>None};
        Ok(json!({"status":state,"selection":next.selection,"survivor_count":a.survivors.len(),"support":a.support,
            "true_witness_candidate":true_candidate,"false_witness_candidate":false_candidate,
            "required_complete_partition_probes":next.required_partition_probes,
            "remaining_partition_probes":next.remaining_partition_probes,
            "independent_selection_replay":true,"complete_finite_behavior_catalog":true,
            "human_semantics_acquired":false,"world_commitment":false}))
    }
    fn procedural_append_observation(&mut self,id:&str,mode:Mode,request:Value)->Res<Value>{
        let c=catalog()?;let l=self.procedural_load(id,c)?;
        let e=construct_entry(id,c,&l.entries,mode,request)?;let i=l.entries.len();
        self.append(Book::from([(e.key.clone(),observation_record(id,i,&e)?)]))?;
        self.procedural_status(id)
    }
    pub fn procedural_observe(&mut self,id:&str,feedback:Value)->Res<Value>{
        self.procedural_append_observation(id,Mode::Active,feedback)
    }
    pub fn procedural_challenge(&mut self,id:&str,feedback:Value)->Res<Value>{
        // A new event stales the exact previous activation even if the
        // surviving family happens to be unchanged. Corrections append links
        // to the old evidence and never overwrite its historical truth.
        self.procedural_append_observation(id,Mode::Challenge,feedback)
    }
    pub fn procedural_activate(&mut self,id:&str)->Res<Value>{
        let c=catalog()?;let l=self.procedural_load(id,c)?;
        if l.current_policy().is_some(){return self.procedural_status(id)}
        let p=build_policy(c,&l.entries,l.policies.len())?;
        self.append(Book::from([(policy_key(id,p.version),policy_record(id,&p)?)]))?;
        self.procedural_status(id)
    }
    pub fn procedural_simulate(&mut self,id:&str,spec:Value,profile:&str)->Res<Value>{
        let profile:SimulatorProfile=serde_json::from_value(json!(profile))?;
        self.procedural_start(id,spec)?;
        let c=catalog()?;let l=self.procedural_load(id,c)?;
        if !l.entries.is_empty(){return Err("simulator requires a fresh measurement inquiry".into())}
        // Keep only this verified local replay in the loop to avoid repeatedly
        // opening/cold-replaying the same growing prefix. Each actual graph
        // append still passes the identical strict observation constructor,
        // and activation/status below independently replay the persisted data.
        let mut entries=l.entries;
        loop{
            let next=checked_selection(c,&entries)?;
            let Some(s)=next.selection else{break};
            let truth=simulator(profile,&s.experiment.world);
            let source=Source::ControlledSimulator{measurement_id:format!("sim-{:08}",entries.len()),
                complete_world_attested:true,profile};
            let e=construct_entry(id,c,&entries,Mode::Active,json!({"experiment_id":s.experiment.id,"truth":truth,"source":source}))?;
            self.append(Book::from([(e.key.clone(),observation_record(id,entries.len(),&e)?)]))?;
            entries.push(e);
        }
        let a=checked_analysis(c,&entries)?;
        let activated=a.eligible();
        let status=if activated{self.procedural_activate(id)?}else{self.procedural_status(id)?};
        Ok(json!({"status":status,"activated":activated,"controlled_simulator_profile":profile,
            "label_origin":"independent authored operational controller; target AST never supplied to learner",
            "new_independent_evaluation":false,"human_semantics_acquired":false,"world_commitment":false}))
    }
    /// A concrete counterexample between two catalog behaviors. Equal
    /// behavior IDs establish finite equivalence only within this frozen pool.
    pub fn procedural_counterexample(&self,left_behavior_id:&str,right_behavior_id:&str)->Res<Value>{
        strict_id(left_behavior_id)?;strict_id(right_behavior_id)?;
        let c=catalog()?;let i=c.index(left_behavior_id)?;let j=c.index(right_behavior_id)?;
        let a=&c.candidates[i];let b=&c.candidates[j];
        let ap=verify_candidate(c,i)?;let bp=verify_candidate(c,j)?;
        if i==j{return Ok(json!({"status":"equivalent_within_frozen_finite_domain","left":a.description,"right":b.description,
            "counterexample":null,"left_finite_proof":ap,"right_finite_proof":bp,
            "catalog_sha256":c.catalog_sha256,"unbounded_equivalence_claimed":false,"world_commitment":false}))}
        let k=(0..WORLDS).find(|k|a.behavior.get(*k)!=b.behavior.get(*k)).ok_or("distinct behavior IDs without counterexample")?;
        let e=&c.pool[k];let left=program_direct(&a.description.representative_ast,&e.world);
        let right=program_direct(&b.description.representative_ast,&e.world);
        if left==right||left!=a.checker_behavior.get(k)||right!=b.checker_behavior.get(k)||
            left!=program_mask(&a.description.representative_ast,e.world.masks()?)||
            right!=program_mask(&b.description.representative_ast,e.world.masks()?){
            return Err("independent concrete counterexample disagreement".into())
        }
        Ok(json!({"status":"finite_counterexample_verified","left":a.description,"right":b.description,
            "counterexample":{"experiment":e,"left_answer":left,"right_answer":right,"independent_AST_check":true},
            "left_finite_proof":ap,"right_finite_proof":bp,"catalog_sha256":c.catalog_sha256,
            "unbounded_equivalence_claimed":false,"world_commitment":false}))
    }
}

fn apply_status(l:&Loaded,a:&Analysis,w:&World)->&'static str{
    if !w.complete_membership{"abstain_incomplete_membership"}
    else if !w.in_domain(){"abstain_outside_verified_finite_domain"}
    else if a.support.contradictory_worlds>0{"abstain_conflicting_measurements"}
    else if a.survivors.is_empty(){"abstain_no_surviving_behavior"}
    else if a.buckets.get(w).is_some_and(|b|!b.unknown.is_empty()){"abstain_unknown_measurement"}
    else if l.policies.is_empty(){"unactivated"}
    else if l.current_policy().is_none(){"challenged"}
    else{"conditional_bounded_operational_prediction"}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Calculation{
    answer:bool,
    catalog_behavior_answer:bool,
    independent_direct_AST_answer:bool,
    membership_signature:[u8;4],
    checked_domain_world_count:usize,
    representative_ast_sha256:String,
}
fn independent_calculation(c:&Catalog,p:&Policy,w:&World)->Res<Calculation>{
    let i=c.index(&p.candidate.behavior_id)?;let candidate=&c.candidates[i];
    if candidate.description!=p.candidate{return Err("policy AST not exact catalog representative".into())}
    let signature=w.signature()?;let world_index=c.world_index(w)?;
    let answer=program_direct(&candidate.description.representative_ast,w);
    let expected=candidate.checker_behavior.get(world_index);
    if answer!=expected{return Err("independent direct AST calculation differs from verified finite-domain behavior".into())}
    Ok(Calculation{answer,catalog_behavior_answer:expected,independent_direct_AST_answer:answer,
        membership_signature:signature,checked_domain_world_count:WORLDS,
        representative_ast_sha256:candidate.description.representative_ast_sha256.clone()})
}
fn receipt(c:&Catalog,l:&Loaded,a:&Analysis,w:&World,request:&Value,id:&str,calculation:Option<Calculation>)->Res<Value>{
    let status=apply_status(l,a,w);
    if (status=="conditional_bounded_operational_prediction")!=calculation.is_some(){return Err("apply receipt state/calculation mismatch".into())}
    let policy=l.current_policy();
    Ok(json!({"schema":"idea-a9j-procedural-apply-v1","status":status,"id":id,"operator_symbol":l.spec.operator_symbol,
        "answer":calculation.as_ref().map(|x|x.answer),"calculation":calculation,
        "request_sha256":sha(request)?,"canonical_world":w,"canonical_world_sha256":sha(w)?,
        "catalog_sha256":c.catalog_sha256,"history_sha256":sha(&l.entries)?,"active_evidence_sha256":a.active_evidence_sha256,
        "policy_version":policy.map(|p|p.version),"candidate":policy.map(|p|&p.candidate),
        "finite_program_proof":policy.map(|p|&p.finite_program_proof),
        "independent_acquisition_replay":true,"independent_operational_calculation_checked":status=="conditional_bounded_operational_prediction",
        "complete_membership_required":true,"verified_domain":DOMAIN,"human_semantics_acquired":false,
        "raw_english_mapping_acquired":false,"unbounded_equivalence_claimed":false,"world_commitment":false,"asserted_world_fact":false}))
}
impl Store{
    pub fn procedural_apply(&self,id:&str,world:Value)->Res<Value>{
        let c=catalog()?;let w=World::decode(&world)?;let l=self.procedural_load(id,c)?;let a=checked_analysis(c,&l.entries)?;
        let calc=if apply_status(&l,&a,&w)=="conditional_bounded_operational_prediction"{
            let p=l.current_policy().ok_or("missing current procedural policy")?;
            let calc=independent_calculation(c,p,&w)?;
            if program_mask(&p.candidate.representative_ast,w.masks()?)!=calc.answer{return Err("learner and independent execution disagree".into())}
            Some(calc)
        }else{None};
        receipt(c,&l,&a,&w,&world,id,calc)
    }
    pub fn procedural_verify(&self,id:&str,request:Value,prior:Value)->Res<Value>{
        let c=catalog()?;let w=World::decode(&request)?;let l=self.procedural_load(id,c)?;let a=checked_analysis(c,&l.entries)?;
        let calc=if apply_status(&l,&a,&w)=="conditional_bounded_operational_prediction"{
            Some(independent_calculation(c,l.current_policy().ok_or("missing current procedural policy")?,&w)?)
        }else{None};
        let expected=receipt(c,&l,&a,&w,&request,id,calc)?;
        if prior!=expected{return Err("procedural receipt, request, catalog, or current activation version mismatch".into())}
        Ok(json!({"status":"verified_exact_current_bounded_operational_receipt","verified":true,
            "prediction_checked":expected["status"]=="conditional_bounded_operational_prediction",
            "answer":expected["answer"],"history_sha256":expected["history_sha256"],"policy_version":expected["policy_version"],
            "catalog_sha256":c.catalog_sha256,"receipt_sha256":sha(&prior)?,
            "human_semantics_acquired":false,"unbounded_equivalence_claimed":false,"world_commitment":false}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use std::{fs,path::PathBuf};
    const PROFILES:[SimulatorProfile;10]=[
        SimulatorProfile::AllPass,SimulatorProfile::AnyPass,SimulatorProfile::NoOverlap,
        SimulatorProfile::HasFailedMember,SimulatorProfile::AllNonempty,SimulatorProfile::ExactlyOnePass,
        SimulatorProfile::MixedRequired,SimulatorProfile::TwoPassAndFailure,
        SimulatorProfile::BothOverlapAndExternalScope,SimulatorProfile::OneOrNoFailure,
    ];
    fn spec(symbol:&str)->Value{json!({"schema":SCHEMA,"operator_symbol":symbol,
        "closed_grammar_domain_attested":true,"operational_domain":DOMAIN,"grammar_version":GRAMMAR})}
    fn caller(id:&str)->Value{json!({"kind":"caller_attested","measurement_id":id,"complete_world_attested":true})}
    fn world()->Value{json!({"universe":["local-d","local-b","local-a","local-c"],
        "restrictor":["local-c","local-b","local-a"],"scope":["local-a","local-b"],"complete_membership":true})}
    fn other_world()->Value{json!({"universe":["local-d","local-b","local-a","local-c"],
        "restrictor":["local-c","local-b","local-a"],"scope":["local-a"],"complete_membership":true})}
    fn active_request(chosen:&Selection,truth:Option<bool>,source:Value)->Value{
        json!({"experiment_id":chosen.experiment.id,"truth":truth,"source":source})
    }
    fn challenge(w:Value,truth:Option<bool>,measurement:&str,supersedes:Option<String>)->Value{
        json!({"world":w,"truth":truth,"source":caller(measurement),"supersedes":supersedes})
    }
    fn learn(c:&Catalog,profile:SimulatorProfile)->Vec<Entry>{
        let mut entries=Vec::new();
        loop{
            let next=checked_selection(c,&entries).unwrap();
            let Some(s)=next.selection else{break};
            let truth=simulator(profile,&s.experiment.world);
            let source=json!({"kind":"controlled_simulator","measurement_id":format!("sim-{:08}",entries.len()),
                "complete_world_attested":true,"profile":profile});
            let prior=checked_analysis(c,&entries).unwrap();
            let e=construct_entry("lab",c,&entries,Mode::Active,active_request(&s,Some(truth),source)).unwrap();
            entries.push(e);
            let after=checked_analysis(c,&entries).unwrap();
            if s.kind==SelectionKind::Distinguish{
                assert!(prior.survivors.len()-after.survivors.len()>=s.guaranteed_elimination);
            }
            assert!(entries.len()<=MAX_EVENTS);
        }entries
    }
    #[test]fn complete_catalog_inventory_and_independent_finite_quotient(){
        let c=catalog().unwrap();let s=&c.summary;
        assert_eq!(s["experiment_world_count"],340);assert_eq!(s["membership_signature_count"],69);
        assert_eq!(s["literal_ast_count"],900);assert_eq!(s["literal_behavior_classes"],182);
        assert_eq!(s["representative_compositions"],32942);assert_eq!(s["generated_ast_count"],33842);
        assert_eq!(s["finite_behavior_classes"],17496);assert_eq!(s["work"]["independent_and_learner_literal_node_steps"],4847040);
        assert_eq!(s["work"]["independent_composition_boolean_checks"],11200280);
        assert_eq!(s["complete_finite_behavior_catalog"],true);assert_eq!(s["unbounded_equivalence_claimed"],false);
        assert_eq!(c.candidates.iter().map(|x|x.description.generated_equivalent_representative_forms).sum::<usize>(),33842);
        assert!(c.candidates.iter().all(|x|x.behavior==x.checker_behavior&&x.description.representative_ast.valid()));
        assert!(c.candidates.iter().any(|x|x.description.composite));
        assert_eq!(catalog().unwrap().catalog_sha256,c.catalog_sha256);
        let next=checked_selection(c,&[]).unwrap();let sel=next.selection.unwrap();
        assert_eq!(sel.predicted_true_count+sel.predicted_false_count,17496);
        assert_eq!(sel.partition_probes,17496*69);
        assert!(sel.guaranteed_elimination>8000);
        assert!(sel.true_witness_behavior_id.is_some()&&sel.false_witness_behavior_id.is_some());
        println!("complete catalog {} behaviors; hash {}; first split {} vs {}; partition probes {}",
            c.candidates.len(),c.catalog_sha256,sel.predicted_true_count,sel.predicted_false_count,sel.partition_probes);
    }
    #[test]fn opaque_controllers_invent_actual_compositional_programs(){
        let c=catalog().unwrap();
        for (i,p) in PROFILES.into_iter().enumerate(){
            let entries=learn(c,p);let a=checked_analysis(c,&entries).unwrap();
            assert!(a.eligible(),"{p:?}: {} survivors, {:?}",a.survivors.len(),a.support);
            let policy=build_policy(c,&entries,0).unwrap();
            assert_eq!(policy.finite_program_proof.worlds_checked,340);
            assert!(policy.cumulative_partition_probes<=MAX_SELECTION_PROBES);
            assert!(policy.support.confirmed_empty_restrictor_worlds>0);
            let ast=&policy.candidate.representative_ast;
            // These are exact controlled finite-domain regressions, not an
            // independent held-out score. Controller's target AST was never
            // provided; still require all 340 outcomes match its execution.
            for e in &c.pool{
                assert_eq!(program_mask(ast,e.world.masks().unwrap()),simulator(p,&e.world));
                assert_eq!(program_direct(ast,&e.world),simulator(p,&e.world));
            }
            if i>=6{
                assert!(policy.candidate.composite,"{p:?} should require composite AST");
                for base in PROFILES.iter().take(6){
                    assert!(c.pool.iter().any(|e|simulator(*base,&e.world)!=simulator(p,&e.world)),
                        "new controller must be outside six supplied A9h behaviors");
                }
            }
            println!("{p:?}: {} measurements, {} partition probes, {} AST nodes, composite={}, behavior={}",
                entries.len(),policy.cumulative_partition_probes,policy.candidate.nodes,
                policy.candidate.composite,policy.candidate.behavior_id);
        }
    }
    #[test]fn unknowns_consume_attention_not_version_space_and_budget_is_complete(){
        let c=catalog().unwrap();let mut es=Vec::new();let mut first=None;
        loop{
            let x=checked_selection(c,&es).unwrap();
            let Some(s)=x.selection else{
                assert_eq!(x.status,"resource_limit_complete_partition_budget");
                assert!(x.required_partition_probes>x.remaining_partition_probes);break
            };
            if let Some(first)=first.as_ref(){assert_ne!(first,&s.experiment.id)}else{first=Some(s.experiment.id.clone())}
            let e=construct_entry("lab",c,&es,Mode::Active,active_request(&s,None,caller(&format!("unknown-{}",es.len())))).unwrap();
            es.push(e);
            let a=checked_analysis(c,&es).unwrap();assert_eq!(a.survivors.len(),c.candidates.len());
            assert_eq!(a.support.confirmed_worlds,0);assert!(!a.eligible());
        }
        assert!(!es.is_empty());assert!(prior_partition_probes(&es).unwrap()<=MAX_SELECTION_PROBES);
        assert!(build_policy(c,&es,0).is_err());
    }
    #[test]fn conflict_domain_exhaustion_and_input_provenance(){
        let c=catalog().unwrap();let s=checked_selection(c,&[]).unwrap().selection.unwrap();
        let mut bad=active_request(&s,Some(true),caller("measurement-1"));bad["experiment_id"]=json!("wrong-experiment");
        assert!(construct_entry("lab",c,&[],Mode::Active,bad).is_err());
        let mut bad=active_request(&s,Some(true),caller("measurement-1"));bad.as_object_mut().unwrap().remove("truth");
        assert!(construct_entry("lab",c,&[],Mode::Active,bad).is_err());
        let profile=SimulatorProfile::MixedRequired;let bad=active_request(&s,Some(!simulator(profile,&s.experiment.world)),
            json!({"kind":"controlled_simulator","measurement_id":"bad-simulator","complete_world_attested":true,"profile":profile}));
        assert!(construct_entry("lab",c,&[],Mode::Active,bad).is_err());
        let e=construct_entry("lab",c,&[],Mode::Active,active_request(&s,Some(true),caller("measurement-1"))).unwrap();
        let mut es=vec![e];let w=json!(s.experiment.world);
        assert!(construct_entry("lab",c,&es,Mode::Challenge,challenge(w.clone(),Some(true),"measurement-1",None)).is_err());
        assert!(construct_entry("lab",c,&es,Mode::Challenge,challenge(other_world(),Some(true),"measurement-2",Some(es[0].key.clone()))).is_err());
        let conflict=construct_entry("lab",c,&es,Mode::Challenge,challenge(w.clone(),Some(false),"opposing-1",None)).unwrap();es.push(conflict);
        assert_eq!(checked_analysis(c,&es).unwrap().support.contradictory_worlds,1);
        assert_eq!(checked_selection(c,&es).unwrap().status,"abstain_conflicting_measurements");
        let old=es[1].key.clone();
        let corrected=construct_entry("lab",c,&es,Mode::Challenge,challenge(w,Some(true),"correction-1",Some(old))).unwrap();es.push(corrected);
        assert_eq!(checked_analysis(c,&es).unwrap().support.contradictory_worlds,0);
        assert_eq!(es[1].truth,Some(false));
        // Different worlds of the same count signature cannot be assigned
        // different outcomes by any generated set/cardinality program.
        let mut es=Vec::new();
        for (id,truth) in [("local-a",true),("local-b",false)]{
            let w=json!({"universe":[id],"restrictor":[],"scope":[],"complete_membership":true});
            let e=construct_entry("lab",c,&es,Mode::Challenge,challenge(w,Some(truth),id,None)).unwrap();es.push(e);
        }
        let a=checked_analysis(c,&es).unwrap();assert!(a.survivors.is_empty());assert_eq!(a.support.contradictory_worlds,0);
        assert_eq!(checked_selection(c,&es).unwrap().status,"abstain_no_surviving_behavior");
        assert!(build_policy(c,&es,0).is_err());
        let mut bad=world();bad["restrictor"]=json!(["local-a","local-a"]);assert!(World::decode(&bad).is_err());
        let mut bad=world();bad["scope"]=json!(["not-in-universe"]);assert!(World::decode(&bad).is_err());
        let mut bad=spec("opaque-op");bad["closed_grammar_domain_attested"]=json!(false);
        assert!(serde_json::from_value::<Spec>(bad).unwrap().validate().is_err());
    }
    struct Temp(PathBuf);
    impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    #[test]fn persisted_invention_counterexample_cold_replay_and_corrected_versions(){
        let mut bytes=[0u8;12];getrandom::fill(&mut bytes).unwrap();
        let path=std::env::temp_dir().join(format!("idea-procedural-{:x?}",bytes).replace(['[',']',' ',','],""));
        fs::create_dir(&path).unwrap();let temp=Temp(path);let db=temp.0.join("idea.grafeo");
        let mut s=Store::open(&db).unwrap();
        s.procedural_start("lab",spec("opaque-astro")).unwrap();
        let next=s.procedural_next("lab").unwrap();let left=next["selection"]["true_witness_behavior_id"].as_str().unwrap();
        let right=next["selection"]["false_witness_behavior_id"].as_str().unwrap();
        let witness=s.procedural_counterexample(left,right).unwrap();
        assert_eq!(witness["status"],"finite_counterexample_verified");
        assert_ne!(witness["counterexample"]["left_answer"],witness["counterexample"]["right_answer"]);
        assert_eq!(s.procedural_counterexample(left,left).unwrap()["status"],"equivalent_within_frozen_finite_domain");
        let learned=s.procedural_simulate("lab",spec("opaque-astro"),"two_pass_and_failure").unwrap();
        assert_eq!(learned["status"]["status"],"active");assert_eq!(learned["status"]["active_policy"]["candidate"]["composite"],true);
        let original_history=s.procedural_measurement_history("lab").unwrap();
        assert!(original_history["measurements"].as_array().unwrap().iter().all(|m|m["source_kind"]=="controlled_simulator"&&m["superseded"]==false));
        let original=s.procedural_apply("lab",world()).unwrap();assert_eq!(original["answer"],true);assert_eq!(original["policy_version"],0);
        assert_eq!(s.procedural_apply("lab",other_world()).unwrap()["answer"],false);
        assert_eq!(s.procedural_verify("lab",world(),original.clone()).unwrap()["prediction_checked"],true);
        let mut forged=original.clone();forged["answer"]=json!(false);
        assert!(s.procedural_verify("lab",world(),forged).is_err());
        let mut incomplete=world();incomplete["complete_membership"]=json!(false);
        let withheld=s.procedural_apply("lab",incomplete.clone()).unwrap();
        assert_eq!(withheld["status"],"abstain_incomplete_membership");
        assert_eq!(s.procedural_verify("lab",incomplete,withheld).unwrap()["prediction_checked"],false);
        let mut larger=world();larger["universe"].as_array_mut().unwrap().push(json!("local-e"));
        assert_eq!(s.procedural_apply("lab",larger).unwrap()["status"],"abstain_outside_verified_finite_domain");
        let initial=s.procedural_status("lab").unwrap();s.close().unwrap();
        let mut s=Store::open(&db).unwrap();assert_eq!(s.procedural_status("lab").unwrap(),initial);
        assert_eq!(s.procedural_apply("lab",world()).unwrap(),original);
        let n=initial["event_count"].as_u64().unwrap() as usize;let unknown=obs_key("lab",n);
        s.procedural_challenge("lab",challenge(world(),None,"unknown-2",None)).unwrap();
        assert_eq!(s.procedural_apply("lab",world()).unwrap()["status"],"abstain_unknown_measurement");
        assert_eq!(s.procedural_apply("lab",other_world()).unwrap()["status"],"challenged");
        assert!(s.procedural_verify("lab",world(),original).is_err());
        s.procedural_challenge("lab",challenge(world(),Some(true),"correct-2",Some(unknown.clone()))).unwrap();
        assert_eq!(s.procedural_activate("lab").unwrap()["active_policy"]["version"],1);
        let second=s.procedural_apply("lab",world()).unwrap();assert_eq!(second["answer"],true);
        let opposing=obs_key("lab",n+2);
        let conflict=s.procedural_challenge("lab",challenge(world(),Some(false),"opposing-2",None)).unwrap();
        assert_eq!(conflict["status"],"contradictory_evidence");
        assert_eq!(s.procedural_apply("lab",other_world()).unwrap()["status"],"abstain_conflicting_measurements");
        assert!(s.procedural_activate("lab").is_err());
        s.procedural_challenge("lab",challenge(world(),Some(true),"correct-3",Some(opposing.clone()))).unwrap();
        assert_eq!(s.procedural_activate("lab").unwrap()["active_policy"]["version"],2);
        let third=s.procedural_apply("lab",world()).unwrap();
        assert!(s.procedural_verify("lab",world(),second).is_err());
        assert_eq!(s.procedural_verify("lab",world(),third.clone()).unwrap()["verified"],true);
        let history=s.procedural_measurement_history("lab").unwrap();
        let observations=history["measurements"].as_array().unwrap();
        assert!(observations.iter().any(|e|e["observation_key"]==unknown&&e["truth"].is_null()&&e["superseded"]==true));
        assert!(observations.iter().any(|e|e["observation_key"]==opposing&&e["truth"]==false&&e["superseded"]==true));
        assert_eq!(history["active_policy"]["version"],2);
        let status=s.procedural_status("lab").unwrap();s.close().unwrap();
        let s=Store::open(&db).unwrap();assert_eq!(s.procedural_status("lab").unwrap(),status);
        assert_eq!(s.procedural_apply("lab",world()).unwrap(),third);
        assert_eq!(s.procedural_measurement_history("lab").unwrap(),history);
        s.close().unwrap();
    }
}

// A9x: exact full finite-domain table from the same current policy and both
// existing operational checkers. Load/replay once per invocation only; no
// cached membership or activation across Store revisions.
impl Store {
    pub(super) fn a9x_replay_a9j_table(&self,id:&str)->Res<(String,Vec<(usize,usize,bool)>)>{
        let c=catalog()?;let l=self.procedural_load(id,c)?;let a=checked_analysis(c,&l.entries)?;
        let p=l.current_policy().ok_or("A9x A9j policy not active")?;
        let mut rows=Vec::with_capacity(WORLDS);let mut exact=Vec::with_capacity(WORLDS);
        for e in &c.pool{
            super::a10_work::truth(2)?;
            let w=&e.world;
            if apply_status(&l,&a,w)!="conditional_bounded_operational_prediction"{return Err("A9x A9j domain replay has a withheld world".into())}
            let x=independent_calculation(c,p,w)?;
            if program_mask(&p.candidate.representative_ast,w.masks()?)!=x.answer{return Err("A9x A9j exact independent execution mismatch".into())}
            let signature=w.signature()?;
            rows.push(((signature[1]+signature[3])as usize,signature[3]as usize,x.answer));
            exact.push((e.id.clone(),signature,x.answer));
        }
        if rows.len()!=WORLDS{return Err("A9x A9j incomplete finite world inventory".into())}
        Ok((sha(&json!({"kind":"a9x_a9j_exact_current_table_v1","id":id,"catalog":c.catalog_sha256,"policy":p,"all_worlds":exact}))?,rows))
    }
}
