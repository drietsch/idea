//! A9l: immutable typed reusable definitions from repeated exact proper
//! subtrees of replay-verified current A9j programs. No finite-equivalence
//! substitution, human meaning, unbounded claim, or search-benefit claim.
//! Every compact wrapper is expanded by exact references and independently
//! checked on the same frozen complete size-1..4 domain.
use super::{Book,Res,Store,rec,sha,valid_id};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const WRAPPER_GRAMMAR:&str="a9l-typed-reference-wrapper-v1";
const MAX_SOURCES:usize=8;
const MAX_COMPACT_NODES:usize=32;
const MAX_COMPACT_DEPTH:usize=8;
const MAX_EXPANDED_NODES:usize=128;
const MAX_EXPANDED_DEPTH:usize=16;
const MAX_DIRECT_DEPS:usize=8;
const MAX_CLOSURE:usize=16;
const MAX_DEP_DEPTH:usize=8;
const MAX_EVAL_STEPS:u64=4096;
const MAX_WORLD_INPUT:usize=64;
const MAX_DOMAIN:usize=4;
const POOL_COUNT:usize=340;
const SIGNATURE_COUNT:usize=69;

fn strict_id(s:&str)->Res<()>{
    valid_id(s)?;
    if s.len()>80||!s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'-'|b'.')){
        return Err("procedure identifiers must be 1..80 ASCII alphanumeric/dot/dash/underscore bytes".into())
    }Ok(())
}
fn proc_id(s:&str)->Res<()>{
    strict_id(s)?;
    if s.len()!=69||!s.starts_with("proc-")||!s[5..].bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase()){
        return Err("exact content-addressed procedure ID required".into())
    }Ok(())
}
fn key(id:&str)->String{format!("procedure-library:{id}")}
fn policy_key(id:&str,version:usize)->String{format!("procedural-acquisition:{id}:policy:{version:08}")}

