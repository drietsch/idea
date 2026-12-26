//! Prospective bounded interval-factor semantics. This is a staged pure Rust
//! crate, NOT an actual Store/A8 integration. The future adapter must derive
//! every VerifiedScope and SourceModel from independently replayed live pins.
//! Points and interval programs are different types. There is intentionally
//! no word-to-program conversion or lexical event dictionary.
use serde::{Deserialize,Serialize};
use std::collections::{BTreeMap,BTreeSet};

pub type CoreResult<T> = Result<T,String>;
pub type Phrase = Vec<String>;
pub type Signature = Vec<u8>;
pub const MAX_MODELS:usize=4096;
pub const MAX_OPERATORS:usize=32;
pub const MAX_MEASUREMENTS:usize=64;
pub const MAX_BATCH:usize=4096;
const MAX_TOKENS:usize=16;
const MAX_RAW_BYTES:usize=1024;
const MAX_ALIASES:usize=128;
const MAX_HITS:usize=256;
const MAX_TRANSITIONS:usize=32;

// Mirrors of actual A9y raw model and A9x Operator wires. The adapter may
// translate typed fields, or compare exact serialized values after live pins
// are verified; these types never authenticate proof/observation history.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub struct SourceShape {
    pub prefix0:Phrase,pub suffix0:Phrase,pub prefix1:Phrase,pub suffix1:Phrase,
    pub tail:Phrase,pub swap:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub struct PointCandidate { pub mask:[i8;3],pub operator_id:String }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub struct SourceModel {
    pub shape:SourceShape,pub q:Vec<(Phrase,String)>,pub t:Vec<(Phrase,[i8;3])>,
    pub source_raw_candidates:Vec<PointCandidate>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub struct Operator {pub id:String,pub evidence_id:String,pub table:Vec<bool>}
fn operator_map(ops:&[Operator])->CoreResult<BTreeMap<&str,&Operator>>{
    if ops.is_empty()||ops.len()>MAX_OPERATORS{return Err("A9z operator bound".into())}
    let mut m=BTreeMap::new();
    for op in ops{
        if op.id.is_empty()||op.evidence_id.is_empty()||op.table.len()!=14||m.insert(op.id.as_str(),op).is_some(){
            return Err("A9z raw operator identity/evidence/table invalid".into())
        }
    }
    Ok(m)
}

#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
pub enum AnchorKind {Class,Place,Interval}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub struct Alias {
    pub phrase:String,pub kind:AnchorKind,pub identity:String,pub evidence_id:String,
    /// Only interval aliases have endpoints; exact pair (a,b], not durations.
    pub endpoints:Option<[u8;2]>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub struct Hit {pub alias:Alias,pub token_span:[usize;2],pub byte_span:[usize;2]}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct BoundFrame {
    pub before_class:Phrase,pub between_class_place:Phrase,pub tail:Phrase,
    pub class_id:String,pub place_id:String,pub interval_id:String,pub endpoints:[u8;2],
    pub class_alias:Alias,pub place_alias:Alias,pub interval_alias:Alias,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct BindingInventory {pub hits:Vec<Hit>,pub bindings:Vec<BoundFrame>,pub refusal:Option<String>}
fn tokens(raw:&str,bound:usize)->CoreResult<Vec<(&str,[usize;2])>>{
    if raw.is_empty()||raw.len()>MAX_RAW_BYTES{return Err("A9z raw input byte bound".into())}
    let mut out=vec![]; let mut word=None;
    for(i,c)in raw.char_indices(){
        if c.is_alphanumeric()||c=='_'{if word.is_none(){word=Some(i)};continue}
        if let Some(start)=word.take(){out.push((&raw[start..i],[start,i]))}
        if !c.is_whitespace(){let end=i+c.len_utf8();out.push((&raw[i..end],[i,end]))}
    }
    if let Some(start)=word{out.push((&raw[start..],[start,raw.len()]))}
    if out.is_empty()||out.len()>bound{return Err("A9z raw token bound".into())}
    Ok(out)
}
pub fn binding_inventory(raw:&str,aliases:&[Alias])->CoreResult<BindingInventory>{
    let tok=tokens(raw,MAX_TOKENS)?;
    if aliases.is_empty()||aliases.len()>MAX_ALIASES{return Err("A9z alias inventory bound".into())}
    let mut hits=vec![];let mut unique=BTreeSet::new();
    for a in aliases{
        if a.identity.is_empty()||a.evidence_id.is_empty()||!unique.insert(a.clone())||
           !match (a.kind,a.endpoints){(AnchorKind::Interval,Some([lo,hi]))=>lo<hi&&hi<=20,(AnchorKind::Class|AnchorKind::Place,None)=>true,_=>false}{
            return Err("A9z invalid or duplicate grounded alias".into())
        }
        let at=tokens(&a.phrase,128)?;
        if at.len()>tok.len(){continue}
        for i in 0..=tok.len()-at.len(){
            let end=i+at.len();
            if tok[i..end].iter().map(|t|t.0).eq(at.iter().map(|t|t.0)){
                if hits.len()>=MAX_HITS{return Err("A9z alias hit cap".into())}
                hits.push(Hit{alias:a.clone(),token_span:[i,end],byte_span:[tok[i].1[0],tok[end-1].1[1]]});
            }
        }
    }
    hits.sort();
    let count=|kind|hits.iter().filter(|h|h.alias.kind==kind).count();
    let product=count(AnchorKind::Class).checked_mul(count(AnchorKind::Place))
        .and_then(|n|n.checked_mul(count(AnchorKind::Interval))).ok_or("A9z binding product overflow")?;
    if product>MAX_MODELS{return Err("A9z complete binding product cap".into())}
    let mut bindings=vec![];
    // Full product of the alias hits, with positional grammar, exact suffix
    // and no overlap. Extra hits are still withheld even if one valid cover.
    for c in hits.iter().filter(|h|h.alias.kind==AnchorKind::Class){
        for p in hits.iter().filter(|h|h.alias.kind==AnchorKind::Place){
            for i in hits.iter().filter(|h|h.alias.kind==AnchorKind::Interval){
                if c.token_span[1]>p.token_span[0]||p.token_span[1]>i.token_span[0]||
                   c.alias.identity==p.alias.identity||c.alias.identity==i.alias.identity||p.alias.identity==i.alias.identity{continue}
                let literal=|a:usize,b:usize|tok[a..b].iter().map(|t|t.0.to_string()).collect::<Phrase>();
                let left=literal(0,c.token_span[0]);let middle=literal(c.token_span[1],p.token_span[0]);
                let suffix=literal(p.token_span[1],i.token_span[0]);let tail=literal(i.token_span[1],tok.len());
                if left.is_empty()||middle.is_empty()||suffix!=["during","the"]||tail!=["?"]{continue}
                if bindings.len()>=MAX_MODELS{return Err("A9z complete binding product cap".into())}
                bindings.push(BoundFrame{before_class:left,between_class_place:middle,tail,class_id:c.alias.identity.clone(),place_id:p.alias.identity.clone(),interval_id:i.alias.identity.clone(),endpoints:i.alias.endpoints.unwrap(),class_alias:c.alias.clone(),place_alias:p.alias.clone(),interval_alias:i.alias.clone()});
            }
        }
    }
    let refusal=(hits.len()!=3||bindings.len()!=1).then_some("ambiguous_missing_or_extra_alias_cover".into());
    Ok(BindingInventory{hits,bindings,refusal})
}
impl BindingInventory{
    pub fn exact(&self)->CoreResult<&BoundFrame>{
        if self.refusal.is_some()||self.hits.len()!=3||self.bindings.len()!=1{return Err("A9z unresolved raw alias cover".into())}
        Ok(&self.bindings[0])
    }
}

/// Direction code is derived from actual observed transition sites relative
/// to the queried place: Away=false, Toward=true. No lexical ties.
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
pub enum Direction {Away,Toward}
impl Direction{fn from_toward(x:bool)->Self{if x{Self::Toward}else{Self::Away}}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub struct IntervalProgram { pub steps:Vec<Direction> }
impl IntervalProgram{
    fn checked(&self)->CoreResult<()> {
        if self.steps.is_empty()||self.steps.len()>2{return Err("A9z interval program AST length".into())}
        Ok(())
    }
}
/// Exactly six raw ASTs, lexicographic direction ordering, lengths 1 then 2.
pub fn interval_programs()->Vec<IntervalProgram>{
    let dirs=[Direction::Away,Direction::Toward];
    let mut out=dirs.iter().map(|&a|IntervalProgram{steps:vec![a]}).collect::<Vec<_>>();
    for a in dirs {for b in dirs {out.push(IntervalProgram{steps:vec![a,b]})}}
    out
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct DirectedWitness {pub id:String,pub record_id:usize,pub time:u8,pub toward:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct CoveragePin {pub id:String,pub record_id:usize,pub start:u8,pub end:u8,pub witness_ids:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct VerifiedIntervalObject {
    pub object_id:String,pub member:bool,pub witnesses:Vec<DirectedWitness>,pub coverage:Option<CoveragePin>,
}
/// Must be composed only from replayed evidence adapter object_views. Scope pin
/// identifies the authenticated manifest, records and current evidence revision.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct VerifiedScope {
    pub scope_pin:String,pub class_id:String,pub place_id:String,pub interval_id:String,
    pub start:u8,pub end:u8,pub objects:Vec<VerifiedIntervalObject>,
}
fn validate_object(o:&VerifiedIntervalObject,a:u8,b:u8)->CoreResult<()> {
    if o.object_id.is_empty()||o.witnesses.len()>MAX_TRANSITIONS||a>=b||b>20{return Err("A9z verified object/scope bound".into())}
    let mut seen=BTreeSet::new();let mut rec=BTreeSet::new();let mut last=a;
    for w in &o.witnesses{
        if w.id.is_empty()||!seen.insert(w.id.as_str())||!rec.insert(w.record_id)||w.time<=last||w.time>b{
            return Err("A9z duplicate/outside/unordered projected witness".into())
        }
        last=w.time;
    }
    if o.witnesses.windows(2).any(|w|w[0].toward==w[1].toward && w[1].time==w[0].time+1){
        return Err("A9z impossible successive partial directions".into())
    }
    if let Some(c)=&o.coverage{
        if o.witnesses.windows(2).any(|w|w[0].toward==w[1].toward){
            return Err("A9z complete two-site log must alternate directions".into())
        }
        if c.id.is_empty()||(c.start,c.end)!=(a,b)||seen.contains(c.id.as_str())||rec.contains(&c.record_id)||
           c.witness_ids.iter().map(String::as_str).ne(o.witnesses.iter().map(|w|w.id.as_str())){
            return Err("A9z coverage does not match exact scope/witness inventory".into())
        }
    }
    Ok(())
}
pub fn validate_scope(s:&VerifiedScope)->CoreResult<()> {
    if s.scope_pin.is_empty()||s.class_id.is_empty()||s.place_id.is_empty()||s.interval_id.is_empty()||
       s.start>=s.end||s.end>20||s.objects.is_empty()||s.objects.len()>4{
        return Err("A9z projection scope bound".into())
    }
    let mut ids=BTreeSet::new();let mut records=BTreeSet::new();let mut evidence=BTreeSet::new();
    for o in &s.objects {
        if !ids.insert(o.object_id.as_str()){return Err("A9z duplicate object".into())}
        validate_object(o,s.start,s.end)?;
        for w in &o.witnesses{
            if !records.insert(w.record_id)||!evidence.insert(w.id.as_str()){return Err("A9z duplicate cross-object witness pin".into())}
        }
        if let Some(c)=&o.coverage{
            if !records.insert(c.record_id)||!evidence.insert(c.id.as_str()){return Err("A9z reused coverage pin".into())}
        }
    }
    Ok(())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct MemberResult {
    pub object_id:String,pub value:Option<bool>,
    pub supporting_witnesses:Vec<String>,pub supporting_coverage:Option<String>,
}
pub fn interval_predicate(p:&IntervalProgram,o:&VerifiedIntervalObject,a:u8,b:u8)->CoreResult<MemberResult>{
    p.checked()?;validate_object(o,a,b)?;
    let mut supports=vec![];let mut j=0;
    for w in &o.witnesses {
        if Direction::from_toward(w.toward)==p.steps[j]{
            supports.push(w.id.clone());j+=1;
            if j==p.steps.len(){return Ok(MemberResult{object_id:o.object_id.clone(),value:Some(true),supporting_witnesses:supports,supporting_coverage:None})}
        }
    }
    // With no matching ordered subsequence, only exact complete coverage may
    // conclude false. Partial matched IDs can be reported but never negative.
    Ok(MemberResult{object_id:o.object_id.clone(),value:o.coverage.as_ref().map(|_|false),
        supporting_witnesses:o.witnesses.iter().map(|w|w.id.clone()).collect(),
        supporting_coverage:o.coverage.as_ref().map(|c|c.id.clone())})
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct CountCompletion {
    pub restrictor:usize,pub known_true:usize,pub unknown:usize,pub possible_counts:Vec<usize>,
    pub outcomes:Vec<bool>,pub answer:Option<bool>,
}
pub fn quantified_completion(op:&Operator,r:usize,k:usize,u:usize)->CoreResult<CountCompletion>{
    if op.id.is_empty()||op.evidence_id.is_empty()||op.table.len()!=14{return Err("A9z count operator invalid".into())}
    if r==0 && (k!=0||u!=0){return Err("A9z inconsistent empty restrictor".into())}
    if r==0{return Ok(CountCompletion{restrictor:0,known_true:k,unknown:u,possible_counts:vec![],outcomes:vec![],answer:None})}
    if r>4||k>r||u>r-k{return Err("A9z count completion out of domain".into())}
    let counts=(k..=k+u).collect::<Vec<_>>();
    let outcomes=counts.iter().map(|&n|op.table[(r-1)*(r+2)/2+n]).collect::<Vec<_>>();
    let answer=outcomes.iter().all(|&x|x==outcomes[0]).then_some(outcomes[0]);
    Ok(CountCompletion{restrictor:r,known_true:k,unknown:u,possible_counts:counts,outcomes,answer})
}

fn check_model(m:&SourceModel,ops:&BTreeMap<&str,&Operator>)->CoreResult<()> {
    // All authenticated point model alternatives are kept. This interval pilot
    // refuses unsupported swapped roles instead of quietly skipping them.
    if m.shape.swap||m.source_raw_candidates.len()!=3||
       m.q.is_empty()||m.t.is_empty()||m.q.len()>4||m.t.len()>4||
       [&m.shape.prefix0,&m.shape.suffix0,&m.shape.prefix1,&m.shape.suffix1,&m.shape.tail].iter()
           .any(|s|s.len()>MAX_TOKENS||s.iter().any(|t|t.is_empty()))||
       m.q.windows(2).any(|p|p[0].0>=p[1].0)||m.t.windows(2).any(|p|p[0].0>=p[1].0)||
       m.q.iter().any(|(s,id)|s.is_empty()||s.len()>MAX_TOKENS||s.iter().any(String::is_empty)||!ops.contains_key(id.as_str()))||
       m.t.iter().any(|(s,v)|s.is_empty()||s.len()>MAX_TOKENS||s.iter().any(String::is_empty)||v.iter().any(|x|!(-1..=1).contains(x)))||
       m.source_raw_candidates.iter().any(|c|!ops.contains_key(c.operator_id.as_str())||c.mask.iter().any(|x|!(-1..=1).contains(x))){
        return Err("A9z unsupported or stale source point model".into())
    }
    Ok(())
}
fn middle(r:&Phrase,p:&Phrase,s:&Phrase)->Option<Phrase>{
    if r.len()<=p.len()+s.len()||!r.starts_with(p)||!r.ends_with(s){return None}
    Some(r[p.len()..r.len()-s.len()].to_vec())
}
fn phrases(m:&SourceModel,f:&BoundFrame)->Option<(Phrase,Phrase)>{
    if m.shape.tail!=f.tail||m.shape.swap{return None}
    let q=middle(&f.before_class,&m.shape.prefix0,&m.shape.suffix0)?;
    let t=middle(&f.between_class_place,&m.shape.prefix1,&m.shape.suffix1)?;
    Some((q,t))
}
fn lookup<T:Clone>(pairs:&[(Phrase,T)],key:&Phrase)->Option<T>{
    pairs.binary_search_by(|(x,_)|x.cmp(key)).ok().map(|i|pairs[i].1.clone())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub struct Hypothesis {
    pub source_model_index:usize,
    pub training_operator_id:String,
    pub interval_phrase:Phrase,
    pub program:IntervalProgram,
}
/// Exactly one proposed new interval-typed factor per authenticated model.
/// No conversion from prior point masks; every one of six raw ASTs is proposed
/// for every compatible model. Incompatible alternatives block whole authority.
pub fn hypotheses(models:&[SourceModel],frame:&BoundFrame,operators:&[Operator])->CoreResult<Vec<Hypothesis>>{
    if models.is_empty()||models.len().checked_mul(6).is_none_or(|n|n>MAX_MODELS){return Err("A9z full new factor product bound".into())}
    let ops=operator_map(operators)?;
    let mut out=vec![];
    for (source_model_index,m) in models.iter().enumerate(){
        check_model(m,&ops)?;
        let(q,t)=phrases(m,frame).ok_or("A9z retained source scaffold mismatch")?;
        let training_operator_id=lookup(&m.q,&q).ok_or("A9z unknown count factor in source")?;
        if lookup(&m.t,&t).is_some(){return Err("A9z pilot interval phrase must be novel to point factor inventory".into())}
        for program in interval_programs(){
            out.push(Hypothesis{source_model_index,training_operator_id:training_operator_id.clone(),interval_phrase:t.clone(),program});
        }
    }
    Ok(out)
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Interpretation {
    pub hypothesis:Hypothesis,
    pub q_phrase:Option<Phrase>,pub t_phrase:Option<Phrase>,
    pub operator_id:Option<String>,pub operator_evidence_id:Option<String>,
    pub refusal:Option<String>,
}
pub fn interpretation_inventory(models:&[SourceModel],alive:&[Hypothesis],frame:&BoundFrame,operators:&[Operator])->CoreResult<Vec<Interpretation>>{
    if models.is_empty()||models.len()>MAX_MODELS||alive.is_empty()||alive.len()>MAX_MODELS{return Err("A9z retained model/interpretation bound".into())}
    let ops=operator_map(operators)?;
    for m in models{check_model(m,&ops)?}
    let mut unique=BTreeSet::new();let mut out=vec![];
    for h in alive{
        h.program.checked()?;
        if h.interval_phrase.is_empty()||!ops.contains_key(h.training_operator_id.as_str())||!unique.insert(h){
            return Err("A9z malformed or duplicate raw active hypothesis".into())
        }
        let m=models.get(h.source_model_index).ok_or("A9z unknown source model index")?;
        // Ensure exact old raw ID is still present in the authenticated model.
        if !m.q.iter().any(|(_,id)|id==&h.training_operator_id){return Err("A9z training operator no longer in source model".into())}
        let mut i=Interpretation{hypothesis:h.clone(),q_phrase:None,t_phrase:None,operator_id:None,operator_evidence_id:None,refusal:None};
        if let Some((q,t))=phrases(m,frame){
            let op=lookup(&m.q,&q);
            if t!=h.interval_phrase{
                i.refusal=Some("unknown_interval_factor".into())
            }else if let Some(id)=op{
                i.operator_evidence_id=Some(ops[id.as_str()].evidence_id.clone());
                i.operator_id=Some(id);
            }else{i.refusal=Some("unknown_count_factor".into())}
            i.q_phrase=Some(q);i.t_phrase=Some(t);
        }else{i.refusal=Some("literal_scaffold_mismatch".into())}
        out.push(i);
    }
    Ok(out)
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct InterpretationEvaluation {
    pub interpretation:Interpretation,
    pub members:Vec<MemberResult>,
    pub completion:Option<CountCompletion>,
    pub answer:Option<bool>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct ScopeEvaluation {
    pub scope_pin:String,
    pub interpretation_evaluations:Vec<InterpretationEvaluation>,
    pub answer:Option<bool>,
}
/// Assumes actual Store/A8 adapter already verified the scene against source
/// revision. This stage preserves per-member positives/coverage and aggregate
/// count-completion proof. An empty restrictor or any unparsed/underdetermined
/// model withholds even if another alternative has an answer.
pub fn evaluate_scope(models:&[SourceModel],alive:&[Hypothesis],frame:&BoundFrame,operators:&[Operator],scope:&VerifiedScope)->CoreResult<ScopeEvaluation>{
    validate_scope(scope)?;
    if scope.class_id!=frame.class_id||scope.place_id!=frame.place_id||scope.interval_id!=frame.interval_id||
       [scope.start,scope.end]!=frame.endpoints{return Err("A9z evidence and raw bound frame scope mismatch".into())}
    let ops=operator_map(operators)?;
    let inv=interpretation_inventory(models,alive,frame,operators)?;
    let mut rows=vec![];
    for interpretation in inv {
        let mut r=InterpretationEvaluation{interpretation,members:vec![],completion:None,answer:None};
        if let Some(id)=&r.interpretation.operator_id{
            r.members=scope.objects.iter().filter(|o|o.member).map(|o|interval_predicate(&r.interpretation.hypothesis.program,o,scope.start,scope.end)).collect::<CoreResult<_>>()?;
            let k=r.members.iter().filter(|x|x.value==Some(true)).count();
            let u=r.members.iter().filter(|x|x.value.is_none()).count();
            super::a10_work::truth(u+1)?;
            let c=quantified_completion(ops[id.as_str()],r.members.len(),k,u)?;
            r.answer=c.answer;r.completion=Some(c);
        }
        rows.push(r);
    }
    let head=rows[0].answer;
    let answer=head.filter(|v|rows.iter().all(|r|r.answer==Some(*v)));
    Ok(ScopeEvaluation{scope_pin:scope.scope_pin.clone(),interpretation_evaluations:rows,answer})
}

/// These are only complete, authored signatures, not A8 observations.
/// Training pool: occupancy at 4 points (low bits), membership at bit4;
/// heldout pool: occupancy at 5 points, membership at bit5.
fn valid_signature(w:&[u8],length:u8)->bool{
    if !(4..=5).contains(&length){return false}
    let member=1u8<<length;
    !w.is_empty()&&w.len()<=4&&w.iter().all(|x|*x<(member<<1))&&w.iter().any(|x|x&member!=0)
}
pub fn signature_pool(length:u8,sizes:&[usize])->CoreResult<Vec<Signature>>{
    if !((length==4&&sizes==[1,2,3])||(length==5&&sizes==[4])){
        return Err("A9z only frozen training/heldout populations".into())
    }
    fn rec(n:usize,start:u8,max:u8,length:u8,w:&mut Signature,out:&mut Vec<Signature>){
        if n==0{if valid_signature(w,length){out.push(w.clone())}return}
        for x in start..max{w.push(x);rec(n-1,x,max,length,w,out);w.pop();}
    }
    let mut out=vec![];
    for &n in sizes{rec(n,0,1u8<<(length+1),length,&mut vec![],&mut out)}
    let expected=if length==4{5576}else{714120};
    if out.len()!=expected{return Err("A9z fixed signature denominator mismatch".into())}
    Ok(out)
}
fn complete_trace_pred(p:&IntervalProgram,x:u8,a:u8,b:u8)->bool{
    let mut j=0;
    for t in a+1..=b {
        let old=x&(1<<(t-1))!=0;let new=x&(1<<t)!=0;
        if old!=new&&Direction::from_toward(new)==p.steps[j]{
            j+=1;if j==p.steps.len(){return true}
        }
    }
    false
}
fn validate_trace_window(length:u8,a:u8,b:u8)->CoreResult<()>{
    if !(4..=5).contains(&length)||a>=b||b>=length{return Err("A9z signature length/endpoints outside frozen domain".into())}
    Ok(())
}
fn complete_trace_table(p:&IntervalProgram,length:u8,a:u8,b:u8)->CoreResult<Vec<bool>>{
    p.checked()?;validate_trace_window(length,a,b)?;
    Ok((0..1u8<<length).map(|x|complete_trace_pred(p,x,a,b)).collect())
}
fn complete_prediction(op:&Operator,table:&[bool],w:&Signature,length:u8)->bool{
    let member=1u8<<length;
    let mut r=0;let mut n=0;
    for &x in w{
        if x&member!=0{r+=1;n+=usize::from(table[(x&(member-1)) as usize]);}
    }
    op.table[(r-1)*(r+2)/2+n]
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct SignatureBatch {
    pub interpretation_inventory:Vec<Interpretation>,
    pub count:usize,pub answers:Vec<Option<bool>>,
}
/// Full model interpretations retained. Equivalent (operator,AST) pairs can
/// share computed tables only, not collapse raw provenance. This separate
/// typed signature path makes no claim of actual observation/coverage.
pub fn evaluate_signature_batch(models:&[SourceModel],alive:&[Hypothesis],frame:&BoundFrame,operators:&[Operator],length:u8,worlds:&[Signature])->CoreResult<SignatureBatch>{
    if worlds.is_empty()||worlds.len()>MAX_BATCH||worlds.iter().any(|w|!valid_signature(w,length)){
        return Err("A9z finite signature batch bound or invalid world".into())
    }
    let [a,b]=frame.endpoints;validate_trace_window(length,a,b)?;
    let ops=operator_map(operators)?;
    let inv=interpretation_inventory(models,alive,frame,operators)?;
    if inv.iter().any(|i|i.operator_id.is_none()){return Ok(SignatureBatch{interpretation_inventory:inv,count:worlds.len(),answers:vec![None;worlds.len()]})}
    let mut pairs=BTreeMap::new();
    for i in &inv{
        let id=i.operator_id.as_deref().unwrap();let p=&i.hypothesis.program;
        let key=(id,p);if !pairs.contains_key(&key){pairs.insert(key,complete_trace_table(p,length,a,b)?);}
    }
    let answers=worlds.iter().map(|w|{
        let mut values=pairs.iter().map(|((id,_),t)|complete_prediction(ops[id],t,w,length));
        let head=values.next().unwrap();values.all(|v|v==head).then_some(head)
    }).collect();
    Ok(SignatureBatch{interpretation_inventory:inv,count:worlds.len(),answers})
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Measurement {pub index:usize,pub label:Option<bool>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct Learning {
    pub alive:Vec<Hypothesis>,pub next:Option<usize>,pub behavior_classes:usize,
    pub raw_candidates:usize,pub measured:usize,
    pub both_polarities:bool,pub eligible:bool,
}
fn training_vectors(hyp:&[Hypothesis],operators:&[Operator],pool:&[Signature])->CoreResult<Vec<Vec<bool>>>{
    let ops=operator_map(operators)?;
    if hyp.is_empty()||hyp.len()>MAX_MODELS{return Err("A9z raw hypothesis inventory bound".into())}
    let mut unique=BTreeSet::new();
    let mut cache=BTreeMap::new();
    for h in hyp{
        if !unique.insert(h)||h.interval_phrase.is_empty(){return Err("A9z duplicate/malformed hypothesis".into())}
        let op=ops.get(h.training_operator_id.as_str()).ok_or("A9z missing exact raw training operator")?;
        let key=(h.training_operator_id.as_str(),&h.program);
        if !cache.contains_key(&key){
            let table=complete_trace_table(&h.program,4,0,3)?;
            cache.insert(key,super::a10_work::memo("interval-training-vector-v1",&(op,&h.program,pool),||{super::a10_work::truth(pool.len())?;Ok(pool.iter().map(|w|complete_prediction(op,&table,w,4)).collect::<Vec<_>>())})?);
        }
    }
    Ok(hyp.iter().map(|h|cache[&(h.training_operator_id.as_str(),&h.program)].clone()).collect())
}
fn choose(vectors:&[Vec<bool>],alive:&[usize],seen:&BTreeSet<usize>,size:usize)->(Option<usize>,usize){
    let groups=alive.iter().map(|&i|&vectors[i]).collect::<BTreeSet<_>>();
    let mut best=None;let mut high=0;
    if groups.len()>1{
        for i in 0..size {
            if seen.contains(&i){continue}
            let yes=groups.iter().filter(|g|g[i]).count(); let score=yes.min(groups.len()-yes);
            if score>high{best=Some(i);high=score}
        }
    }
    (best,groups.len())
}
/// This checks current active evidence version-space semantics, not the
/// historical selection/correction lineage. Store must validate each event
/// against prior exact next, artifact hash, scope projection and supersession,
/// then invoke this with complete active (not superseded) observations.
pub fn replay_active_evidence(hyp:&[Hypothesis],operators:&[Operator],measurements:&[Measurement])->CoreResult<Learning>{
    if measurements.len()>MAX_MEASUREMENTS{return Err("A9z active measurement bound".into())}
    let pool=signature_pool(4,&[1,2,3])?;let v=training_vectors(hyp,operators,&pool)?;
    let mut labels=BTreeMap::<usize,Option<bool>>::new();
    for m in measurements{
        if m.index>=pool.len(){return Err("A9z measurement outside fixed pool".into())}
        let old=labels.entry(m.index).or_insert(None);
        if let Some(b)=m.label {
            if old.is_some_and(|a|a!=b){return Err("A9z conflicting active evidence labels".into())}
            *old=Some(b);
        }
    }
    let alive=(0..hyp.len()).filter(|&i|labels.iter().all(|(j,y)|y.is_none_or(|b|v[i][*j]==b))).collect::<Vec<_>>();
    if alive.is_empty(){return Err("A9z all raw hypotheses contradicted".into())}
    let seen=labels.keys().copied().collect();let(mut next,behavior_classes)=choose(&v,&alive,&seen,pool.len());
    if measurements.len()>=MAX_MEASUREMENTS{next=None}
    let both_polarities=labels.values().any(|v|*v==Some(true))&&labels.values().any(|v|*v==Some(false));
    let eligible=both_polarities&&behavior_classes==1&&next.is_none();
    Ok(Learning{alive:alive.into_iter().map(|i|hyp[i].clone()).collect(),next,behavior_classes,raw_candidates:hyp.len(),measured:labels.len(),both_polarities,eligible})
}
/// Exact selected-only replay helper for authored/no-challenge histories. For
/// Store correction histories, reconstruct each historical active prefix then
/// test selected measurements before applying independently checked challenge.
pub fn replay_selected(hyp:&[Hypothesis],operators:&[Operator],m:&[Measurement])->CoreResult<Learning>{
    if m.len()>MAX_MEASUREMENTS{return Err("A9z historical active measure cap".into())}
    let pool=signature_pool(4,&[1,2,3])?;let v=training_vectors(hyp,operators,&pool)?;
    let mut alive=(0..hyp.len()).collect::<Vec<_>>();let mut seen=BTreeSet::new();
    for x in m{
        let(next,_)=choose(&v,&alive,&seen,pool.len());
        if next!=Some(x.index)||!seen.insert(x.index){return Err("A9z incorrect deterministic attention history".into())}
        if let Some(y)=x.label{alive.retain(|i|v[*i][x.index]==y)}
        if alive.is_empty(){return Err("A9z all raw hypotheses contradicted".into())}
    }
    let (mut next,behavior_classes)=choose(&v,&alive,&seen,pool.len());
    if m.len()>=MAX_MEASUREMENTS{next=None}
    let both_polarities=m.iter().any(|v|v.label==Some(true))&&m.iter().any(|v|v.label==Some(false));
    let eligible=both_polarities&&behavior_classes==1&&next.is_none();
    Ok(Learning{alive:alive.into_iter().map(|i|hyp[i].clone()).collect(),next,behavior_classes,raw_candidates:hyp.len(),measured:seen.len(),both_polarities,eligible})
}

#[cfg(test)]
mod tests{
    use super::*;
    fn phrase(s:&str)->Phrase{s.split_whitespace().map(str::to_string).collect()}
    // All lexical associations here are fixtures only; library has none.
    // Seven opaque toy tables include a seventh nonmonotone raw behavior.
    fn ops()->Vec<Operator>{
        (0..7).map(|id|Operator{
            id:format!("opaque-{id}"),evidence_id:format!("fixture-pin-{id}"),
            table:(1..=4).flat_map(|r|(0..=r).map(move|n|match id{0=>n==r,1=>n>0,2=>n==0,3=>n==1,4=>n>=2,5=>2*n>r,_=>n<r})).collect()
        }).collect()
    }
    fn models()->Vec<SourceModel>{
        let mut out=vec![];
        for prefix in [false,true] {for suffix in [false,true] {
            let qkey=|x:&str|phrase(&if prefix{x.to_string()}else{format!("Did {x}")});
            let tkey=|x:&str|phrase(&if suffix{x.to_string()}else{format!("{x} the")});
            let mut q=vec![(qkey("each"),"opaque-0".into()),(qkey("any"),"opaque-1".into()),(qkey("no"),"opaque-2".into())];
            let mut t=vec![(tkey("return to"),[1,-1,1]),(tkey("enter"),[0,-1,1]),(tkey("leave"),[0,1,-1])];
            q.sort();t.sort();
            out.push(SourceModel{shape:SourceShape{prefix0:if prefix{phrase("Did")}else{vec![]},suffix0:vec![],prefix1:vec![],suffix1:if suffix{phrase("the")}else{vec![]},tail:phrase("?"),swap:false},q,t,
                source_raw_candidates:vec![PointCandidate{mask:[1,-1,1],operator_id:"opaque-0".into()},PointCandidate{mask:[0,-1,1],operator_id:"opaque-1".into()},PointCandidate{mask:[0,1,-1],operator_id:"opaque-1".into()}]});
        }}
        out
    }
    fn aliases(a:u8,b:u8,hold:bool)->Vec<Alias>{
        let names=if hold{["silver tile","north bay","watch"]}else{["moss token","yard","window"]};
        [AnchorKind::Class,AnchorKind::Place,AnchorKind::Interval].into_iter().enumerate().map(|(i,kind)|Alias{phrase:names[i].into(),kind,identity:format!("{}-{i}",if hold{"held"}else{"train"}),evidence_id:format!("alias-pin-{i}"),endpoints:if i==2{Some([a,b])}else{None}}).collect()
    }
    fn raw(q:&str,held:bool)->String{
        if held{format!("Did {q} silver tile leave and return to the north bay during the watch?")}
        else{format!("Did {q} moss token leave and return to the yard during the window?")}
    }
    fn bound(q:&str,a:u8,b:u8,held:bool)->BoundFrame{
        binding_inventory(&raw(q,held),&aliases(a,b,held)).unwrap().exact().unwrap().clone()
    }
    fn program(p:&[Direction])->IntervalProgram{IntervalProgram{steps:p.to_vec()}}
    fn object(id:usize,member:bool,w:&[(u8,bool)],complete:bool,a:u8,b:u8)->VerifiedIntervalObject{
        let witnesses=w.iter().enumerate().map(|(i,&(time,toward))|DirectedWitness{id:format!("w-{id}-{i}"),record_id:id*100+i,time,toward}).collect::<Vec<_>>();
        let coverage=complete.then(||CoveragePin{id:format!("cov-{id}"),record_id:id*100+50,start:a,end:b,witness_ids:witnesses.iter().map(|w|w.id.clone()).collect()});
        VerifiedIntervalObject{object_id:format!("object-{id}"),member,witnesses,coverage}
    }
    fn scope(f:&BoundFrame,objects:Vec<VerifiedIntervalObject>)->VerifiedScope{
        VerifiedScope{scope_pin:"hypothetical-replayed-scope-pin".into(),class_id:f.class_id.clone(),place_id:f.place_id.clone(),interval_id:f.interval_id.clone(),start:f.endpoints[0],end:f.endpoints[1],objects}
    }
    fn learned()->(Vec<SourceModel>,Vec<Operator>,Vec<Hypothesis>,Vec<Measurement>,Learning){
        let models=models();let ops=ops();
        let h=hypotheses(&models,&bound("any",0,3,false),&ops).unwrap();
        let pool=signature_pool(4,&[1,2,3]).unwrap();
        let mut measured=vec![];
        let l=loop{
            let l=replay_active_evidence(&h,&ops,&measured).unwrap();
            let Some(i)=l.next else {break l};
            measured.push(Measurement{index:i,label:Some(teacher(&pool[i],4,0,3,1))});
            assert!(measured.len()<=MAX_MEASUREMENTS);
        };
        (models,ops,h,measured,l)
    }
    // Independent semantic teacher: explicit pair of exit and subsequent entry
    // transitions in the full trajectory. It receives no model or AST.
    fn teacher(w:&Signature,length:u8,a:u8,b:u8,quant:u8)->bool{
        let member=1<<length;
        let vals=w.iter().filter(|x|*x&member!=0).map(|&x|{
            let state=|i:u8|x&(1<<i)!=0;
            (a+1..=b).any(|i|state(i-1)&&!state(i)&&(i+1..=b).any(|j|!state(j-1)&&state(j)))
        }).collect::<Vec<_>>();
        match quant{0=>vals.iter().all(|v|*v),1=>vals.iter().any(|v|*v),2=>vals.iter().all(|v|!*v),_=>unreachable!()}
    }
    #[test]fn raw_alias_inventory_and_factor_product(){
        let a=aliases(0,3,false);let raw=raw("any",false);let inv=binding_inventory(&raw,&a).unwrap();
        assert_eq!((inv.hits.len(),inv.bindings.len()),(3,1));
        assert_eq!(inv.exact().unwrap().endpoints,[0,3]);
        let mut ambiguous=a.clone();let mut extra=a[2].clone();extra.identity="other".into();extra.endpoints=Some([1,3]);extra.evidence_id="other-pin".into();ambiguous.push(extra);
        let b=binding_inventory(&raw,&ambiguous).unwrap();assert_eq!((b.hits.len(),b.bindings.len()),(4,2));assert!(b.exact().is_err());
        assert!(binding_inventory(&raw.replace("window","window window"),&a).unwrap().exact().is_err());
        assert!(binding_inventory(&raw.replace("window","unknown"),&a).unwrap().exact().is_err());
        assert!(binding_inventory(&raw.replace('?',"!"),&a).unwrap().exact().is_err());
        assert!(binding_inventory(&raw.replace("during the","during"),&a).unwrap().exact().is_err());
        assert!(binding_inventory(&format!("{raw} x x x x"),&a).is_err());
        let m=models();let o=ops();let h=hypotheses(&m,inv.exact().unwrap(),&o).unwrap();
        assert_eq!(h.len(),24);assert_eq!(interval_programs().len(),6);
        for i in 0..4{assert_eq!(h[i*6..i*6+6].iter().map(|x|x.program.clone()).collect::<Vec<_>>(),interval_programs());}
        let mut bad=m.clone();bad[0].shape.swap=true;assert!(hypotheses(&bad,inv.exact().unwrap(),&o).is_err());
        assert!(hypotheses(&m,inv.exact().unwrap(),&o[1..]).is_err());
        let mut huge=vec![];while huge.len()<683{huge.push(m[0].clone())};assert!(hypotheses(&huge,inv.exact().unwrap(),&o).unwrap_err().contains("product bound"));
    }
    #[test]fn interval_predicate_never_converts_missing_evidence_to_false(){
        let p=program(&[Direction::Away,Direction::Toward]);
        for _hidden in [false,true]{
            let samples_only=object(1,true,&[],false,10,20);
            assert_eq!(interval_predicate(&p,&samples_only,10,20).unwrap().value,None);
        }
        let stay=object(1,true,&[],true,10,20);let r=interval_predicate(&p,&stay,10,20).unwrap();
        assert_eq!(r.value,Some(false));assert_eq!(r.supporting_coverage.as_deref(),Some("cov-1"));
        let excursion=object(1,true,&[(12,false),(17,true)],false,10,20);
        let r=interval_predicate(&p,&excursion,10,20).unwrap();
        assert_eq!(r.value,Some(true));assert_eq!(r.supporting_witnesses,vec!["w-1-0","w-1-1"]);assert!(r.supporting_coverage.is_none());
        let incomplete=object(1,true,&[(12,false)],false,10,20);
        assert_eq!(interval_predicate(&p,&incomplete,10,20).unwrap().value,None);
        let mut bad=object(1,true,&[(12,false),(17,true)],true,10,20);bad.coverage.as_mut().unwrap().witness_ids.pop();assert!(interval_predicate(&p,&bad,10,20).is_err());
        let left_outside=object(1,true,&[(10,false),(17,true)],false,10,20);assert!(interval_predicate(&p,&left_outside,10,20).is_err());
        let right_included=object(1,true,&[(12,false),(20,true)],false,10,20);assert_eq!(interval_predicate(&p,&right_included,10,20).unwrap().value,Some(true));
        let duplicate_time=object(1,true,&[(12,false),(12,true)],false,10,20);assert!(interval_predicate(&p,&duplicate_time,10,20).is_err());
        let impossible_partial=object(1,true,&[(12,false),(13,false)],false,10,20);assert!(interval_predicate(&p,&impossible_partial,10,20).is_err());
        let impossible_complete=object(1,true,&[(12,false),(17,false)],true,10,20);assert!(interval_predicate(&p,&impossible_complete,10,20).is_err());
        let possible_partial=object(1,true,&[(12,false),(17,false)],false,10,20);assert_eq!(interval_predicate(&p,&possible_partial,10,20).unwrap().value,None);
        let repeated=program(&[Direction::Away,Direction::Away]);assert_eq!(interval_predicate(&repeated,&object(1,true,&[(11,false),(12,true),(17,false)],true,10,20),10,20).unwrap().value,Some(true));
    }
    #[test]fn quantified_partial_completion_and_model_disagreement(){
        let(m,o,_,_,l)=learned();assert!(l.eligible);
        let samples=vec![object(1,true,&[(12,false),(17,true)],false,10,20),object(2,true,&[],false,10,20),object(3,false,&[],false,10,20)];
        for(q,want)in [("each",None),("any",Some(true)),("no",Some(false))]{
            let f=bound(q,10,20,false);let s=scope(&f,samples.clone());
            let r=evaluate_scope(&m,&l.alive,&f,&o,&s).unwrap();
            assert_eq!(r.answer,want);
            for e in r.interpretation_evaluations{
                let c=e.completion.unwrap();assert_eq!((c.restrictor,c.known_true,c.unknown),(2,1,1));assert_eq!(c.possible_counts,vec![1,2]);
            }
        }
        let f=bound("no",10,20,false);let s=scope(&f,vec![object(1,true,&[],false,10,20)]);
        assert_eq!(evaluate_scope(&m,&l.alive,&f,&o,&s).unwrap().answer,None);
        let s=scope(&f,vec![object(1,true,&[],true,10,20)]);
        assert_eq!(evaluate_scope(&m,&l.alive,&f,&o,&s).unwrap().answer,Some(true));
        let s=scope(&f,vec![object(1,false,&[],true,10,20)]);
        assert_eq!(evaluate_scope(&m,&l.alive,&f,&o,&s).unwrap().answer,None);
        let f=bound("any",10,20,false);let s=scope(&f,vec![object(1,true,&[(12,false),(17,true)],true,10,20)]);
        let mut disagree=l.alive.clone();let mut alt=disagree[0].clone();alt.program=program(&[Direction::Toward,Direction::Away]);disagree.push(alt);
        let r=evaluate_scope(&m,&disagree,&f,&o,&s).unwrap();assert_eq!(r.answer,None);
        assert!(r.interpretation_evaluations.iter().any(|e|e.answer==Some(false)));assert!(r.interpretation_evaluations.iter().any(|e|e.answer==Some(true)));
        let duplicate_scope=scope(&f,vec![object(1,true,&[],true,10,20),object(1,false,&[],true,10,20)]);
        assert!(evaluate_scope(&m,&l.alive,&f,&o,&duplicate_scope).is_err());
        let mut wrong_scope=s.clone();wrong_scope.interval_id="wrong".into();assert!(evaluate_scope(&m,&l.alive,&f,&o,&wrong_scope).is_err());
    }
    #[test]fn active_learning_exact_attention_and_raw_identity(){
        let(m,o,h,rows,l)=learned();
        assert!(l.eligible&&l.both_polarities);assert_eq!(l.behavior_classes,1);assert_eq!(l.alive.len(),4);assert_eq!(rows.len(),3);
        assert!(l.alive.iter().all(|h|h.program==program(&[Direction::Away,Direction::Toward])));
        assert_eq!(replay_selected(&h,&o,&rows).unwrap(),l);
        // Unknown does not eliminate, consumes that experiment's position.
        let u=[Measurement{index:rows[0].index,label:None}];let p=replay_active_evidence(&h,&o,&u).unwrap();assert_eq!(p.alive.len(),h.len());assert_ne!(p.next,Some(rows[0].index));assert!(!p.eligible);
        let mut bad=rows.clone();bad.push(Measurement{index:bad[0].index,label:bad[0].label.map(|x|!x)});assert!(replay_active_evidence(&h,&o,&bad).is_err());
        let mut bad=rows.clone();bad[0].index=(bad[0].index+1)%5576;assert!(replay_selected(&h,&o,&bad).is_err());
        // Additional model with the same table but distinct raw operator ID
        // changes provenance, not attention behavior equivalence.
        let mut more=m.clone();let mut op_more=o.clone();let mut dup=o[1].clone();dup.id="duplicate-table-raw-id".into();dup.evidence_id="duplicate-proof-pin".into();op_more.push(dup);
        let mut src=more[0].clone();src.q.iter_mut().filter(|(_,id)|id=="opaque-1").for_each(|(_,id)|*id="duplicate-table-raw-id".into());more.push(src);
        let h2=hypotheses(&more,&bound("any",0,3,false),&op_more).unwrap();assert_eq!(h2.len(),30);
        let l2=replay_selected(&h2,&op_more,&rows).unwrap();assert!(l2.eligible);assert_eq!(l2.alive.len(),5);
        assert!(l2.alive.iter().any(|x|x.training_operator_id=="duplicate-table-raw-id"));
    }
    #[test]fn full_fixed_signature_population_and_independent_trace_predictions(){
        let(m,o,_,_,l)=learned();
        let pool=signature_pool(5,&[4]).unwrap();assert_eq!(pool.len(),714120);
        let mut rows=0;
        for(a,b)in [(0,4),(1,3)]{
            for(q,quant)in [("each",0),("any",1),("no",2)]{
                let f=bound(q,a,b,true);
                for chunk in pool.chunks(MAX_BATCH){
                    let batch=evaluate_signature_batch(&m,&l.alive,&f,&o,5,chunk).unwrap();
                    assert_eq!(batch.interpretation_inventory.len(),4);
                    assert_eq!(batch.count,chunk.len());
                    for (w,got) in chunk.iter().zip(batch.answers){assert_eq!(got,Some(teacher(w,5,a,b,quant)));rows+=1}
                }
            }
        }
        assert_eq!(rows,4_284_720);
        let f=bound("any",0,4,true);
        assert!(evaluate_signature_batch(&m,&l.alive,&f,&o,5,&pool[..MAX_BATCH+1]).is_err());
        let wrong=vec![vec![0,1,2,3]];assert!(evaluate_signature_batch(&m,&l.alive,&f,&o,5,&wrong).is_err());
    }
    #[test]fn all_cardinality_completions_are_checked_without_monotone_assumption(){
        let o=ops();
        let c=quantified_completion(&o[3],3,0,2).unwrap();
        assert_eq!(c.possible_counts,vec![0,1,2]);assert_eq!(c.outcomes,vec![false,true,false]);assert_eq!(c.answer,None);
        let c=quantified_completion(&o[1],4,1,3).unwrap();assert_eq!(c.answer,Some(true));
        let c=quantified_completion(&o[2],4,1,3).unwrap();assert_eq!(c.answer,Some(false));
        assert!(quantified_completion(&o[1],0,1,0).is_err());
        assert!(quantified_completion(&o[1],5,0,0).is_err());
    }
}
