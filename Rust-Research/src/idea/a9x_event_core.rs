//! Bounded raw-frame acquisition. No built-in word-to-operator association.
//! Actual Store callers supply verified alias witnesses, observation signatures,
//! and finite truth tables derived from current acquired executable programs.
use serde::{Deserialize,Serialize};
use std::collections::{BTreeMap,BTreeSet};

pub(crate) type CoreResult<T> = Result<T,String>;
pub(crate) type World=Vec<u8>;
const MAX_ALIASES:usize=128;
const MAX_TOKENS:usize=128;
const MAX_RAW_BYTES:usize=1024;
const MAX_HITS:usize=256;
const MAX_BINDINGS:usize=4096;
const MAX_OPERATORS:usize=32;
const MAX_MEASUREMENTS:usize=64;
pub(crate) const TABLE_LEN:usize=14;

#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
pub(crate) enum AnchorKind { Class, Place }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Alias {
 pub(crate) phrase:String,pub(crate) kind:AnchorKind,pub(crate) identity:String,pub(crate) evidence_id:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub(crate) enum FrameToken{Raw{text:String},Hole{anchor:AnchorKind}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Binding {
 pub(crate) frame:Vec<FrameToken>,
 pub(crate) class_id:String,pub(crate) place_id:String,
 /// Byte spans [inclusive start, exclusive end] in the original UTF-8 input.
 pub(crate) class_span:[usize;2],pub(crate) place_span:[usize;2],
 pub(crate) class_alias:Alias,pub(crate) place_alias:Alias,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct AliasHit{pub(crate) alias:Alias,pub(crate) token_span:[usize;2],pub(crate) byte_span:[usize;2]}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct BindingInventory {pub(crate) hits:Vec<AliasHit>,pub(crate) bindings:Vec<Binding>}

fn tokenize(raw:&str)->CoreResult<Vec<(&str,[usize;2])>>{
 if raw.is_empty()||raw.len()>MAX_RAW_BYTES{return Err("raw input byte bound".into())}
 let mut out=Vec::new();
 let mut word:Option<usize>=None;
 for (i,c) in raw.char_indices(){
  if c.is_alphanumeric()||c=='_' {if word.is_none(){word=Some(i)};continue}
  if let Some(start)=word.take(){out.push((&raw[start..i],[start,i]));}
  if !c.is_whitespace(){let end=i+c.len_utf8();out.push((&raw[i..end],[i,end]));}
 }
 if let Some(start)=word{out.push((&raw[start..],[start,raw.len()]));}
 if out.is_empty()||out.len()>MAX_TOKENS{return Err("raw token bound".into())}
 Ok(out)
}
pub(crate) fn a9x_raw_token_count(raw:&str)->CoreResult<usize>{Ok(tokenize(raw)?.len())}
pub(crate) fn binding_inventory(raw:&str,aliases:&[Alias])->CoreResult<BindingInventory>{
 if aliases.is_empty()||aliases.len()>MAX_ALIASES{return Err("alias inventory bound".into())}
 let toks=tokenize(raw)?;
 let mut hits=Vec::new();let mut seen=BTreeSet::new();
 for a in aliases{
  if a.identity.is_empty()||a.evidence_id.is_empty()||!seen.insert(a.clone()){return Err("duplicate or unpinned alias".into())}
  let at=tokenize(&a.phrase)?;
  if at.len()>toks.len(){continue}
  for i in 0..=toks.len()-at.len(){
   let end=i+at.len();
   if toks[i..end].iter().map(|t|t.0).eq(at.iter().map(|t|t.0)){
    if hits.len()>=MAX_HITS{return Err("alias hit cap".into())}
    hits.push(AliasHit{alias:a.clone(),token_span:[i,end],byte_span:[toks[i].1[0],toks[end-1].1[1]]});
   }
  }
 }
 hits.sort();
 let mut out=Vec::new();
 for a in hits.iter().filter(|a|a.alias.kind==AnchorKind::Class){
  for b in hits.iter().filter(|b|b.alias.kind==AnchorKind::Place){
   if a.alias.identity==b.alias.identity||!(a.token_span[1]<=b.token_span[0]||b.token_span[1]<=a.token_span[0]){continue}
   if out.len()>=MAX_BINDINGS{return Err("binding cap".into())}
   let mut frame=vec![];let mut pos=0;
   while pos<toks.len(){
    if pos==a.token_span[0]{frame.push(FrameToken::Hole{anchor:AnchorKind::Class});pos=a.token_span[1]}
    else if pos==b.token_span[0]{frame.push(FrameToken::Hole{anchor:AnchorKind::Place});pos=b.token_span[1]}
    else{frame.push(FrameToken::Raw{text:toks[pos].0.into()});pos+=1}
   }
   out.push(Binding{frame,class_id:a.alias.identity.clone(),place_id:b.alias.identity.clone(),
    class_span:a.byte_span,place_span:b.byte_span,class_alias:a.alias.clone(),place_alias:b.alias.clone()});
  }
 }
 out.sort();
 Ok(BindingInventory{hits,bindings:out})
}
pub(crate) fn bindings(raw:&str,aliases:&[Alias])->CoreResult<Vec<Binding>>{Ok(binding_inventory(raw,aliases)?.bindings)}
/// Extra alias hits (including overlapping or same-identity witnesses) are
/// retained in the inventory, never erased in favor of one preferred cover.
pub(crate) fn unambiguous_binding(raw:&str,aliases:&[Alias])->CoreResult<Binding>{
 let i=binding_inventory(raw,aliases)?;
 if i.hits.len()!=2||i.bindings.len()!=1{return Err("unresolved alias cover".into())}
 Ok(i.bindings.into_iter().next().unwrap())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Operator {
 pub(crate) id:String,pub(crate) evidence_id:String,
 /// r=1..4, and within each r, n=0..=r. All 14 cells independently acquired/replayed.
 pub(crate) table:Vec<bool>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Candidate{pub(crate) mask:[i8;3],pub(crate) operator_id:String}
fn operator_map(operators:&[Operator])->CoreResult<BTreeMap<&str,&Operator>>{
 if operators.is_empty()||operators.len()>MAX_OPERATORS{return Err("operator inventory bound".into())}
 let mut map=BTreeMap::new();
 for op in operators{
  if op.id.is_empty()||op.evidence_id.is_empty()||op.table.len()!=TABLE_LEN||map.insert(op.id.as_str(),op).is_some(){return Err("operator identity/table mismatch".into())}
 }
 Ok(map)
}
pub(crate) fn candidates(operators:&[Operator])->CoreResult<Vec<Candidate>>{
 let map=operator_map(operators)?;let mut out=vec![];
 for a in -1..=1{for b in -1..=1{for c in -1..=1{
  for id in map.keys(){out.push(Candidate{mask:[a,b,c],operator_id:(*id).into()});}
 }}}
 Ok(out)
}
pub(crate) fn valid_world(w:&[u8])->bool{
 !w.is_empty()&&w.len()<=4&&w.iter().all(|x|*x<16)&&w.iter().any(|x|x&8!=0)
}
pub(crate) fn pool(sizes:&[usize])->Vec<World>{
 fn rec(n:usize,start:u8,w:&mut World,out:&mut Vec<World>){
  if n==0{if valid_world(w){out.push(w.clone())};return}
  for x in start..16{w.push(x);rec(n-1,x,w,out);w.pop();}
 }
 let mut out=vec![];
 for n in sizes.iter().copied().collect::<BTreeSet<_>>(){if (1..=4).contains(&n){rec(n,0,&mut vec![],&mut out)}}
 out
}
fn predict_one_uncounted(c:&Candidate,op:&Operator,w:&[u8])->CoreResult<bool>{
 if c.operator_id!=op.id||c.mask.iter().any(|m|!(-1..=1).contains(m))||!valid_world(w)||op.table.len()!=TABLE_LEN{return Err("invalid world/candidate/operator".into())}
 let r=w.iter().filter(|x|*x&8!=0).count();
 let n=w.iter().filter(|x|*x&8!=0&&c.mask.iter().enumerate().all(|(i,m)|*m==0||(**x&(1<<i)!=0)==(*m==1))).count();
 let index=(r-1)*(r+2)/2+n;
 Ok(op.table[index])
}
fn predict_one(c:&Candidate,op:&Operator,w:&[u8])->CoreResult<bool>{
 super::a10_work::truth(1)?;predict_one_uncounted(c,op,w)
}
pub(crate) fn training_vector(c:&Candidate,op:&Operator,worlds:&[World])->CoreResult<Vec<bool>>{
 super::a10_work::memo("point-training-vector-v1",&(c,op,worlds),||{
  super::a10_work::truth(worlds.len())?;worlds.iter().map(|w|predict_one_uncounted(c,op,w)).collect()
 })
}
pub(crate) fn predict(operators:&[Operator],candidate:&Candidate,w:&[u8])->CoreResult<bool>{
 let map=operator_map(operators)?;
 predict_one(candidate,map.get(candidate.operator_id.as_str()).ok_or("operator missing")?,w)
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Measurement{pub(crate) index:usize,pub(crate) label:Option<bool>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Learning {
 pub(crate) alive:Vec<Candidate>,pub(crate) next:Option<usize>,pub(crate) behavior_classes:usize,
 pub(crate) raw_candidates:usize,pub(crate) measured:usize,
}
fn choose(vectors:&[Vec<bool>],alive:&[usize],seen:&BTreeSet<usize>,size:usize)->(Option<usize>,usize){
 let groups=alive.iter().map(|i|&vectors[*i]).collect::<BTreeSet<_>>();
 let mut best=None;let mut high=0;
 if groups.len()>1{
  for i in 0..size{
   if seen.contains(&i){continue}
   let yes=groups.iter().filter(|g|g[i]).count();let score=yes.min(groups.len()-yes);
   if score>high{best=Some(i);high=score;}
  }
 }
 (best,groups.len())
}
/// Replay complete active selection history. Duplicate measurements and labels
/// inconsistent with every candidate refuse. Corrections can only reach this
/// core as a separately validated Store revision with a complete replay.
pub(crate) fn replay(operators:&[Operator],measurements:&[Measurement])->CoreResult<Learning>{
 let c=candidates(operators)?;let map=operator_map(operators)?;
 if measurements.len()>MAX_MEASUREMENTS{return Err("measurement bound".into())}
 let worlds=pool(&[1,2,3]);let vectors=c.iter().map(|x|training_vector(x,map[x.operator_id.as_str()],&worlds)).collect::<CoreResult<Vec<_>>>()?;
 let mut alive=(0..c.len()).collect::<Vec<_>>();let mut seen=BTreeSet::new();
 for m in measurements{
  let(next,_)=choose(&vectors,&alive,&seen,worlds.len());
  if next!=Some(m.index)||!seen.insert(m.index){return Err("measurement not exact active selection or duplicate".into())}
  if let Some(label)=m.label{alive.retain(|i|vectors[*i][m.index]==label);}
  if alive.is_empty(){return Err("all candidates contradicted".into())}
 }
 let(next,behavior_classes)=choose(&vectors,&alive,&seen,worlds.len());
 Ok(Learning{alive:alive.into_iter().map(|i|c[i].clone()).collect(),next:if measurements.len()<MAX_MEASUREMENTS{next}else{None},behavior_classes,raw_candidates:c.len(),measured:measurements.len()})
}
/// Reconstruct the active version space after independently checked Store
/// challenge/supersession lineage. Unlike replay(), this function does not
/// authenticate the historical attention order; the caller must replay that
/// order against the version space current at each event. Repeated agreeing
/// labels are redundant and unknown does not erase a resolved label.
pub(crate) fn replay_active_evidence(operators:&[Operator],measurements:&[Measurement])->CoreResult<Learning>{
 let c=candidates(operators)?;let map=operator_map(operators)?;
 if measurements.len()>256{return Err("active evidence event bound".into())}
 let worlds=pool(&[1,2,3]);let mut grouped=BTreeMap::<usize,Option<bool>>::new();
 for m in measurements{
  if m.index>=worlds.len(){return Err("active evidence index outside training pool".into())}
  match grouped.entry(m.index){
   std::collections::btree_map::Entry::Vacant(e)=>{e.insert(m.label);},
   std::collections::btree_map::Entry::Occupied(mut e)=>{
    if let Some(y)=m.label{
     if e.get().is_some_and(|x|x!=y){return Err("conflicting active evidence labels".into())}
     e.insert(Some(y));
    }
   }
  }
 }
 if grouped.len()>MAX_MEASUREMENTS{return Err("active evidence measured-world bound".into())}
 let vectors=c.iter().map(|x|training_vector(x,map[x.operator_id.as_str()],&worlds)).collect::<CoreResult<Vec<_>>>()?;
 let alive=(0..c.len()).filter(|i|grouped.iter().all(|(j,y)|y.is_none_or(|v|vectors[*i][*j]==v))).collect::<Vec<_>>();
 if alive.is_empty(){return Err("all candidates contradicted by active evidence".into())}
 let seen=grouped.keys().copied().collect::<BTreeSet<_>>();
 let(next,behavior_classes)=choose(&vectors,&alive,&seen,worlds.len());
 Ok(Learning{alive:alive.into_iter().map(|i|c[i].clone()).collect(),next:if seen.len()<MAX_MEASUREMENTS{next}else{None},behavior_classes,raw_candidates:c.len(),measured:seen.len()})
}
pub(crate) fn consensus(operators:&[Operator],alive:&[Candidate],w:&[u8])->CoreResult<Option<bool>>{
 let map=operator_map(operators)?;
 if !valid_world(w)||alive.is_empty()||alive.len()>27*MAX_OPERATORS{return Ok(None)}
 let mut a=None;
 for c in alive{
  let y=predict_one(c,map.get(c.operator_id.as_str()).ok_or("operator missing")?,w)?;
  if a.is_some_and(|x|x!=y){return Ok(None)}
  a=Some(y);
 }
 Ok(a)
}
#[cfg(test)]
mod tests{
 use super::*;
 fn ops()->Vec<Operator>{
  (0..6).map(|id|{
   let table=(1..=4).flat_map(|r|(0..=r).map(move|n|match id{0=>n==r,1=>n>0,2=>n==0,3=>n==1,4=>n>=2,_=>2*n>r})).collect();
   Operator{id:format!("opaque-{id}"),evidence_id:format!("synthetic-procedure-proof-{id}"),table}
  }).collect()
 }
 fn alias(phrase:&str,kind:AnchorKind,id:&str)->Alias{Alias{phrase:phrase.into(),kind,identity:id.into(),evidence_id:format!("obs-{id}")}}
 fn aliases()->Vec<Alias>{vec![alias("moss token",AnchorKind::Class,"c0"),alias("yard",AnchorKind::Place,"p0")]}
 #[test]fn utf8_boundary_alias_binding_preserves_all_covers_and_extra_hits(){
  let a=vec![alias("süß",AnchorKind::Class,"c"),alias("north bay",AnchorKind::Place,"p")];
  let b=unambiguous_binding("Did süß return to north bay?",&a).unwrap();
  assert_eq!(&"Did süß return to north bay?"[b.class_span[0]..b.class_span[1]],"süß");
  assert_eq!(&"Did süß return to north bay?"[b.place_span[0]..b.place_span[1]],"north bay");
  assert!(bindings("Did süßlich return to north bay?",&a).unwrap().is_empty());
  let mut a=aliases();a.push(alias("yard",AnchorKind::Place,"p1"));
  let v=binding_inventory("Did each moss token return to the yard?",&a).unwrap();
  assert_eq!((v.hits.len(),v.bindings.len()),(3,2));assert!(unambiguous_binding("Did each moss token return to the yard?",&a).is_err());
  assert!(unambiguous_binding("Did each moss token return to the yard yard?",&aliases()).is_err());
 }
 #[test]fn residual_frame_alias_substitution_not_synonym_or_word_order(){
  let a=unambiguous_binding("Did each moss token return to the yard?",&aliases()).unwrap();
  let b=unambiguous_binding("Did each silver tile return to the north bay?",&[alias("silver tile",AnchorKind::Class,"c9"),alias("north bay",AnchorKind::Place,"p9")]).unwrap();
  assert_eq!(a.frame,b.frame);assert_ne!(a.class_id,b.class_id);
  let c=unambiguous_binding("Did each moss token reappear to the yard?",&aliases()).unwrap();assert_ne!(a.frame,c.frame);
  let d=unambiguous_binding("Did the yard return to each moss token?",&aliases()).unwrap();assert_ne!(a.frame,d.frame);
 }
 fn teacher(f:usize,w:&[u8])->bool{
  let people=w.iter().filter(|x|*x&8!=0).map(|x|(x&1!=0,x&2!=0,x&4!=0)).collect::<Vec<_>>();
  match f{0=>people.iter().all(|(o,m,l)|*o&&!*m&&*l),1=>people.iter().any(|(_,m,l)|!*m&&*l),_=>people.iter().any(|(_,m,l)|*m&&!*l)}
 }
 #[test]fn exact_full_finite_training_and_unseen_size_four_predictions(){
  let o=ops();let train=pool(&[1,2,3]);let test=pool(&[4]);
  assert_eq!((train.len(),test.len(),candidates(&o).unwrap().len()),(804,3546,162));
  let mut label_counts=vec![];
  for f in 0..3{
   let mut ms=vec![];
   let state=loop{
    let l=replay(&o,&ms).unwrap();
    let Some(i)=l.next else{break l};
    ms.push(Measurement{index:i,label:Some(teacher(f,&train[i]))});
    assert!(ms.len()<=64);
   };
   label_counts.push(ms.len());assert_eq!(state.behavior_classes,1);
   for w in &test{assert_eq!(consensus(&o,&state.alive,w).unwrap(),Some(teacher(f,w)));}
  }
  assert_eq!(label_counts,vec![12,7,7]);
 }
 #[test]fn no_unknown_conflict_or_invalid_domain_admission(){
  let mut o=ops();let l=replay(&o,&[]).unwrap();let i=l.next.unwrap();
  let unknown=replay(&o,&[Measurement{index:i,label:None}]).unwrap();
  assert_eq!(unknown.alive,l.alive);assert_ne!(unknown.next,Some(i));
  assert!(replay(&o,&[Measurement{index:i,label:Some(true)},Measurement{index:i,label:Some(false)}]).is_err());
  assert!(replay(&o,&[Measurement{index:999999,label:Some(true)}]).is_err());
  assert_eq!(consensus(&o,&l.alive,&[15]).unwrap(),None);
  for w in [vec![],vec![1],vec![13;5],vec![32]]{assert_eq!(consensus(&o,&l.alive,&w).unwrap(),None);}
  o.push(o[0].clone());assert!(candidates(&o).is_err());
 }
 #[test]fn active_evidence_challenge_conflict_and_supersession_replay(){
  let o=ops();let initial=replay_active_evidence(&o,&[]).unwrap();let i=initial.next.unwrap();
  let label=Measurement{index:i,label:Some(true)};
  let a=replay_active_evidence(&o,&[label.clone()]).unwrap();
  assert_eq!(a,replay(&o,&[label.clone()]).unwrap());
  assert_eq!(a,replay_active_evidence(&o,&[label.clone(),Measurement{index:i,label:None},label.clone()]).unwrap());
  assert!(replay_active_evidence(&o,&[label,Measurement{index:i,label:Some(false)}]).unwrap_err().contains("conflicting"));
  // After independently validated supersession, only the replacement
  // remains active. All selection and surviving candidates are recomputed.
  let revised=replay_active_evidence(&o,&[Measurement{index:i,label:Some(false)}]).unwrap();
  assert_ne!(a.alive,revised.alive);
  assert_eq!(revised,replay(&o,&[Measurement{index:i,label:Some(false)}]).unwrap());
  let j=(i+1)%pool(&[1,2,3]).len();
  assert!(replay(&o,&[Measurement{index:j,label:None}]).is_err());
  assert!(replay_active_evidence(&o,&[Measurement{index:j,label:None}]).is_ok());
 }
 #[test]fn behavior_equivalent_operators_retain_distinct_raw_ids(){
  let mut o=ops();let mut dup=o[0].clone();dup.id="different-proof-id".into();dup.evidence_id="independent-proof".into();o.push(dup);
  let orig=replay(&ops(),&[]).unwrap();let both=replay(&o,&[]).unwrap();
  assert_eq!(orig.next,both.next);assert_eq!(orig.behavior_classes,both.behavior_classes);assert_eq!(both.alive.len(),orig.alive.len()+27);
 }
}