#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
enum Var{Universe,Restrictor,Scope}
impl Var{
    fn index(self)->usize{match self{Self::Universe=>0,Self::Restrictor=>1,Self::Scope=>2}}
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
enum Ty{Set,Nat,Bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Signature{return_type:Ty,free_world_sets:Vec<Var>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum Expr{
    Variable{var:Var},
    Intersection{left:Box<Expr>,right:Box<Expr>},
    Union{left:Box<Expr>,right:Box<Expr>},
    Difference{left:Box<Expr>,right:Box<Expr>},
    Cardinality{set:Box<Expr>},
    Constant{value:u8},
    Equal{left:Box<Expr>,right:Box<Expr>},
    GreaterThan{left:Box<Expr>,right:Box<Expr>},
    And{left:Box<Expr>,right:Box<Expr>},
    Or{left:Box<Expr>,right:Box<Expr>},
    Not{arg:Box<Expr>},
    Ref{id:String},
}
impl Expr{
    fn children(&self)->Vec<&Expr>{match self{
        Self::Variable{..}|Self::Constant{..}|Self::Ref{..}=>vec![],
        Self::Cardinality{set}=>vec![set],Self::Not{arg}=>vec![arg],
        Self::Intersection{left,right}|Self::Union{left,right}|Self::Difference{left,right}|
        Self::Equal{left,right}|Self::GreaterThan{left,right}|Self::And{left,right}|Self::Or{left,right}=>vec![left,right],
    }}
    fn nodes(&self)->usize{1+self.children().iter().map(|x|x.nodes()).sum::<usize>()}
    fn depth(&self)->usize{1+self.children().iter().map(|x|x.depth()).max().unwrap_or(0)}
    fn refs(&self)->BTreeSet<String>{
        let mut r=BTreeSet::new();
        if let Self::Ref{id}=self{r.insert(id.clone());}
        for c in self.children(){r.extend(c.refs());}r
    }
}
fn infer(e:&Expr,refs:&BTreeMap<String,Signature>)->Res<Signature>{
    fn go(e:&Expr,refs:&BTreeMap<String,Signature>,vars:&mut BTreeSet<Var>)->Res<Ty>{
        Ok(match e{
            Expr::Variable{var}=>{vars.insert(*var);Ty::Set},
            Expr::Constant{value}=>{if *value>2{return Err("constant outside frozen primitive vocabulary".into())}Ty::Nat},
            Expr::Ref{id}=>{proc_id(id)?;let s=refs.get(id).ok_or("unresolved typed procedure reference")?;vars.extend(&s.free_world_sets);s.return_type},
            Expr::Cardinality{set}=>{if go(set,refs,vars)?!=Ty::Set{return Err("cardinality requires Set".into())}Ty::Nat},
            Expr::Not{arg}=>{if go(arg,refs,vars)?!=Ty::Bool{return Err("not requires Bool".into())}Ty::Bool},
            Expr::Intersection{left,right}|Expr::Union{left,right}|Expr::Difference{left,right}=>{
                if go(left,refs,vars)?!=Ty::Set||go(right,refs,vars)?!=Ty::Set{return Err("set operation requires two Sets".into())}Ty::Set
            },
            Expr::Equal{left,right}|Expr::GreaterThan{left,right}=>{
                if go(left,refs,vars)?!=Ty::Nat||go(right,refs,vars)?!=Ty::Nat{return Err("comparison requires two Nats".into())}Ty::Bool
            },
            Expr::And{left,right}|Expr::Or{left,right}=>{
                if go(left,refs,vars)?!=Ty::Bool||go(right,refs,vars)?!=Ty::Bool{return Err("Boolean operation requires two Bools".into())}Ty::Bool
            },
        })
    }
    let mut vars=BTreeSet::new();let ty=go(e,refs,&mut vars)?;
    Ok(Signature{return_type:ty,free_world_sets:vars.into_iter().collect()})
}
fn exact_keys(v:&Value,keys:&[&str])->Res<()>{
    let o=v.as_object().ok_or("AST node must be object")?;
    if o.len()!=keys.len()||keys.iter().any(|k|!o.contains_key(*k)){return Err("unexpected source AST node fields".into())}Ok(())
}
/// Decode the exact A9j source syntax, preserving its original Value and
/// path separately. Transparent source wrappers are not reusable operators.
fn source_expr(v:&Value)->Res<Expr>{
    let op=v["op"].as_str().ok_or("missing source AST operation")?;
    let boxed=|k:&str|source_expr(&v[k]).map(Box::new);
    Ok(match op{
        "literal"=>{exact_keys(v,&["op","literal"])?;return source_expr(&v["literal"])},
        "atom"=>{exact_keys(v,&["op","atom"])?;return source_expr(&v["atom"])},
        "variable"=>{exact_keys(v,&["op","var"])?;Expr::Variable{var:serde_json::from_value(v["var"].clone())?}},
        "constant"=>{exact_keys(v,&["op","value"])?;Expr::Constant{value:serde_json::from_value(v["value"].clone())?}},
        "cardinality"=>{exact_keys(v,&["op","set"])?;Expr::Cardinality{set:boxed("set")?}},
        "not"=>{exact_keys(v,&["op","atom"])?;Expr::Not{arg:boxed("atom")?}},
        "intersection"|"union"|"difference"=>{
            exact_keys(v,&["op","left","right"])?;
            let a=Box::new(Expr::Variable{var:serde_json::from_value(v["left"].clone())?});
            let b=Box::new(Expr::Variable{var:serde_json::from_value(v["right"].clone())?});
            match op{"intersection"=>Expr::Intersection{left:a,right:b},"union"=>Expr::Union{left:a,right:b},_=>Expr::Difference{left:a,right:b}}
        },
        "equal"|"greater_than"|"and"|"or"=>{
            exact_keys(v,&["op","left","right"])?;let a=boxed("left")?;let b=boxed("right")?;
            match op{"equal"=>Expr::Equal{left:a,right:b},"greater_than"=>Expr::GreaterThan{left:a,right:b},
                "and"=>Expr::And{left:a,right:b},_=>Expr::Or{left:a,right:b}}
        },
        _=>return Err("unknown A9j source AST operation".into()),
    })
}
fn meaningful(v:&Value)->bool{
    matches!(v["op"].as_str(),Some("intersection"|"union"|"difference"|"cardinality"|"equal"|"greater_than"|"not"|"and"|"or"))
}
fn walk_source<'a>(v:&'a Value,path:&str,out:&mut Vec<(String,&'a Value)>)->Res<()>{
    let o=v.as_object().ok_or("source AST object required")?;
    if !path.is_empty()&&meaningful(v){out.push((path.to_owned(),v));}
    for (field,child) in o{
        if child.is_object(){walk_source(child,&format!("{path}/{field}"),out)?}
        else if child.is_array(){return Err("unexpected source AST array".into())}
    }Ok(())
}
fn expand(e:&Expr,refs:&BTreeMap<String,Expr>)->Res<Expr>{
    let x=match e{
        Expr::Ref{id}=>refs.get(id).ok_or("missing expanded dependency")?.clone(),
        Expr::Variable{..}|Expr::Constant{..}=>e.clone(),
        Expr::Cardinality{set}=>Expr::Cardinality{set:Box::new(expand(set,refs)?)},
        Expr::Not{arg}=>Expr::Not{arg:Box::new(expand(arg,refs)?)},
        Expr::Intersection{left,right}=>Expr::Intersection{left:Box::new(expand(left,refs)?),right:Box::new(expand(right,refs)?)},
        Expr::Union{left,right}=>Expr::Union{left:Box::new(expand(left,refs)?),right:Box::new(expand(right,refs)?)},
        Expr::Difference{left,right}=>Expr::Difference{left:Box::new(expand(left,refs)?),right:Box::new(expand(right,refs)?)},
        Expr::Equal{left,right}=>Expr::Equal{left:Box::new(expand(left,refs)?),right:Box::new(expand(right,refs)?)},
        Expr::GreaterThan{left,right}=>Expr::GreaterThan{left:Box::new(expand(left,refs)?),right:Box::new(expand(right,refs)?)},
        Expr::And{left,right}=>Expr::And{left:Box::new(expand(left,refs)?),right:Box::new(expand(right,refs)?)},
        Expr::Or{left,right}=>Expr::Or{left:Box::new(expand(left,refs)?),right:Box::new(expand(right,refs)?)},
    };
    if x.nodes()>MAX_EXPANDED_NODES||x.depth()>MAX_EXPANDED_DEPTH{return Err("complete expansion exceeds bound".into())}Ok(x)
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct World{universe:Vec<String>,restrictor:Vec<String>,scope:Vec<String>,complete_membership:bool}
impl World{
    fn normalize(mut self)->Res<Self>{
        if self.universe.is_empty()||self.universe.len()>MAX_WORLD_INPUT||
            self.restrictor.len()>self.universe.len()||self.scope.len()>self.universe.len(){return Err("bounded nonempty universe required".into())}
        for s in [&mut self.universe,&mut self.restrictor,&mut self.scope]{
            for x in s.iter(){strict_id(x)?}s.sort();if s.windows(2).any(|p|p[0]==p[1]){return Err("duplicate set element".into())}
        }
        if self.restrictor.iter().chain(&self.scope).any(|x|self.universe.binary_search(x).is_err()){return Err("membership outside universe".into())}
        Ok(self)
    }
    fn decode(v:&Value)->Res<Self>{serde_json::from_value::<Self>(v.clone())?.normalize()}
    fn in_domain(&self)->bool{self.complete_membership&&self.universe.len()<=MAX_DOMAIN}
    fn ids(&self,v:Var)->&[String]{match v{Var::Universe=>&self.universe,Var::Restrictor=>&self.restrictor,Var::Scope=>&self.scope}}
    fn masks(&self)->Res<[u8;3]>{
        if !self.in_domain(){return Err("world outside verified size-1..4 domain".into())}
        let mut r=0u8;let mut s=0u8;
        for (i,x) in self.universe.iter().enumerate(){if self.restrictor.contains(x){r|=1<<i}if self.scope.contains(x){s|=1<<i}}
        Ok([(1u8<<self.universe.len())-1,r,s])
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Experiment{id:String,world:World}
fn pool()->Res<Vec<Experiment>>{
    let mut p=Vec::new();
    for n in 1..=MAX_DOMAIN{
        let u=(0..n).map(|i|format!("j{i}")).collect::<Vec<_>>();
        for code in 0..4usize.pow(n as u32){
            let mut k=code;let mut r=Vec::new();let mut s=Vec::new();
            for x in &u{let b=k%4;k/=4;if b&1!=0{r.push(x.clone())}if b&2!=0{s.push(x.clone())}}
            let world=World{universe:u.clone(),restrictor:r,scope:s,complete_membership:true}.normalize()?;
            p.push(Experiment{id:format!("astworld-{}",&sha(&world)?[..32]),world});
        }
    }if p.len()!=POOL_COUNT{return Err("finite domain inventory mismatch".into())}Ok(p)
}
fn wrapper_grammar()->Value{json!({
    "version":WRAPPER_GRAMMAR,"types":["set","nat","bool"],"world_parameters":["universe","restrictor","scope"],
    "primitives":["set_variable","intersection","union","difference","cardinality","constant_0_1_2","equal_nat","greater_than_nat","and","or","not","typed_ref"],
    "max_compact_nodes":MAX_COMPACT_NODES,"max_compact_depth":MAX_COMPACT_DEPTH,"max_expanded_nodes":MAX_EXPANDED_NODES,"max_expanded_depth":MAX_EXPANDED_DEPTH,
    "max_direct_dependencies":MAX_DIRECT_DEPS,"max_transitive_dependencies":MAX_CLOSURE,"max_dependency_depth":MAX_DEP_DEPTH,
    "universe_min":1,"universe_max":MAX_DOMAIN,"complete_membership_required":true,"finite_only":true
})}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Domain{
    source_grammar_version:String,source_operational_domain:String,source_grammar_sha256:String,
    source_catalog_sha256:String,experiment_pool_sha256:String,world_count:usize,membership_signature_count:usize,
    universe_min:usize,universe_max:usize,complete_membership_required:bool,wrapper_grammar_version:String,wrapper_grammar_sha256:String,
}
fn domain(store:&Store,p:&[Experiment])->Res<Domain>{
    let c=store.procedural_catalog_summary()?;
    if c["complete_finite_behavior_catalog"]!=true||c["independent_finite_behavior_checker_passed"]!=true||
        c["experiment_world_count"]!=POOL_COUNT||c["membership_signature_count"]!=SIGNATURE_COUNT||
        c["experiment_pool_sha256"]!=sha(&p)?||c["grammar"]["behavior_scope"]!="finite_complete_set_world_1_to_4_v1"{
        return Err("source catalog/domain proof does not match exact frozen pool".into())
    }
    Ok(Domain{source_grammar_version:c["grammar"]["grammar_version"].as_str().ok_or("source grammar version")?.into(),
        source_operational_domain:c["grammar"]["behavior_scope"].as_str().ok_or("source domain")?.into(),
        source_grammar_sha256:c["grammar_sha256"].as_str().ok_or("source grammar hash")?.into(),source_catalog_sha256:c["catalog_sha256"].as_str().ok_or("catalog hash")?.into(),
        experiment_pool_sha256:sha(&p)?,world_count:POOL_COUNT,membership_signature_count:SIGNATURE_COUNT,
        universe_min:1,universe_max:MAX_DOMAIN,complete_membership_required:true,wrapper_grammar_version:WRAPPER_GRAMMAR.into(),wrapper_grammar_sha256:sha(&wrapper_grammar())?})
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="type",rename_all="snake_case",deny_unknown_fields)]
enum TypedValue{Set{members:Vec<String>},Nat{value:u32},Bool{value:bool}}
fn step(work:&mut u64)->Res<()>{*work+=1;if *work>MAX_EVAL_STEPS{return Err("typed evaluation step bound".into())}Ok(())}
fn set_value(v:TypedValue)->Res<BTreeSet<String>>{if let TypedValue::Set{members}=v{Ok(members.into_iter().collect())}else{Err("expected Set during direct evaluation".into())}}
fn nat_value(v:TypedValue)->Res<u32>{if let TypedValue::Nat{value}=v{Ok(value)}else{Err("expected Nat during direct evaluation".into())}}
fn bool_value(v:TypedValue)->Res<bool>{if let TypedValue::Bool{value}=v{Ok(value)}else{Err("expected Bool during direct evaluation".into())}}
/// Compact direct evaluation follows references to stored compact bodies.
/// Expanded checker below uses bit masks and cannot call this interpreter.
/// Both evaluate on exactly the same supplied complete world.
fn eval_direct(e:&Expr,w:&World,refs:&BTreeMap<String,Expr>,work:&mut u64)->Res<TypedValue>{
    step(work)?;
    Ok(match e{
        Expr::Variable{var}=>TypedValue::Set{members:w.ids(*var).to_vec()},
        Expr::Constant{value}=>TypedValue::Nat{value:*value as u32},
        Expr::Ref{id}=>return eval_direct(refs.get(id).ok_or("unresolved compact dependency")?,w,refs,work),
        Expr::Cardinality{set}=>TypedValue::Nat{value:set_value(eval_direct(set,w,refs,work)?)?.len() as u32},
        Expr::Not{arg}=>TypedValue::Bool{value:!bool_value(eval_direct(arg,w,refs,work)?)?},
        Expr::Intersection{left,right}|Expr::Union{left,right}|Expr::Difference{left,right}=>{
            let a=set_value(eval_direct(left,w,refs,work)?)?;let b=set_value(eval_direct(right,w,refs,work)?)?;
            let members=match e{
                Expr::Intersection{..}=>a.intersection(&b).cloned().collect(),
                Expr::Union{..}=>a.union(&b).cloned().collect(),_=>a.difference(&b).cloned().collect(),
            };TypedValue::Set{members}
        },
        Expr::Equal{left,right}|Expr::GreaterThan{left,right}=>{
            let a=nat_value(eval_direct(left,w,refs,work)?)?;let b=nat_value(eval_direct(right,w,refs,work)?)?;
            TypedValue::Bool{value:if matches!(e,Expr::Equal{..}){a==b}else{a>b}}
        },
        Expr::And{left,right}|Expr::Or{left,right}=>{
            let a=bool_value(eval_direct(left,w,refs,work)?)?;let b=bool_value(eval_direct(right,w,refs,work)?)?;
            TypedValue::Bool{value:if matches!(e,Expr::And{..}){a&&b}else{a||b}}
        }
    })
}
#[derive(Clone,Copy)]
enum MaskValue{Set(u8),Nat(u32),Bool(bool)}
fn ms(v:MaskValue)->Res<u8>{if let MaskValue::Set(n)=v{Ok(n)}else{Err("independent Set type mismatch".into())}}
fn mn(v:MaskValue)->Res<u32>{if let MaskValue::Nat(n)=v{Ok(n)}else{Err("independent Nat type mismatch".into())}}
fn mb(v:MaskValue)->Res<bool>{if let MaskValue::Bool(n)=v{Ok(n)}else{Err("independent Bool type mismatch".into())}}
fn eval_mask(e:&Expr,m:[u8;3],work:&mut u64)->Res<MaskValue>{
    step(work)?;
    Ok(match e{
        Expr::Variable{var}=>MaskValue::Set(m[var.index()]),
        Expr::Constant{value}=>MaskValue::Nat(*value as u32),
        Expr::Ref{..}=>return Err("expanded checker cannot execute reference".into()),
        Expr::Cardinality{set}=>MaskValue::Nat(ms(eval_mask(set,m,work)?)?.count_ones()),
        Expr::Not{arg}=>MaskValue::Bool(!mb(eval_mask(arg,m,work)?)?),
        Expr::Intersection{left,right}|Expr::Union{left,right}|Expr::Difference{left,right}=>{
            let a=ms(eval_mask(left,m,work)?)?;let b=ms(eval_mask(right,m,work)?)?;
            MaskValue::Set(match e{Expr::Intersection{..}=>a&b,Expr::Union{..}=>a|b,_=>a&!b})
        },
        Expr::Equal{left,right}|Expr::GreaterThan{left,right}=>{
            let a=mn(eval_mask(left,m,work)?)?;let b=mn(eval_mask(right,m,work)?)?;
            MaskValue::Bool(if matches!(e,Expr::Equal{..}){a==b}else{a>b})
        },
        Expr::And{left,right}|Expr::Or{left,right}=>{
            let a=mb(eval_mask(left,m,work)?)?;let b=mb(eval_mask(right,m,work)?)?;
            MaskValue::Bool(if matches!(e,Expr::And{..}){a&b}else{a|b})
        },
    })
}
fn mask_value(v:MaskValue,w:&World)->TypedValue{match v{
    MaskValue::Set(m)=>TypedValue::Set{members:w.universe.iter().enumerate().filter(|(i,_)|(m&(1<<i))!=0).map(|(_,x)|x.clone()).collect()},
    MaskValue::Nat(value)=>TypedValue::Nat{value},MaskValue::Bool(value)=>TypedValue::Bool{value},
}}

#[derive(Clone,Debug)]
struct SourceSnapshot{status:Value,history:Value}
fn source_snapshot<'a>(store:&Store,id:&str,d:&Domain,cache:&'a mut BTreeMap<String,SourceSnapshot>)->Res<&'a SourceSnapshot>{
    strict_id(id)?;
    if !cache.contains_key(id){
        // Both existing A9j public interfaces replay the entire immutable
        // inquiry, including historical policy versions, before returning.
        let status=store.procedural_status(id)?;
        let history=store.procedural_measurement_history(id)?;
        if status["id"]!=id||history["id"]!=id||status["catalog_sha256"]!=d.source_catalog_sha256||
            history["catalog_sha256"]!=d.source_catalog_sha256||status["history_sha256"]!=history["history_sha256"]||
            status["active_evidence_sha256"]!=history["active_evidence_sha256"]||status["active_policy"]!=history["active_policy"]||
            status["operator_symbol"]!=history["operator_symbol"]||status["independent_acquisition_replay"]!=true||
            history["independent_acquisition_replay"]!=true{
            return Err("replayed source status/history provenance mismatch".into())
        }
        cache.insert(id.into(),SourceSnapshot{status,history});
    }Ok(cache.get(id).ok_or("source replay unavailable")?)
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct SourcePin{
    inquiry_id:String,operator_symbol:String,
    policy_key:String,policy_version:usize,policy_value_sha256:String,policy_history_sha256:String,
    active_evidence_sha256:String,through_events:usize,
    catalog_sha256:String,behavior_id:String,
    representative_ast_sha256:String,source_ast_value_sha256:String,
    source_path:String,exact_subtree_sha256:String,
}
fn string(v:&Value,k:&str)->Res<String>{Ok(v[k].as_str().ok_or_else(||format!("missing source field {k}"))?.into())}
fn usize_value(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or_else(||format!("missing source numeric field {k}"))?.try_into()?)}
fn make_pin(id:&str,s:&SourceSnapshot,policy:&Value,path:&str,subtree:&Value,d:&Domain)->Res<SourcePin>{
    if path.is_empty()||!path.starts_with('/')||!meaningful(subtree){return Err("only proper meaningful source subexpression may be promoted".into())}
    if policy["catalog_sha256"]!=d.source_catalog_sha256||policy["finite_program_proof"]["worlds_checked"]!=POOL_COUNT||
        policy["finite_program_proof"]["complete_frozen_domain_equivalence"]!=true||
        policy["finite_program_proof"]["unbounded_equivalence_claimed"]!=false||
        policy["independent_acquisition_replay"]!=true{
        return Err("source policy lacks exact verified finite-domain proof".into())
    }
    let c=&policy["candidate"];let ast=&c["representative_ast"];
    if ast.pointer(path)!=Some(subtree)||policy["finite_program_proof"]["representative_ast_sha256"]!=c["representative_ast_sha256"]||
        policy["finite_program_proof"]["finite_behavior_sha256"]!=c["finite_behavior_sha256"]{
        return Err("source AST/path/proof mismatch".into())
    }
    if source_expr(subtree)?==source_expr(ast)?{return Err("source path is not a proper typed subtree after transparent wrappers".into())}
    let version=usize_value(policy,"version")?;
    Ok(SourcePin{inquiry_id:id.into(),operator_symbol:string(&s.status,"operator_symbol")?,
        policy_key:policy_key(id,version),policy_version:version,policy_value_sha256:sha(policy)?,
        policy_history_sha256:string(policy,"history_sha256")?,active_evidence_sha256:string(policy,"active_evidence_sha256")?,
        through_events:usize_value(policy,"through_events")?,catalog_sha256:d.source_catalog_sha256.clone(),
        behavior_id:string(c,"behavior_id")?,representative_ast_sha256:string(c,"representative_ast_sha256")?,
        source_ast_value_sha256:sha(ast)?,source_path:path.into(),exact_subtree_sha256:sha(subtree)?})
}
fn verify_pin(store:&Store,pin:&SourcePin,subtree:&Value,d:&Domain,cache:&mut BTreeMap<String,SourceSnapshot>)->Res<Option<Value>>{
    let s=source_snapshot(store,&pin.inquiry_id,d,cache)?;
    let r=store.book.get(&pin.policy_key).ok_or("source historical policy record missing")?;
    if r.kind!="IdeaProceduralAcquisitionPolicy"||pin.policy_key!=policy_key(&pin.inquiry_id,pin.policy_version)||
        make_pin(&pin.inquiry_id,s,&r.value,&pin.source_path,subtree,d)?!=*pin{
        return Err("historical exact source policy/subtree/path pin mismatch".into())
    }
    // Historical A9j replay remains valid, but current reuse is stale after
    // any new evidence, even if a later policy has the same AST/behavior.
    if s.status["status"]=="active"&&s.status["active_policy"]==r.value&&
        s.status["history_sha256"]==pin.policy_history_sha256&&s.history["active_policy"]==r.value{
        Ok(None)
    }else{
        Ok(Some(json!({"kind":"source_policy_changed_or_inactive","inquiry_id":pin.inquiry_id,
            "expected_policy_version":pin.policy_version,"expected_history_sha256":pin.policy_history_sha256,
            "current_status":s.status["status"],"current_policy_version":s.status["active_policy"]["version"],
            "current_history_sha256":s.status["history_sha256"]})))
    }
}
fn distinct(pins:&[SourcePin])->(usize,usize){
    (pins.iter().map(|p|&p.inquiry_id).collect::<BTreeSet<_>>().len(),
     pins.iter().map(|p|&p.behavior_id).collect::<BTreeSet<_>>().len())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Candidate{
    candidate_id:String,exact_source_subtree:Value,typed_expression:Expr,signature:Signature,domain:Domain,
    source_pins:Vec<SourcePin>,distinct_inquiries:usize,distinct_behaviors:usize,occurrence_count:usize,
}
fn discovery_candidate(subtree:Value,e:Expr,signature:Signature,d:&Domain,mut pins:Vec<SourcePin>)->Res<Candidate>{
    pins.sort_by(|a,b|(&a.inquiry_id,&a.source_path).cmp(&(&b.inquiry_id,&b.source_path)));
    if pins.windows(2).any(|p|p[0].inquiry_id==p[1].inquiry_id&&p[0].source_path==p[1].source_path){return Err("duplicate source occurrence".into())}
    let (a,b)=distinct(&pins);let n=pins.len();
    if a<2||b<2{return Err("distinct current inquiry and behavior IDs required".into())}
    let id=format!("pc-{}",sha(&(&subtree,&e,&signature,d,&pins))?);
    Ok(Candidate{candidate_id:id,exact_source_subtree:subtree,typed_expression:e,signature,domain:d.clone(),
        source_pins:pins,distinct_inquiries:a,distinct_behaviors:b,occurrence_count:n})
}
fn discover(store:&Store,ids:Vec<String>,d:&Domain,cache:&mut BTreeMap<String,SourceSnapshot>)->Res<Vec<Candidate>>{
    let ids_len=ids.len();let ids:BTreeSet<_>=ids.into_iter().collect();
    if ids_len!=ids.len()||ids.len()<2||ids.len()>MAX_SOURCES{return Err("2..8 distinct inquiry IDs required for discovery".into())}
    let mut groups=BTreeMap::<String,(Value,Expr,Signature,Vec<SourcePin>)>::new();
    for id in ids{
        let s=source_snapshot(store,&id,d,cache)?;
        if s.status["status"]!="active"||s.status["active_policy"].is_null(){return Err(format!("source inquiry {id} has no current active policy").into())}
        let policy=&s.status["active_policy"];
        let r=store.book.get(&policy_key(&id,usize_value(policy,"version")?)).ok_or("active policy graph record missing")?;
        if r.kind!="IdeaProceduralAcquisitionPolicy"||r.value!=*policy{return Err("active policy graph/status mismatch".into())}
        let ast=&policy["candidate"]["representative_ast"];let entire=source_expr(ast)?;
        if infer(&entire,&BTreeMap::new())?.return_type!=Ty::Bool{return Err("source procedural root must be Bool".into())}
        let mut occurrences=Vec::new();walk_source(ast,"",&mut occurrences)?;
        for (path,subtree) in occurrences{
            let e=source_expr(subtree)?;if e==entire{continue}let signature=infer(&e,&BTreeMap::new())?;
            if e.nodes()<2||e.nodes()>MAX_COMPACT_NODES||e.depth()>MAX_COMPACT_DEPTH{return Err("source expression outside reusable bounds".into())}
            let pin=make_pin(&id,s,policy,&path,subtree,d)?;
            let key=sha(&(subtree,&signature))?;
            if let Some((old,old_e,old_s,pins))=groups.get_mut(&key){
                if old!=subtree||old_e!=&e||old_s!=&signature{return Err("exact source subtree digest collision".into())}
                pins.push(pin);
            }else{groups.insert(key,(subtree.clone(),e,signature,vec![pin]));}
        }
    }
    let mut result=Vec::new();
    for (_, (sub,e,sig,pins)) in groups{
        let (a,b)=distinct(&pins);if a>=2&&b>=2{result.push(discovery_candidate(sub,e,sig,d,pins)?)}
    }
    result.sort_by(|a,b|a.candidate_id.cmp(&b.candidate_id));Ok(result)
}

#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Kind{Promoted,Wrapper}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct DepPin{
    procedure_id:String,record_sha256:String,expanded_ast_sha256:String,signature_sha256:String,
    domain_sha256:String,proof_sha256:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Core{
    schema:String,kind:Kind,domain:Domain,signature:Signature,compact_ast:Expr,expanded_ast:Expr,
    exact_source_subtree:Option<Value>,source_pins:Vec<SourcePin>,
    direct_dependencies:Vec<DepPin>,transitive_dependencies:Vec<DepPin>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Proof{
    schema:String,domain_sha256:String,source_grammar_sha256:String,source_catalog_sha256:String,
    experiment_pool_sha256:String,wrapper_grammar_sha256:String,signature_sha256:String,
    compact_ast_sha256:String,expanded_ast_sha256:String,source_pins_sha256:String,dependency_closure_sha256:String,
    finite_result_values_sha256:String,worlds_checked:usize,membership_signature_count:usize,
    compact_nodes:usize,expanded_nodes:usize,reference_count:usize,direct_eval_steps:u64,independent_eval_steps:u64,
    independent_substitution_checked:bool,unbounded_equivalence_claimed:bool,search_benefit_claimed:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Definition{procedure_id:String,core:Core,proof:Proof}
fn dep_pin(d:&Definition)->Res<DepPin>{
    Ok(DepPin{procedure_id:d.procedure_id.clone(),record_sha256:sha(d)?,
        expanded_ast_sha256:sha(&d.core.expanded_ast)?,signature_sha256:sha(&d.core.signature)?,
        domain_sha256:sha(&d.core.domain)?,proof_sha256:sha(&d.proof)?})
}
fn reference_count(e:&Expr)->usize{usize::from(matches!(e,Expr::Ref{..}))+e.children().iter().map(|x|reference_count(x)).sum::<usize>()}
fn finite_proof(core:&Core,p:&[Experiment],refs:&BTreeMap<String,Expr>)->Res<Proof>{
    super::a10_work::memo_res("a9l-finite-proof-v1",&(core,p,refs),||finite_proof_uncached(core,p,refs))
}
fn finite_proof_uncached(core:&Core,p:&[Experiment],refs:&BTreeMap<String,Expr>)->Res<Proof>{
    if core.compact_ast.nodes()>MAX_COMPACT_NODES||core.compact_ast.depth()>MAX_COMPACT_DEPTH||
        core.expanded_ast.nodes()>MAX_EXPANDED_NODES||core.expanded_ast.depth()>MAX_EXPANDED_DEPTH||!core.expanded_ast.refs().is_empty(){
        return Err("typed compact/expanded procedure exceeds bounds".into())
    }
    if core.domain.experiment_pool_sha256!=sha(&p)?||p.len()!=POOL_COUNT{return Err("proof pool/domain mismatch".into())}
    let mut values=Vec::new();let mut direct_steps=0;let mut independent_steps=0;
    for e in p{
        super::a10_work::truth(2)?;
        let mut direct=0;let mut independent=0;
        let a=eval_direct(&core.compact_ast,&e.world,refs,&mut direct)?;
        let b=mask_value(eval_mask(&core.expanded_ast,e.world.masks()?,&mut independent)?,&e.world);
        if a!=b{return Err("independent typed substitution counterexample inside declared domain".into())}
        values.push(a);direct_steps+=direct;independent_steps+=independent;
    }
    Ok(Proof{schema:"idea-a9l-substitution-proof-v1".into(),domain_sha256:sha(&core.domain)?,
        source_grammar_sha256:core.domain.source_grammar_sha256.clone(),source_catalog_sha256:core.domain.source_catalog_sha256.clone(),
        experiment_pool_sha256:core.domain.experiment_pool_sha256.clone(),wrapper_grammar_sha256:core.domain.wrapper_grammar_sha256.clone(),
        signature_sha256:sha(&core.signature)?,compact_ast_sha256:sha(&core.compact_ast)?,expanded_ast_sha256:sha(&core.expanded_ast)?,
        source_pins_sha256:sha(&core.source_pins)?,dependency_closure_sha256:sha(&core.transitive_dependencies)?,
        finite_result_values_sha256:sha(&values)?,worlds_checked:p.len(),membership_signature_count:SIGNATURE_COUNT,
        compact_nodes:core.compact_ast.nodes(),expanded_nodes:core.expanded_ast.nodes(),reference_count:reference_count(&core.compact_ast),
        direct_eval_steps:direct_steps,independent_eval_steps:independent_steps,independent_substitution_checked:true,
        unbounded_equivalence_claimed:false,search_benefit_claimed:false})
}
fn definition(core:Core,p:&[Experiment],refs:&BTreeMap<String,Expr>)->Res<Definition>{
    let id=format!("proc-{}",sha(&core)?);let proof=finite_proof(&core,p,refs)?;
    Ok(Definition{procedure_id:id,core,proof})
}
fn record(d:&Definition)->Res<super::Record>{
    let mut links:Vec<(String,String)>=Vec::new();
    for (i,p) in d.core.source_pins.iter().enumerate(){links.push((format!("SOURCE_POLICY_{i:03}"),p.policy_key.clone()));}
    for (i,p) in d.core.direct_dependencies.iter().enumerate(){links.push((format!("DEPENDS_ON_{i:03}"),key(&p.procedure_id)));}
    let pairs=links.iter().map(|(a,b)|(a.as_str(),b.as_str())).collect::<Vec<_>>();
    Ok(rec("IdeaReusableProcedureDefinition",serde_json::to_value(d)?,&pairs))
}
#[derive(Clone,Debug)]
struct Loaded{definition:Definition,stale_reasons:Vec<Value>,dependency_depth:usize}
impl Loaded{fn valid(&self)->bool{self.stale_reasons.is_empty()}}
fn pins_and_maps(ids:&BTreeSet<String>,loaded:&BTreeMap<String,Loaded>)->Res<(Vec<DepPin>,Vec<DepPin>,BTreeMap<String,Signature>,BTreeMap<String,Expr>,BTreeMap<String,Expr>,usize)>{
    if ids.len()>MAX_DIRECT_DEPS{return Err("too many direct procedure dependencies".into())}
    let mut direct=Vec::new();let mut closure=BTreeMap::<String,DepPin>::new();
    let mut sigs=BTreeMap::new();let mut expanded=BTreeMap::new();let mut compact=BTreeMap::new();let mut depth=0;
    for id in ids{
        let l=loaded.get(id).ok_or("missing replayed dependency")?;let d=&l.definition;let p=dep_pin(d)?;
        direct.push(p.clone());sigs.insert(id.clone(),d.core.signature.clone());expanded.insert(id.clone(),d.core.expanded_ast.clone());
        depth=depth.max(l.dependency_depth+1);
        for q in std::iter::once(p).chain(d.core.transitive_dependencies.clone()){
            if let Some(old)=closure.insert(q.procedure_id.clone(),q.clone()){if old!=q{return Err("inconsistent transitive dependency pin".into())}}
        }
    }
    if closure.len()>MAX_CLOSURE||depth>MAX_DEP_DEPTH{return Err("transitive procedure dependency bound".into())}
    for id in closure.keys(){compact.insert(id.clone(),loaded.get(id).ok_or("missing transitive replay")?.definition.core.compact_ast.clone());}
    Ok((direct,closure.into_values().collect(),sigs,expanded,compact,depth))
}

fn load_one(store:&Store,id:&str,d:&Domain,p:&[Experiment],loaded:&mut BTreeMap<String,Loaded>,
    sources:&mut BTreeMap<String,SourceSnapshot>,visiting:&mut BTreeSet<String>,level:usize)->Res<()>{
    proc_id(id)?;if loaded.contains_key(id){return Ok(())}
    if level>MAX_DEP_DEPTH||!visiting.insert(id.into()){return Err("procedure dependency cycle/depth bound".into())}
    let result=(||->Res<Loaded>{
        let r=store.book.get(&key(id)).ok_or("unknown reusable procedure")?;
        let value:Definition=serde_json::from_value(r.value.clone())?;
        let c=&value.core;
        if value.procedure_id!=id||format!("proc-{}",sha(c)?)!=id||c.schema!="idea-a9l-procedure-core-v1"||c.domain!=*d||
            c.compact_ast.nodes()>MAX_COMPACT_NODES||c.compact_ast.depth()>MAX_COMPACT_DEPTH{
            return Err("procedure content address/domain/compact bounds mismatch".into())
        }
        let mut stale=Vec::new();
        let (compact_refs,depth)=match c.kind{
            Kind::Promoted=>{
                if !c.direct_dependencies.is_empty()||!c.transitive_dependencies.is_empty()||!c.compact_ast.refs().is_empty()||
                    c.compact_ast!=c.expanded_ast{return Err("promoted procedure cannot contain arbitrary references".into())}
                let subtree=c.exact_source_subtree.as_ref().ok_or("promoted source subtree required")?;
                let candidate=discovery_candidate(subtree.clone(),source_expr(subtree)?,infer(&source_expr(subtree)?,&BTreeMap::new())?,d,c.source_pins.clone())?;
                if candidate.typed_expression!=c.compact_ast||candidate.signature!=c.signature||candidate.source_pins!=c.source_pins||
                    c.source_pins.len()>MAX_SOURCES*MAX_COMPACT_NODES{return Err("promoted exact repeated typed subtree mismatch".into())}
                for pin in &c.source_pins{if let Some(reason)=verify_pin(store,pin,subtree,d,sources)?{stale.push(reason)}}
                (BTreeMap::new(),0)
            },
            Kind::Wrapper=>{
                if c.exact_source_subtree.is_some()||!c.source_pins.is_empty(){return Err("wrapper must inherit source evidence through exact references".into())}
                let ids=c.compact_ast.refs();
                if ids.is_empty()||ids.len()>MAX_DIRECT_DEPS{return Err("wrapper requires bounded existing references".into())}
                for dep in &ids{load_one(store,dep,d,p,loaded,sources,visiting,level+1)?;}
                let (direct,closure,sigs,expanded,compact,depth)=pins_and_maps(&ids,loaded)?;
                if c.direct_dependencies!=direct||c.transitive_dependencies!=closure||
                    c.signature!=infer(&c.compact_ast,&sigs)?||c.expanded_ast!=expand(&c.compact_ast,&expanded)?||
                    infer(&c.expanded_ast,&BTreeMap::new())?!=c.signature{return Err("wrapper typed substitution/dependency provenance mismatch".into())}
                for dep in &ids{
                    let l=loaded.get(dep).ok_or("dependency replay missing")?;
                    if !l.valid(){stale.push(json!({"kind":"stale_dependency","procedure_id":dep,"source_reasons":l.stale_reasons}));}
                }
                (compact,depth)
            }
        };
        if definition(c.clone(),p,&compact_refs)?!=value||*r!=record(&value)?{
            return Err("independent procedure proof/immutable graph replay mismatch".into())
        }
        stale.sort_by_key(|x|serde_json::to_string(x).unwrap_or_default());stale.dedup();
        Ok(Loaded{definition:value,stale_reasons:stale,dependency_depth:depth})
    })();
    visiting.remove(id);loaded.insert(id.into(),result?);Ok(())
}
fn load(store:&Store,id:&str,d:&Domain,p:&[Experiment])->Res<BTreeMap<String,Loaded>>{
    let mut loaded=BTreeMap::new();load_one(store,id,d,p,&mut loaded,&mut BTreeMap::new(),&mut BTreeSet::new(),0)?;Ok(loaded)
}
fn status_value(l:&Loaded)->Res<Value>{
    let v=&l.definition;let c=&v.core;
    Ok(json!({"schema":"idea-a9l-procedure-status-v1","procedure_id":v.procedure_id,"status":if l.valid(){"active"}else{"stale_source_or_dependency"},
        "current_valid":l.valid(),"kind":c.kind,"signature":c.signature,"signature_sha256":sha(&c.signature)?,
        "domain":c.domain,"domain_sha256":sha(&c.domain)?,"compact_ast":c.compact_ast,"expanded_ast":c.expanded_ast,
        "compact_nodes":v.proof.compact_nodes,"expanded_nodes":v.proof.expanded_nodes,
        "structural_nodes_saved":v.proof.expanded_nodes.saturating_sub(v.proof.compact_nodes),
        "substitution_proof":v.proof,"proof_sha256":sha(&v.proof)?,"record_sha256":sha(v)?,
        "exact_source_subtree":c.exact_source_subtree,"source_pins":c.source_pins,
        "direct_dependencies":c.direct_dependencies,"transitive_dependencies":c.transitive_dependencies,
        "dependency_depth":l.dependency_depth,"stale_reasons":l.stale_reasons,
        "independent_source_and_proof_replay":true,"distinct_inquiries_not_independent_human_evidence":true,
        "search_benefit_claimed":false,"human_semantics_acquired":false,"unbounded_equivalence_claimed":false,"world_commitment":false}))
}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct PromoteRequest{inquiry_ids:Vec<String>,candidate_id:String}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
struct ComposeRequest{expression:Expr}
impl Store{
    pub fn procedure_inquiries(&self)->Res<Value>{
        const CAP:usize=32;
        let ids=self.book.iter().filter_map(|(k,r)|{
            let id=k.strip_prefix("procedural-acquisition:")?;
            (r.kind=="IdeaProceduralAcquisitionInquiry"&&!id.contains(':')).then_some(id.to_owned())
        }).collect::<Vec<_>>();
        let mut rows=Vec::new();
        for id in ids.iter().take(CAP){
            let s=self.procedural_status(id)?;
            rows.push(json!({"inquiry_id":id,"operator_symbol":s["operator_symbol"],"status":s["status"],
                "current_active":s["status"]=="active"&&!s["active_policy"].is_null(),
                "behavior_id":s["active_policy"]["candidate"]["behavior_id"],"policy_version":s["active_policy"]["version"],
                "independent_source_replay":true,"human_semantics_acquired":false}));
        }
        Ok(json!({"status":"replayed_inquiry_inventory","inquiries":rows,"total_inquiries":ids.len(),"cap":CAP,
            "truncated":ids.len()>CAP,"world_commitment":false}))
    }
    pub fn procedure_list(&self)->Res<Value>{
        const CAP:usize=32;
        let ids=self.book.iter().filter_map(|(k,r)|{
            let id=k.strip_prefix("procedure-library:")?;
            (r.kind=="IdeaReusableProcedureDefinition"&&!id.contains(':')).then_some(id.to_owned())
        }).collect::<Vec<_>>();
        let p=pool()?;let d=domain(self,&p)?;let mut loaded=BTreeMap::new();let mut sources=BTreeMap::new();
        let mut rows=Vec::new();
        for id in ids.iter().take(CAP){
            load_one(self,id,&d,&p,&mut loaded,&mut sources,&mut BTreeSet::new(),0)?;
            let l=loaded.get(id).ok_or("missing replayed procedure")?;let v=&l.definition;
            rows.push(json!({"procedure_id":id,"kind":v.core.kind,"current_valid":l.valid(),
                "status":if l.valid(){"active"}else{"stale_source_or_dependency"},"signature":v.core.signature,
                "compact_ast":v.core.compact_ast,"compact_nodes":v.proof.compact_nodes,"expanded_nodes":v.proof.expanded_nodes,
                "domain_sha256":sha(&v.core.domain)?,"proof_sha256":sha(&v.proof)?}));
        }
        Ok(json!({"status":"replayed_procedure_inventory","procedures":rows,"total_procedures":ids.len(),"cap":CAP,
            "truncated":ids.len()>CAP,"search_benefit_claimed":false,"world_commitment":false}))
    }
    pub fn procedure_discover(&self,inquiry_ids:Vec<String>)->Res<Value>{
        let p=pool()?;let d=domain(self,&p)?;
        let candidates=discover(self,inquiry_ids,&d,&mut BTreeMap::new())?;
        Ok(json!({"schema":"idea-a9l-procedure-discovery-v1","status":if candidates.is_empty(){"no_repeated_exact_typed_subtree"}else{"repeated_exact_typed_subtrees"},
            "candidate_count":candidates.len(),"candidates":candidates,"domain":d,"domain_sha256":sha(&d)?,
            "distinct_current_inquiries_and_behavior_ids_required":true,"independent_source_replay":true,
            "distinct_inquiries_not_independent_human_evidence":true,"search_benefit_claimed":false,
            "human_semantics_acquired":false,"unbounded_equivalence_claimed":false,"world_commitment":false}))
    }
    pub fn procedure_promote(&mut self,request:Value)->Res<Value>{
        let q:PromoteRequest=serde_json::from_value(request)?;
        let p=pool()?;let d=domain(self,&p)?;
        let candidate=discover(self,q.inquiry_ids,&d,&mut BTreeMap::new())?.into_iter().find(|c|c.candidate_id==q.candidate_id)
            .ok_or("candidate is not an exact current replay-verified repeated subtree")?;
        let core=Core{schema:"idea-a9l-procedure-core-v1".into(),kind:Kind::Promoted,domain:d,
            signature:candidate.signature,compact_ast:candidate.typed_expression.clone(),expanded_ast:candidate.typed_expression,
            exact_source_subtree:Some(candidate.exact_source_subtree),source_pins:candidate.source_pins,direct_dependencies:vec![],transitive_dependencies:vec![]};
        let def=definition(core,&p,&BTreeMap::new())?;let id=def.procedure_id.clone();
        self.append(Book::from([(key(&id),record(&def)?)]))?;
        self.procedure_status(&id)
    }
    pub fn procedure_compose(&mut self,request:Value)->Res<Value>{
        let q:ComposeRequest=serde_json::from_value(request)?;
        if q.expression.nodes()>MAX_COMPACT_NODES||q.expression.depth()>MAX_COMPACT_DEPTH{return Err("compact wrapper exceeds bound".into())}
        let ids=q.expression.refs();if ids.is_empty()||ids.len()>MAX_DIRECT_DEPS{return Err("wrapper requires bounded existing procedure references".into())}
        let p=pool()?;let d=domain(self,&p)?;let mut loaded=BTreeMap::new();let mut sources=BTreeMap::new();
        for id in &ids{load_one(self,id,&d,&p,&mut loaded,&mut sources,&mut BTreeSet::new(),0)?;}
        if loaded.values().any(|l|!l.valid()){return Err("cannot compose with stale source/dependency".into())}
        let (direct,closure,sigs,expanded,compact,_)=pins_and_maps(&ids,&loaded)?;
        let signature=infer(&q.expression,&sigs)?;
        let expanded_ast=expand(&q.expression,&expanded)?;
        if infer(&expanded_ast,&BTreeMap::new())?!=signature{return Err("expanded type/signature mismatch".into())}
        let core=Core{schema:"idea-a9l-procedure-core-v1".into(),kind:Kind::Wrapper,domain:d,
            signature,compact_ast:q.expression,expanded_ast,exact_source_subtree:None,source_pins:vec![],
            direct_dependencies:direct,transitive_dependencies:closure};
        let def=definition(core,&p,&compact)?;let id=def.procedure_id.clone();
        self.append(Book::from([(key(&id),record(&def)?)]))?;
        self.procedure_status(&id)
    }
    pub fn procedure_status(&self,id:&str)->Res<Value>{
        let p=pool()?;let d=domain(self,&p)?;let loaded=load(self,id,&d,&p)?;
        status_value(loaded.get(id).ok_or("missing loaded procedure")?)
    }
}

fn receipt(store:&Store,id:&str,request:&Value)->Res<Value>{
    let w=World::decode(request)?;
    let p=pool()?;let d=domain(store,&p)?;let loaded=load(store,id,&d,&p)?;
    let l=loaded.get(id).ok_or("missing loaded procedure")?;let def=&l.definition;let c=&def.core;
    let status=if !w.complete_membership{"abstain_incomplete_membership"}
        else if !w.in_domain(){"abstain_outside_verified_finite_domain"}
        else if !l.valid(){"abstain_stale_source_or_dependency"}
        else{"conditional_bounded_procedure_result"};
    let mut direct=0;let mut independent=0;
    let result=if status=="conditional_bounded_procedure_result"{
        let refs=loaded.iter().filter(|(k,_)|k.as_str()!=id).map(|(k,l)|(k.clone(),l.definition.core.compact_ast.clone())).collect::<BTreeMap<_,_>>();
        let a=eval_direct(&c.compact_ast,&w,&refs,&mut direct)?;
        let b=mask_value(eval_mask(&c.expanded_ast,w.masks()?,&mut independent)?,&w);
        if a!=b{return Err("independent exact-world substitution execution mismatch".into())}Some(a)
    }else{None};
    let answer=result.as_ref().and_then(|v|match v{TypedValue::Bool{value}=>Some(*value),_=>None});
    Ok(json!({"schema":"idea-a9l-procedure-apply-v1","procedure_id":id,"status":status,"current_valid":l.valid(),
        "result":result,"answer":answer,"request_sha256":sha(request)?,"canonical_world":w,"canonical_world_sha256":sha(&w)?,
        "domain":d,"domain_sha256":sha(&d)?,"signature":c.signature,"signature_sha256":sha(&c.signature)?,
        "compact_ast_sha256":def.proof.compact_ast_sha256,"expanded_ast_sha256":def.proof.expanded_ast_sha256,
        "record_sha256":sha(def)?,"substitution_proof_sha256":sha(&def.proof)?,
        "source_pins_sha256":def.proof.source_pins_sha256,"dependency_closure_sha256":def.proof.dependency_closure_sha256,
        "finite_result_values_sha256":def.proof.finite_result_values_sha256,
        "compact_nodes":def.proof.compact_nodes,"expanded_nodes":def.proof.expanded_nodes,
        "direct_execution_steps":direct,"independent_execution_steps":independent,
        "independent_exact_world_substitution_checked":status=="conditional_bounded_procedure_result","stale_reasons":l.stale_reasons,
        "search_benefit_claimed":false,"human_semantics_acquired":false,"unbounded_equivalence_claimed":false,"world_commitment":false,"asserted_world_fact":false}))
}
impl Store{
    pub fn procedure_apply(&self,id:&str,world:Value)->Res<Value>{receipt(self,id,&world)}
    pub fn procedure_verify(&self,id:&str,world:Value,prior:Value)->Res<Value>{
        let current=receipt(self,id,&world)?;
        if current!=prior{return Err("procedure receipt, request, domain or current source/dependency replay mismatch".into())}
        Ok(json!({"status":"verified_exact_current_bounded_procedure_receipt","verified":true,
            "prediction_checked":current["status"]=="conditional_bounded_procedure_result","result":current["result"],"answer":current["answer"],
            "procedure_id":id,"domain_sha256":current["domain_sha256"],"receipt_sha256":sha(&prior)?,
            "search_benefit_claimed":false,"human_semantics_acquired":false,"unbounded_equivalence_claimed":false,"world_commitment":false}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use std::{fs,path::PathBuf};
    fn spec(symbol:&str)->Value{json!({"schema":"idea-a9j-procedural-spec-v1","operator_symbol":symbol,
        "closed_grammar_domain_attested":true,"operational_domain":"finite_complete_set_world_1_to_4_v1",
        "grammar_version":"a9j-complete-two-literal-set-grammar-v1"})}
    fn w4()->Value{json!({"universe":["e-d","e-b","e-a","e-c"],"restrictor":["e-b","e-a"],
        "scope":["e-a"],"complete_membership":true})}
    fn w5()->Value{let mut w=w4();w["universe"].as_array_mut().unwrap().push(json!("e-e"));w}
    fn variable(v:&str)->Value{json!({"op":"variable","var":v})}
    fn reference(id:&str)->Value{json!({"op":"ref","id":id})}
    fn cardinality(s:Value)->Value{json!({"op":"cardinality","set":s})}
    fn difference(a:Value,b:Value)->Value{json!({"op":"difference","left":a,"right":b})}
    fn gt(a:Value,n:u8)->Value{json!({"op":"greater_than","left":a,"right":{"op":"constant","value":n}})}
    fn p_expr(set_id:&str)->Value{
        // R = (R intersect S) union (R difference S), exact promoted Set
        // reference for the first term. This is P=|R|>1.
        gt(cardinality(json!({"op":"union","left":reference(set_id),"right":difference(variable("restrictor"),variable("scope"))})),1)
    }
    fn q_expr(p_id:&str)->Value{
        // Q=P AND NOT(|U\R|>2); agrees in size1..4 and not at size5.
        json!({"op":"and","left":reference(p_id),"right":{"op":"not","arg":gt(cardinality(difference(variable("universe"),variable("restrictor"))),2)}})
    }
    fn candidate<'a>(r:&'a Value,ty:&str,op:&str)->&'a Value{
        r["candidates"].as_array().unwrap().iter().find(|c|
            c["signature"]["return_type"]==ty&&c["exact_source_subtree"]["op"]==op&&
            if op=="cardinality"{c["exact_source_subtree"]["set"]["op"]=="intersection"}
            else{c["exact_source_subtree"]["left"]=="restrictor"&&c["exact_source_subtree"]["right"]=="scope"}
        ).expect("shared exact typed intersection subtree")
    }
    fn caller(id:&str)->Value{json!({"kind":"caller_attested","measurement_id":id,"complete_world_attested":true})}
    #[test]fn typed_parser_proper_subtree_and_invalid_signatures(){
        let atom=json!({"op":"greater_than","left":{"op":"cardinality","set":{"op":"variable","var":"restrictor"}},"right":{"op":"constant","value":1}});
        let source=json!({"op":"literal","literal":{"op":"atom","atom":atom}});
        let entire=source_expr(&source).unwrap();let mut occurrences=Vec::new();walk_source(&source,"",&mut occurrences).unwrap();
        assert!(occurrences.iter().any(|(path,node)|path=="/literal/atom"&&source_expr(node).unwrap()==entire));
        // Actual discover/make_pin skip the entire translated program, even
        // when transparent literal/atom wrappers yield a nonempty raw path.
        assert!(occurrences.iter().any(|(_,node)|source_expr(node).unwrap()!=entire));
        assert!(occurrences.iter().all(|(_,v)|meaningful(v)));
        let bad:Expr=serde_json::from_value(json!({"op":"cardinality","set":{"op":"constant","value":1}})).unwrap();
        assert!(infer(&bad,&BTreeMap::new()).is_err());
        let bad:Expr=serde_json::from_value(json!({"op":"constant","value":3})).unwrap();assert!(infer(&bad,&BTreeMap::new()).is_err());
        let bad:Expr=serde_json::from_value(json!({"op":"ref","id":"proc-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"})).unwrap();
        assert!(infer(&bad,&BTreeMap::new()).is_err());
        assert_eq!(infer(&entire,&BTreeMap::new()).unwrap(),Signature{return_type:Ty::Bool,free_world_sets:vec![Var::Restrictor]});
    }
    #[test]fn authored_domain_guardrail_direct_340_worlds_and_size_five_counterexample(){
        let p:Expr=serde_json::from_value(gt(cardinality(variable("restrictor")),1)).unwrap();
        let q:Expr=serde_json::from_value(json!({"op":"and","left":p,
            "right":{"op":"not","arg":gt(cardinality(difference(variable("universe"),variable("restrictor"))),2)}})).unwrap();
        for e in pool().unwrap(){
            let a=eval_direct(&p,&e.world,&BTreeMap::new(),&mut 0).unwrap();
            let b=eval_direct(&q,&e.world,&BTreeMap::new(),&mut 0).unwrap();assert_eq!(a,b);
            assert_eq!(a,mask_value(eval_mask(&p,e.world.masks().unwrap(),&mut 0).unwrap(),&e.world));
            assert_eq!(b,mask_value(eval_mask(&q,e.world.masks().unwrap(),&mut 0).unwrap(),&e.world));
        }
        let outside=World::decode(&w5()).unwrap();assert!(!outside.in_domain());
        // This is a deliberately authored counterexample, not an API proof
        // or a claim that the size-1..4 class can be reused at size 5.
        assert_eq!(eval_direct(&p,&outside,&BTreeMap::new(),&mut 0).unwrap(),TypedValue::Bool{value:true});
        assert_eq!(eval_direct(&q,&outside,&BTreeMap::new(),&mut 0).unwrap(),TypedValue::Bool{value:false});
        assert!(outside.masks().is_err());
    }
    struct Temp(PathBuf);
    impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
    #[test]fn actual_repeated_typed_procedures_wrapper_cold_replay_and_transitive_staleness(){
        let mut bytes=[0u8;12];getrandom::fill(&mut bytes).unwrap();
        let path=std::env::temp_dir().join(format!("idea-library-{:x?}",bytes).replace(['[',']',' ',','],""));
        fs::create_dir(&path).unwrap();let temp=Temp(path);let db=temp.0.join("idea.grafeo");
        let mut s=Store::open(&db).unwrap();
        assert_eq!(s.procedural_simulate("lab-a",spec("opaque-library-a"),"two_pass_and_failure").unwrap()["activated"],true);
        assert_eq!(s.procedural_simulate("lab-b",spec("opaque-library-b"),"both_overlap_and_external_scope").unwrap()["activated"],true);
        let ids=vec!["lab-a".into(),"lab-b".into()];
        assert!(s.procedure_discover(vec!["lab-a".into(),"lab-a".into()]).is_err());
        assert_eq!(s.procedure_inquiries().unwrap()["total_inquiries"],2);
        let discovered=s.procedure_discover(ids.clone()).unwrap();
        let set_c=candidate(&discovered,"set","intersection");
        let nat_c=candidate(&discovered,"nat","cardinality");
        assert_eq!(set_c["distinct_inquiries"],2);assert_eq!(set_c["distinct_behaviors"],2);
        assert_eq!(nat_c["distinct_behaviors"],2);
        assert!(s.procedure_promote(json!({"inquiry_ids":ids,"candidate_id":"not-a-current-candidate"})).is_err());
        let set_def=s.procedure_promote(json!({"inquiry_ids":ids,"candidate_id":set_c["candidate_id"]})).unwrap();
        let nat_def=s.procedure_promote(json!({"inquiry_ids":ids,"candidate_id":nat_c["candidate_id"]})).unwrap();
        let set_id=set_def["procedure_id"].as_str().unwrap().to_owned();let nat_id=nat_def["procedure_id"].as_str().unwrap().to_owned();
        assert_eq!(set_def["signature"]["return_type"],"set");assert_eq!(nat_def["signature"]["return_type"],"nat");
        assert_eq!(s.procedure_apply(&set_id,w4()).unwrap()["result"],json!({"type":"set","members":["e-a"]}));
        assert_eq!(s.procedure_apply(&nat_id,w4()).unwrap()["result"],json!({"type":"nat","value":1}));
        assert!(s.procedure_compose(json!({"expression":variable("restrictor")})).is_err());
        assert!(s.procedure_compose(json!({"expression":reference("proc-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")})).is_err());
        let p=s.procedure_compose(json!({"expression":p_expr(&set_id)})).unwrap();
        let p_id=p["procedure_id"].as_str().unwrap().to_owned();
        assert!(s.procedure_compose(json!({"expression":cardinality(reference(&p_id))})).is_err());
        let q=s.procedure_compose(json!({"expression":q_expr(&p_id)})).unwrap();let q_id=q["procedure_id"].as_str().unwrap().to_owned();
        assert_eq!(q["transitive_dependencies"].as_array().unwrap().len(),2);
        assert_eq!(p["substitution_proof"]["finite_result_values_sha256"],q["substitution_proof"]["finite_result_values_sha256"]);
        assert_eq!(q["substitution_proof"]["worlds_checked"],340);
        assert!(p["expanded_nodes"].as_u64().unwrap()>p["compact_nodes"].as_u64().unwrap());
        assert!(q["expanded_nodes"].as_u64().unwrap()>q["compact_nodes"].as_u64().unwrap());
        assert_eq!(q["search_benefit_claimed"],false);
        let original=s.procedure_apply(&q_id,w4()).unwrap();assert_eq!(original["answer"],true);
        assert_eq!(s.procedure_apply(&p_id,w4()).unwrap()["answer"],true);
        assert_eq!(s.procedure_verify(&q_id,w4(),original.clone()).unwrap()["verified"],true);
        for id in [&set_id,&nat_id,&p_id,&q_id]{
            let withheld=s.procedure_apply(id,w5()).unwrap();
            assert_eq!(withheld["status"],"abstain_outside_verified_finite_domain");assert_eq!(withheld["result"],Value::Null);
        }
        let outside=World::decode(&w5()).unwrap();
        let p_ast:Expr=serde_json::from_value(p["expanded_ast"].clone()).unwrap();
        let q_ast:Expr=serde_json::from_value(q["expanded_ast"].clone()).unwrap();
        assert_eq!(eval_direct(&p_ast,&outside,&BTreeMap::new(),&mut 0).unwrap(),TypedValue::Bool{value:true});
        assert_eq!(eval_direct(&q_ast,&outside,&BTreeMap::new(),&mut 0).unwrap(),TypedValue::Bool{value:false});
        let mut forged=original.clone();forged["answer"]=json!(false);
        assert!(s.procedure_verify(&q_id,w4(),forged).is_err());
        let list=s.procedure_list().unwrap();assert_eq!(list["total_procedures"],4);
        assert!(list["procedures"].as_array().unwrap().iter().all(|p|p["current_valid"]==true));
        let initial=s.procedure_status(&q_id).unwrap();s.close().unwrap();
        let mut s=Store::open(&db).unwrap();assert_eq!(s.procedure_status(&q_id).unwrap(),initial);
        assert_eq!(s.procedure_apply(&q_id,w4()).unwrap(),original);
        // New unknown source observation stales ALL transitive dependents,
        // even though it doesn't eliminate any additional behavior.
        s.procedural_challenge("lab-a",json!({"world":w4(),"truth":null,"source":caller("library-source-unknown"),"supersedes":null})).unwrap();
        for id in [&set_id,&nat_id,&p_id,&q_id]{
            let st=s.procedure_status(id).unwrap();assert_eq!(st["current_valid"],false);
            assert_eq!(s.procedure_apply(id,w4()).unwrap()["status"],"abstain_stale_source_or_dependency");
        }
        assert!(s.procedure_verify(&q_id,w4(),original).is_err());
        assert!(s.procedure_compose(json!({"expression":reference(&p_id)})).is_err());
        assert!(s.procedure_discover(ids.clone()).is_err());
        let h=s.procedural_measurement_history("lab-a").unwrap();
        let old=h["measurements"].as_array().unwrap().iter().find(|m|m["measurement_id"]=="library-source-unknown").unwrap()["observation_key"].clone();
        // Controller two-pass-and-failure is false in this authored world.
        s.procedural_challenge("lab-a",json!({"world":w4(),"truth":false,"source":caller("library-source-correction"),"supersedes":old})).unwrap();
        assert_eq!(s.procedural_activate("lab-a").unwrap()["active_policy"]["version"],1);
        // Reacquired same behavior is still a different source policy version.
        assert_eq!(s.procedure_status(&q_id).unwrap()["current_valid"],false);
        let newer=s.procedure_discover(ids.clone()).unwrap();
        let new_c=candidate(&newer,"set","intersection");
        let newer_def=s.procedure_promote(json!({"inquiry_ids":ids,"candidate_id":new_c["candidate_id"]})).unwrap();
        assert_ne!(newer_def["procedure_id"],set_id);assert_eq!(newer_def["current_valid"],true);
        let stale=s.procedure_status(&q_id).unwrap();s.close().unwrap();
        let s=Store::open(&db).unwrap();assert_eq!(s.procedure_status(&q_id).unwrap(),stale);
        assert_eq!(s.procedure_apply(&q_id,w4()).unwrap()["answer"],Value::Null);s.close().unwrap();
    }
}

// A9x: use the actual current proof-linked definition and exact direct
// substitution / independently expanded mask execution on every world.
impl Store {
    pub(super) fn a9x_replay_a9l_table(&self,id:&str)->Res<(String,Vec<(usize,usize,bool)>)>{
        let p=pool()?;let d=domain(self,&p)?;let loaded=load(self,id,&d,&p)?;
        let l=loaded.get(id).ok_or("A9x missing procedure")?;
        let def=&l.definition;let c=&def.core;
        if !l.valid()||c.signature.return_type!=Ty::Bool{return Err("A9x requires current valid Boolean procedure".into())}
        let refs=loaded.iter().filter(|(k,_)|k.as_str()!=id).map(|(k,l)|(k.clone(),l.definition.core.compact_ast.clone())).collect::<BTreeMap<_,_>>();
        let mut rows=Vec::with_capacity(POOL_COUNT);let mut exact=Vec::with_capacity(POOL_COUNT);
        for e in &p{
            super::a10_work::truth(2)?;
            let w=&e.world;let mut direct=0;let mut independent=0;
            let a=eval_direct(&c.compact_ast,w,&refs,&mut direct)?;
            let b=mask_value(eval_mask(&c.expanded_ast,w.masks()?,&mut independent)?,w);
            if a!=b{return Err("A9x A9l independent execution mismatch".into())}
            let answer=bool_value(a)?;let [u,r,s]=w.masks()?;
            let sig=[(u&!(r|s)).count_ones(),(r&!s).count_ones(),(s&!r).count_ones(),(r&s).count_ones()];
            rows.push((r.count_ones()as usize,(r&s).count_ones()as usize,answer));
            exact.push((e.id.clone(),sig,answer));
        }
        if rows.len()!=POOL_COUNT{return Err("A9x A9l incomplete finite world inventory".into())}
        Ok((sha(&json!({"kind":"a9x_a9l_exact_current_table_v1","id":id,"domain":d,"definition":def,"all_worlds":exact}))?,rows))
    }
}
