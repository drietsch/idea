//! Finite compositional induction from authenticated A9x source candidates.
//! All literal scaffold choices and typed role assignments are retained;
//! attention quotients only exact prediction vectors, never raw model identity.
use super::a9x_event_core::{self as event, AnchorKind, Candidate, CoreResult, FrameToken, Measurement, Operator};
use serde::{Deserialize,Serialize};
use std::collections::{BTreeMap,BTreeSet};

const MAX_TOKENS:usize=16;
const MAX_PRODUCT:usize=4096;
const MAX_MEASUREMENTS:usize=64;
type Phrase=Vec<String>;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct SourceFrame {
    pub(crate) frame:Vec<FrameToken>,
    pub(crate) candidates:Vec<Candidate>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Shape {
    pub(crate) prefix0:Phrase,pub(crate) suffix0:Phrase,
    pub(crate) prefix1:Phrase,pub(crate) suffix1:Phrase,
    pub(crate) tail:Phrase,pub(crate) swap:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Model {
    pub(crate) shape:Shape,
    /// Vector pairs avoid JSON non-string map keys; lexicographically sorted.
    pub(crate) q:Vec<(Phrase,String)>,
    pub(crate) t:Vec<(Phrase,[i8;3])>,
    pub(crate) source_raw_candidates:Vec<Candidate>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct StructuralAlternative {
    pub(crate) shape:Shape,
    pub(crate) source_raw_candidates:Vec<Candidate>,
    pub(crate) accepted:bool,
    pub(crate) conflicts:Vec<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct StructureInventory {
    pub(crate) alternatives:Vec<StructuralAlternative>,
    pub(crate) models:Vec<Model>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Extension {
    pub(crate) model_index:usize,
    pub(crate) model:Model,
    pub(crate) program:Candidate,
    pub(crate) acquired_role:FactorRole,
    pub(crate) acquired_phrase:Phrase,
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub(crate) enum FactorRole { Q,T }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Learning {
    pub(crate) alive:Vec<Extension>,
    pub(crate) next:Option<usize>,
    pub(crate) behavior_classes:usize,
    pub(crate) raw_candidates:usize,
    pub(crate) measured:usize,
}
impl Learning {
    pub(crate) fn models(&self)->Vec<Model>{ self.alive.iter().map(|x|x.model.clone()).collect() }
}

fn regions(frame:&[FrameToken])->CoreResult<[Phrase;3]>{
    if frame.len()>MAX_TOKENS{return Err("A9y residual token bound".into())}
    let mut rs=[vec![],vec![],vec![]];let mut k=0;
    for x in frame{
        match x {
            FrameToken::Raw{text} if !text.is_empty()=>rs[k].push(text.clone()),
            FrameToken::Hole{anchor:AnchorKind::Class} if k==0=>k=1,
            FrameToken::Hole{anchor:AnchorKind::Place} if k==1=>k=2,
            _=>return Err("A9y requires exactly class then place holes".into()),
        }
    }
    if k!=2 || rs[0].is_empty() || rs[1].is_empty(){return Err("A9y missing required residual factor region".into())}
    Ok(rs)
}
pub(crate) fn check_frame(frame:&[FrameToken])->CoreResult<()> { regions(frame).map(|_|()) }
/// Enumerate every shared literal prefix/suffix pair, including empty
/// scaffolds. Each source's cut must leave nonempty middle.
fn cuts(rs:&[&Phrase])->Vec<(Phrase,Phrase)>{
    let n=rs.iter().map(|x|x.len()).min().unwrap_or(0);
    let mut out=vec![];
    for p in 0..n{for s in 0..n-p{
        let prefix=&rs[0][..p];let suffix=&rs[0][rs[0].len()-s..];
        if rs.iter().all(|r|r.starts_with(prefix)&&r.ends_with(suffix)){
            out.push((prefix.to_vec(),suffix.to_vec()));
        }
    }}
    out
}
fn middle(r:&Phrase,p:&Phrase,s:&Phrase)->Option<Phrase>{
    if r.len()<=p.len()+s.len()||!r.starts_with(p)||!r.ends_with(s){return None}
    Some(r[p.len()..r.len()-s.len()].to_vec())
}
fn phrases(shape:&Shape,rs:&[Phrase;3])->Option<(Phrase,Phrase)>{
    if shape.tail!=rs[2]{return None}
    let a=middle(&rs[0],&shape.prefix0,&shape.suffix0)?;
    let b=middle(&rs[1],&shape.prefix1,&shape.suffix1)?;
    Some(if shape.swap{(b,a)}else{(a,b)})
}
fn bind<T:Clone+Eq>(map:&mut BTreeMap<Phrase,T>,key:Phrase,value:T)->bool{
    if let Some(old)=map.get(&key){old==&value}else{map.insert(key,value);true}
}
fn checked_product(n:usize,m:usize)->CoreResult<usize>{
    n.checked_mul(m).filter(|x|*x<=MAX_PRODUCT).ok_or("A9y exact alternative product exceeds 4096".into())
}

pub(crate) fn discover(sources:&[SourceFrame],operators:&[Operator])->CoreResult<StructureInventory>{
    if sources.len()!=3{return Err("A9y exactly three source frames required".into())}
    let valid=event::candidates(operators)?.into_iter().collect::<BTreeSet<_>>();
    let mut rr=Vec::new();let mut unique=BTreeSet::new();
    for s in sources {
        if !unique.insert(s.frame.clone())||s.candidates.is_empty(){return Err("A9y duplicate or empty source frame".into())}
        let mut seen=BTreeSet::new();
        if s.candidates.iter().any(|c|!valid.contains(c)||!seen.insert(c)){return Err("A9y invalid or duplicate raw source candidate".into())}
        rr.push(regions(&s.frame)?);
    }
    if rr.iter().any(|r|r[2]!=rr[0][2]){return Err("A9y distinct literal tails".into())}
    let first=cuts(&rr.iter().map(|r|&r[0]).collect::<Vec<_>>());
    let second=cuts(&rr.iter().map(|r|&r[1]).collect::<Vec<_>>());
    let mut size=checked_product(checked_product(first.len(),second.len())?,2)?;
    for s in sources {size=checked_product(size,s.candidates.len())?}
    if size==0{return Err("A9y no structural/source product".into())}
    let mut models=vec![]; let mut alternatives=vec![];
    for (p0,s0) in &first {for (p1,s1) in &second {for swap in [false,true]{
        let shape=Shape{prefix0:p0.clone(),suffix0:s0.clone(),prefix1:p1.clone(),suffix1:s1.clone(),tail:rr[0][2].clone(),swap};
        let keys=rr.iter().map(|r|phrases(&shape,r).ok_or("A9y inconsistent structural enumeration".into())).collect::<CoreResult<Vec<_>>>()?;
        for c0 in &sources[0].candidates {for c1 in &sources[1].candidates {for c2 in &sources[2].candidates{
            let chosen=[c0,c1,c2].into_iter().cloned().collect::<Vec<_>>();
            let mut q=BTreeMap::new();let mut t=BTreeMap::new();let mut conflicts=vec![];
            for (i,(c,(qkey,tkey))) in chosen.iter().zip(&keys).enumerate(){
                if !bind(&mut q,qkey.clone(),c.operator_id.clone()){conflicts.push(format!("source_{i}_q_raw_identity_conflict"))}
                if !bind(&mut t,tkey.clone(),c.mask){conflicts.push(format!("source_{i}_t_raw_mask_conflict"))}
            }
            let accepted=conflicts.is_empty();
            if accepted {models.push(Model{shape:shape.clone(),q:q.into_iter().collect(),t:t.into_iter().collect(),source_raw_candidates:chosen.clone()})}
            alternatives.push(StructuralAlternative{shape:shape.clone(),source_raw_candidates:chosen,accepted,conflicts});
        }}}
    }}}
    if alternatives.len()!=size{return Err("A9y exact product accounting mismatch".into())}
    if models.is_empty(){return Err("A9y no consistent factor models".into())}
    Ok(StructureInventory{alternatives,models})
}
fn lookup<T:Clone>(pairs:&[(Phrase,T)],key:&Phrase)->Option<T>{
    pairs.binary_search_by(|(x,_)|x.cmp(key)).ok().map(|i|pairs[i].1.clone())
}
fn add<T>(pairs:&mut Vec<(Phrase,T)>,key:Phrase,value:T)->CoreResult<()> {
    match pairs.binary_search_by(|(x,_)|x.cmp(&key)){
        Ok(_)=>Err("A9y attempted shared factor replacement".into()),
        Err(i)=>{pairs.insert(i,(key,value));Ok(())}
    }
}
fn checked_model(m:&Model)->CoreResult<()> {
    if m.q.is_empty() || m.t.is_empty() ||
       m.q.windows(2).any(|p|p[0].0>=p[1].0)||m.t.windows(2).any(|p|p[0].0>=p[1].0)||
       m.q.iter().any(|(s,id)|s.is_empty()||id.is_empty())||
       m.t.iter().any(|(s,v)|s.is_empty()||v.iter().any(|x|!(-1..=1).contains(x))){
        return Err("A9y malformed factor inventory".into())
    }
    Ok(())
}
/// Retain all structurally valid raw expansions, including alternate
/// assignments of the missing typed role. A failure to parse in even one
/// retained source model prevents activation instead of filtering it away.
pub(crate) fn extend(models:&[Model],frame:&[FrameToken],operators:&[Operator])->CoreResult<Vec<Extension>>{
    if models.is_empty()||models.len()>MAX_PRODUCT{return Err("A9y source model bound".into())}
    let rs=regions(frame)?;let cands=event::candidates(operators)?;
    let mut out=vec![];
    for (i,m) in models.iter().enumerate(){
        checked_model(m)?;
        let(q,t)=phrases(&m.shape,&rs).ok_or("A9y a retained model cannot parse extension frame")?;
        let oq=lookup(&m.q,&q);let ot=lookup(&m.t,&t);
        let(role,acquired,eligible) = match(oq,ot){
            (None,Some(mask))=>(FactorRole::Q,q,cands.iter().filter(|c|c.mask==mask).cloned().collect::<Vec<_>>()),
            (Some(id),None)=>(FactorRole::T,t,cands.iter().filter(|c|c.operator_id==id).cloned().collect::<Vec<_>>()),
            _=>return Err("A9y extension must introduce exactly one missing factor in every retained model".into()),
        };
        if eligible.is_empty(){return Err("A9y missing current operator/mask evidence".into())}
        if out.len().checked_add(eligible.len()).is_none_or(|x|x>MAX_PRODUCT){return Err("A9y expanded raw model product exceeds 4096".into())}
        for c in eligible{
            let mut m=m.clone();
            match role {
                FactorRole::Q=>add(&mut m.q,acquired.clone(),c.operator_id.clone())?,
                FactorRole::T=>add(&mut m.t,acquired.clone(),c.mask)?,
            }
            out.push(Extension{model_index:i,model:m,program:c,acquired_role:role,acquired_phrase:acquired.clone()});
        }
    }
    Ok(out)
}

fn vectors(extensions:&[Extension],operators:&[Operator])->CoreResult<Vec<Vec<bool>>>{
    if extensions.is_empty()||extensions.len()>MAX_PRODUCT{return Err("A9y expansion inventory bound".into())}
    // Preserve prior `event::predict` full operator-inventory validation, even
    // when an extension only references one operator.
    let _=event::candidates(operators)?;
    let pool=event::pool(&[1,2,3]);let mut unique=BTreeMap::<Candidate,Vec<bool>>::new();
    for x in extensions {
        if !unique.contains_key(&x.program) {
            let op=operators.iter().find(|o|o.id==x.program.operator_id).ok_or("A9y training operator missing")?;
            unique.insert(x.program.clone(),event::training_vector(&x.program,op,&pool)?);
        }
    }
    Ok(extensions.iter().map(|x|unique[&x.program].clone()).collect())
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
/// Store caller authenticates each historical selected step and explicit
/// correction lineage, then supplies current active (not superseded) labels.
/// Unknown consumes the index, but never eliminates a model or erases a true/false.
pub(crate) fn replay_active_evidence(extensions:&[Extension],operators:&[Operator],measurements:&[Measurement])->CoreResult<Learning>{
    if measurements.len()>MAX_MEASUREMENTS{return Err("A9y active measure bound".into())}
    let v=vectors(extensions,operators)?;let size=event::pool(&[1,2,3]).len();
    let mut labels=BTreeMap::<usize,Option<bool>>::new();
    for m in measurements{
        if m.index>=size{return Err("A9y measurement not in frozen pool".into())}
        let old=labels.entry(m.index).or_insert(None);
        if let Some(b)=m.label {
            if old.is_some_and(|a|a!=b){return Err("A9y conflicting active evidence labels".into())}
            *old=Some(b);
        }
    }
    let alive=(0..extensions.len()).filter(|&i|labels.iter().all(|(j,y)|y.is_none_or(|b|v[i][*j]==b))).collect::<Vec<_>>();
    if alive.is_empty(){return Err("A9y all expansion models contradicted".into())}
    let seen=labels.keys().copied().collect();let(mut next,behavior_classes)=choose(&v,&alive,&seen,size);
    if measurements.len()>=MAX_MEASUREMENTS{next=None}
    Ok(Learning{alive:alive.into_iter().map(|i|extensions[i].clone()).collect(),next,behavior_classes,raw_candidates:extensions.len(),measured:labels.len()})
}
/// Complete per-retained-model query inventory, including refused parses.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct InterpretationAlternative {
    pub(crate) model_index:usize,
    pub(crate) q_phrase:Option<Phrase>,
    pub(crate) t_phrase:Option<Phrase>,
    pub(crate) candidate:Option<Candidate>,
    pub(crate) refusal:Option<String>,
}
pub(crate) fn interpretation_inventory(models:&[Model],frame:&[FrameToken])->CoreResult<Vec<InterpretationAlternative>>{
    if models.is_empty()||models.len()>MAX_PRODUCT{return Err("A9y model inventory bound".into())}
    let rs=regions(frame);
    let mut out=vec![];
    for (model_index,m) in models.iter().enumerate(){
        checked_model(m)?;
        let mut a=InterpretationAlternative{model_index,q_phrase:None,t_phrase:None,candidate:None,refusal:None};
        if let Ok(ref rs)=rs{
            if let Some((q,t))=phrases(&m.shape,rs){
                let oq=lookup(&m.q,&q);let ot=lookup(&m.t,&t);
                a.q_phrase=Some(q);a.t_phrase=Some(t);
                match (oq,ot){
                    (Some(operator_id),Some(mask))=>a.candidate=Some(Candidate{operator_id,mask}),
                    (Some(_),None)=>a.refusal=Some("unknown_temporal_factor".into()),
                    (None,Some(_))=>a.refusal=Some("unknown_quantifier_factor".into()),
                    (None,None)=>a.refusal=Some("both_factors_unknown".into()),
                }
            }else{a.refusal=Some("literal_scaffold_mismatch".into())}
        }else{a.refusal=Some("invalid_residual_regions_or_bound".into())}
        out.push(a);
    }
    Ok(out)
}
/// Exact typed candidate projection for each retained model. Includes repeated
/// raw programs across structures; callers should never deduplicate models.
pub(crate) fn interpretations(models:&[Model],frame:&[FrameToken])->CoreResult<Option<Vec<Candidate>>>{
    let inventory=interpretation_inventory(models,frame)?;
    Ok(inventory.into_iter().map(|x|x.candidate).collect())
}
pub(crate) fn consensus(models:&[Model],frame:&[FrameToken],operators:&[Operator],w:&[u8])->CoreResult<Option<bool>>{
    if !event::valid_world(w){return Ok(None)}
    let Some(cands)=interpretations(models,frame)?else{return Ok(None)};
    let mut result=None;
    for c in cands{
        let y=event::predict(operators,&c,w)?;
        if result.is_some_and(|z|z!=y){return Ok(None)}
        result=Some(y);
    }
    Ok(result)
}

#[cfg(test)]
mod tests{
    use super::*;
    fn ops()->Vec<Operator>{
        (0..7).map(|id|Operator{
            id:format!("opaque-{id}"),evidence_id:format!("synthetic-pin-{id}"),
            table:(1..=4).flat_map(|r|(0..=r).map(move|n|match id{0=>n==r,1=>n>0,2=>n==0,3=>n==1,4=>n>=2,5=>2*n>r,_=>n<r})).collect()
        }).collect()
    }
    fn frame(a:&str,b:&str)->Vec<FrameToken>{
        fn raw(s:&str)->Vec<FrameToken>{s.split_whitespace().map(|text|FrameToken::Raw{text:text.into()}).collect()}
        let mut f=raw(a);f.push(FrameToken::Hole{anchor:AnchorKind::Class});f.extend(raw(b));f.push(FrameToken::Hole{anchor:AnchorKind::Place});f.extend(raw("?"));f
    }
    fn candidate(mask:[i8;3],id:usize)->Candidate{Candidate{mask,operator_id:format!("opaque-{id}")}}
    fn source_frames()->Vec<SourceFrame>{
        [("Did each","return to the",[1,-1,1],0),("Did any","enter the",[0,-1,1],1),("Did any","leave the",[0,1,-1],1)]
            .into_iter().map(|(a,b,m,id)|SourceFrame{frame:frame(a,b),candidates:vec![candidate(m,id)]}).collect()
    }
    #[test]fn complete_scaffolding_product_and_raw_roles(){
        let o=ops();let src=source_frames();let inv=discover(&src,&o).unwrap();
        assert_eq!(inv.alternatives.len(),8);
        assert_eq!(inv.models.len(),4);
        assert!(inv.models.iter().all(|m|!m.shape.swap));
        assert!(inv.alternatives.iter().filter(|a|!a.accepted).all(|a|!a.conflicts.is_empty()));
        assert!(inv.models.iter().any(|m|m.shape.prefix0.is_empty()&&m.shape.suffix1.is_empty()));
        assert!(inv.models.iter().any(|m|m.shape.prefix0==vec!["Did"]&&m.shape.suffix1==vec!["the"]));
        // Two separate raw identities with identical truth tables remain
        // distinct and cannot both stand for one repeated factor spelling.
        let mut o2=o.clone();let mut dup=o[1].clone();dup.id="same-table-different-id".into();dup.evidence_id="different-pin".into();o2.push(dup);
        let mut src2=src.clone();src2[1].candidates.push(Candidate{mask:[0,-1,1],operator_id:"same-table-different-id".into()});
        let v2=discover(&src2,&o2).unwrap();assert_eq!(v2.alternatives.len(),16);
        assert_eq!(v2.models.len(),4);assert!(v2.alternatives.iter().any(|a|a.conflicts.iter().any(|c|c.ends_with("q_raw_identity_conflict"))));
        let mut bad=src.clone();bad[0].candidates=event::candidates(&o).unwrap();bad[1].candidates=bad[0].candidates.clone();
        assert!(discover(&bad,&o).unwrap_err().contains("exceeds 4096"));
    }
    fn oracle(op:&str,which:&str,w:&[u8])->bool{
        let r=w.iter().filter(|x|*x&8!=0).copied().collect::<Vec<_>>();
        let p=r.iter().map(|v|match which{"return"=>v&1!=0&&v&2==0&&v&4!=0,"enter"=>v&2==0&&v&4!=0,"leave"=>v&2!=0&&v&4==0,_=>panic!()});
        match op{"each"=>p.clone().all(|x|x),"any"=>p.clone().any(|x|x),"no"=>!p.clone().any(|x|x),_=>panic!()}
    }
    #[test]fn fresh_factor_attention_and_all_frozen_recombinations(){
        let o=ops();let inv=discover(&source_frames(),&o).unwrap();let f=frame("Did no","return to the");
        let ex=extend(&inv.models,&f,&o).unwrap();assert_eq!(ex.len(),28);
        let mut measured=vec![];let pool=event::pool(&[1,2,3]);
        let l=loop{
            let l=replay_active_evidence(&ex,&o,&measured).unwrap();
            let Some(i)=l.next else{break l};
            measured.push(Measurement{index:i,label:Some(oracle("no","return",&pool[i]))});
            assert!(measured.len()<=64);
        };
        assert_eq!(l.behavior_classes,1);assert_eq!(l.alive.len(),4);
        assert!(measured.iter().any(|m|m.label==Some(true)));assert!(measured.iter().any(|m|m.label==Some(false)));
        let m=l.models();let held=event::pool(&[4]);assert_eq!(held.len(),3546);
        for (q,t,mid) in [("each","enter","enter the"),("each","leave","leave the"),("any","return","return to the"),("no","enter","enter the"),("no","leave","leave the")]{
            let f=frame(&format!("Did {q}"),mid);
            for w in &held {assert_eq!(consensus(&m,&f,&o,w).unwrap(),Some(oracle(q,t,w)));}
        }
        let mut conflict=measured.clone();conflict.push(Measurement{index:measured[0].index,label:measured[0].label.map(|x|!x)});
        assert!(replay_active_evidence(&ex,&o,&conflict).unwrap_err().contains("conflicting"));
        let unknown=vec![Measurement{index:measured[0].index,label:None}];let u=replay_active_evidence(&ex,&o,&unknown).unwrap();
        assert_eq!(u.alive.len(),ex.len());assert_ne!(u.next,Some(measured[0].index));
    }
    #[test]fn extension_can_acquire_either_role_but_not_zero_or_two(){
        let o=ops();let inv=discover(&source_frames(),&o).unwrap();
        let ex=extend(&inv.models,&frame("Did each","jump the"),&o).unwrap();
        assert_eq!(ex.len(),4*27);assert!(ex.iter().all(|x|x.acquired_role==FactorRole::T));
        for (q,t) in [("Did each","return to the"),("Did other","jump the"),("Other each","return to the")] {
            assert!(extend(&inv.models,&frame(q,t),&o).is_err());
        }
    }
    #[test]fn all_retained_models_must_parse_and_consensus_detects_dissent(){
        let o=ops();let inv=discover(&source_frames(),&o).unwrap();
        let f=frame("Did each","enter the");let w=[12];
        assert_eq!(consensus(&inv.models,&f,&o,&w).unwrap(),Some(true));
        let mut ms=inv.models.clone();let mut dissent=ms[0].clone();
        let (q,_)=phrases(&dissent.shape,&regions(&f).unwrap()).unwrap();
        dissent.q.iter_mut().find(|(k,_)|*k==q).unwrap().1="opaque-2".into();ms.push(dissent);
        assert_eq!(consensus(&ms,&f,&o,&w).unwrap(),None);
        assert_eq!(consensus(&ms,&f,&o,&[0,1]).unwrap(),None);
        let unknown=frame("Did each","walk the");
        assert_eq!(consensus(&inv.models,&unknown,&o,&w).unwrap(),None);
        let refused=interpretation_inventory(&inv.models,&unknown).unwrap();
        assert_eq!(refused.len(),inv.models.len());
        assert!(refused.iter().all(|i|i.candidate.is_none()&&i.refusal.as_deref()==Some("unknown_temporal_factor")));
        let reordered=vec![FrameToken::Hole{anchor:AnchorKind::Place},FrameToken::Hole{anchor:AnchorKind::Class}];assert!(check_frame(&reordered).is_err());
        let oversized=frame("one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen","enter the");assert!(check_frame(&oversized).is_err());
    }
}
