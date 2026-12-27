//! A9w exact anchor relevance diagnostic. A necessary-key certificate is
//! not a placement, syntax, meaning, or world admission. Source authority,
//! immutable byte pinning, and independent physical path replay belong to
//! the caller; this module recomputes complete body/posting inventory.
use super::{Res,sha};
use super::a9r_catalog::{FragmentCatalog,FragmentBody,Shape,Lexical,Support,fragment_body_sha};
use super::a9t_star::{Context,StarEntry};
use super::a9v_owner_partition::{OwnerPartition,expected_wrapper_roles,validate_partition};
use super::a9u_compose::PathAlternative;
use serde::{Deserialize,Serialize};
use std::collections::{BTreeMap,BTreeSet};

pub(super) const MAX_BODIES:usize=100_000;
pub(super) const MAX_WITNESSES:usize=150_000;
pub(super) const MAX_VALIDATION:usize=2_000_000;
pub(super) const MAX_POSTING_MEMBERS:usize=100_000;
pub(super) const MAX_INDEX_BYTES:usize=128*1024*1024;
pub(super) const MAX_UNION:usize=50_000;
pub(super) const MAX_POSTINGS_EXAMINED:usize=1_000_000;
pub(super) const MAX_KEY_OPERATIONS:usize=1_000_000;
pub(super) const MAX_RECEIPT_BYTES:usize=3*1024*1024;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ContextDirectory{
 pub(super) schema:String,pub(super) source_sha256:String,pub(super) license_sha256:String,
 pub(super) producer_inventory_sha256:String,pub(super) independent_inventory_sha256:String,
 pub(super) denominator_sha256:String,pub(super) resource_contract_sha256:String,
 pub(super) entries:BTreeMap<String,ContextEntry>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ContextEntry{
 pub(super) body:FragmentBody,pub(super) contexts:Vec<Context>,
 pub(super) incoming_contexts:Vec<Option<Context>>,pub(super) outbound_contexts:Vec<Vec<Context>>,
 pub(super) owner_partition:OwnerPartition,pub(super) support:Support,pub(super) witness_sha256:Vec<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(super) struct Anchor{pub(super) shape:Shape,pub(super) context:Context,pub(super) lemma_sha256:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Posting{pub(super) anchor:Anchor,pub(super) ids:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct AnchorIndex{pub(super) postings:Vec<Posting>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct PathReceipt{
 pub(super) path_id:String,pub(super) selected_count:usize,pub(super) selected_sha256:String,
 pub(super) omitted_count:usize,pub(super) omitted_sha256:String,pub(super) unresolved:bool,pub(super) has_virtual:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct RelevanceReceipt{
 pub(super) paths:Vec<PathReceipt>,pub(super) union_count:usize,pub(super) union_sha256:String,
 pub(super) body_count:usize,pub(super) witness_count:usize,pub(super) postings_examined:usize,
 pub(super) key_operations:usize,pub(super) has_unresolved:bool,pub(super) syntax_candidate_admitted:bool,
}

fn need(x:bool,msg:&str)->Res<()> {if x{Ok(())}else{Err(msg.into())}}
fn hash_ok(x:&str)->bool{x.len()==64&&x.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn meter(n:&mut usize,k:usize,limit:usize,what:&str)->Res<()>{*n=n.checked_add(k).ok_or("A9w work counter overflow")?;need(*n<=limit,what)}
fn anchor(body:&FragmentBody,context:&Context)->Res<Anchor>{
 let first=body.vertices.first().ok_or("A9w empty body")?;
 need(first.vertex==0&&body.vertices.iter().enumerate().all(|(i,v)|i==v.vertex),"A9w noncanonical mapped vertex order")?;
 need(!first.shape.upos.is_empty()&&!first.shape.xpos.is_empty(),"A9w invalid anchor shape")?;
 let lemma_sha256=match &first.lexical{Lexical::Literal{lemma_sha256}=>{need(hash_ok(lemma_sha256),"A9w malformed literal digest")?;Some(lemma_sha256.clone())},Lexical::Slot{..}=>None};
 Ok(Anchor{shape:first.shape.clone(),context:context.clone(),lemma_sha256})
}
fn canonical_context_id(e:&ContextEntry)->Res<String>{
 sha(&serde_json::json!({"body":e.body,"contexts":e.contexts,"incoming_contexts":e.incoming_contexts,
 "outbound_contexts":e.outbound_contexts,"owner_partition":e.owner_partition}))
}
fn validate_context(e:&ContextEntry,id:&str)->Res<()>{
 need(e.contexts.len()==e.body.vertices.len(),"A9w malformed context inventory")?;
 need(canonical_context_id(e)?==id,"A9w context predicate digest mismatch")?;
 let star=StarEntry{body:e.body.clone(),contexts:e.contexts.clone(),incoming_contexts:e.incoming_contexts.clone(),
 outbound_contexts:e.outbound_contexts.clone(),support:e.support.clone(),witness_sha256:vec![]};
 let roles=expected_wrapper_roles(&star)?;
 validate_partition(&roles,&e.owner_partition)?;
 Ok(())
}
fn members(ids:&[String],s:&Support,work:&mut usize,all:&mut BTreeSet<String>)->Res<()>{
 need(!ids.is_empty()&&s.witness_count==ids.len()&&s.document_count>0&&s.document_count<=ids.len(),"A9w inconsistent witness support")?;
 need(ids.windows(2).all(|p|p[0]<p[1]),"A9w unsorted/duplicate member IDs")?;
 for id in ids {
  meter(work,1,MAX_VALIDATION,"A9w global validation work cap")?;
  need(hash_ok(id)&&all.insert(id.clone()),"A9w malformed or duplicate full witness ID")?;
  need(all.len()<=MAX_WITNESSES,"A9w global witness cap")?;
 }
 Ok(())
}

pub(super) fn build_index(base:&FragmentCatalog,context:&ContextDirectory)->Res<AnchorIndex>{
 let (p,_,_)=directory(base,context)?;let index=AnchorIndex{postings:p.into_iter().map(|(anchor,ids)|Posting{anchor,ids}).collect()};
 need(serde_json::to_vec(&index)?.len()<=MAX_INDEX_BYTES,"A9w serialized index byte cap")?;Ok(index)
}
fn directory(base:&FragmentCatalog,context:&ContextDirectory)->Res<(BTreeMap<Anchor,Vec<String>>,BTreeSet<String>,usize)>{
 need(context.schema=="idea-a9w-context-directory-v1","A9w directory schema mismatch")?;
 for s in [&context.source_sha256,&context.license_sha256,&context.producer_inventory_sha256,&context.independent_inventory_sha256,&context.denominator_sha256,&context.resource_contract_sha256]{need(hash_ok(s),"A9w malformed source commitment")?;}
 let total=base.entries.len().checked_add(context.entries.len()).ok_or("A9w global body counter overflow")?;
 need(total>0&&total<=MAX_BODIES,"A9w global body cap")?;
 let mut ids=BTreeSet::<String>::new();let mut witnesses=BTreeSet::new();let mut work=0;
 let mut p=BTreeMap::<Anchor,Vec<String>>::new();
 for (id,e) in &base.entries{
  meter(&mut work,1,MAX_VALIDATION,"A9w global validation work cap")?;
  need(hash_ok(id)&&fragment_body_sha(&e.body)?==*id&&ids.insert(id.clone()),"A9w invalid base body ID")?;
  members(&e.witness_sha256,&e.support,&mut work,&mut witnesses)?;
  p.entry(anchor(&e.body,&Context::Plain)?).or_default().push(id.clone());
 }
 for (id,e) in &context.entries{
  meter(&mut work,1,MAX_VALIDATION,"A9w global validation work cap")?;
  need(hash_ok(id)&&ids.insert(id.clone()),"A9w duplicate contextual body ID")?;
  validate_context(e,id)?;
  members(&e.witness_sha256,&e.support,&mut work,&mut witnesses)?;
  p.entry(anchor(&e.body,&e.contexts[0])?).or_default().push(id.clone());
 }
 let mut posted=0;
 for bucket in p.values_mut(){bucket.sort();meter(&mut posted,bucket.len(),MAX_POSTING_MEMBERS,"A9w posting inventory cap")?;meter(&mut work,bucket.len()+1,MAX_VALIDATION,"A9w global validation work cap")?;}
 need(posted==total,"A9w directory/posting inventory mismatch")?;
 Ok((p,ids,witnesses.len()))
}
fn has_virtual(path:&PathAlternative)->bool{
 path.components.iter().flatten().any(|c|matches!(c.context,Context::Wrapper{virtual_component:true,..}))
 ||path.choices.iter().flat_map(|x|&x.ownership).any(|x|x.virtual_component)
}
fn digest_ids(ids:&BTreeSet<String>)->Res<String>{sha(&ids.iter().collect::<Vec<_>>())}
fn union_add(union:&mut BTreeSet<String>,selected:&BTreeSet<String>,limit:usize)->Res<()>{union.extend(selected.iter().cloned());need(union.len()<=limit,"A9w complete all-path union exceeds cap")}
pub(super) fn diagnose(base:&FragmentCatalog,context:&ContextDirectory,index:&AnchorIndex,paths:&[PathAlternative])->Res<RelevanceReceipt>{
 diagnose_inner(base,context,index,paths,None)
}
/// Materialize the exact already-accounted selection only for the separate
/// closure diagnostic; the historical relevance route does not allocate it.
pub(super) fn diagnose_selected(base:&FragmentCatalog,context:&ContextDirectory,index:&AnchorIndex,paths:&[PathAlternative])->Res<(RelevanceReceipt,Vec<Vec<String>>)>{
 let mut selected=Vec::new();let r=diagnose_inner(base,context,index,paths,Some(&mut selected))?;Ok((r,selected))
}
fn diagnose_inner(base:&FragmentCatalog,context:&ContextDirectory,index:&AnchorIndex,paths:&[PathAlternative],mut inventory:Option<&mut Vec<Vec<String>>>)->Res<RelevanceReceipt>{
 let (expected,all,witness_count)=directory(base,context)?;
 let mut posting_map=BTreeMap::new();let mut total=0;
 for p in &index.postings{
  need(!p.ids.is_empty()&&p.ids.windows(2).all(|v|v[0]<v[1]),"A9w invalid posting member ordering")?;
  meter(&mut total,p.ids.len(),MAX_POSTING_MEMBERS,"A9w posting inventory cap")?;
  need(posting_map.insert(p.anchor.clone(),p.ids.clone()).is_none(),"A9w duplicate anchor bucket")?;
 }
 need(index.postings.windows(2).all(|p|p[0].anchor<p[1].anchor),"A9w noncanonical posting order")?;
 need(expected==posting_map&&total==all.len(),"A9w posting/directory bijection mismatch")?;
 need(serde_json::to_vec(index)?.len()<=MAX_INDEX_BYTES,"A9w serialized index byte cap")?;
 need(!paths.is_empty(),"A9w no complete path inventory")?;
 let mut unique_paths=BTreeSet::new();let mut union=BTreeSet::new();let mut postings_examined=0;
 let mut key_operations=0;let mut per=vec![];let mut unresolved=false;
 for path in paths{
  need(!path.path_id.is_empty()&&unique_paths.insert(path.path_id.clone()),"A9w missing/duplicate path identity")?;
  need(path.components.len()<=16&&path.components.iter().all(|c|c.len()<=8),"A9w path/class bound exceeded")?;
  let not_resolved=path.unresolved||path.choices.iter().any(|p|p.unresolved_reason.is_some())||path.components.is_empty()||path.components.iter().any(|p|p.is_empty());
  unresolved|=not_resolved;
  let mut keys=BTreeSet::new();
  for c in path.components.iter().flatten(){
   meter(&mut key_operations,2,MAX_KEY_OPERATIONS,"A9w key operations cap")?;
   need(hash_ok(&c.lemma_sha256),"A9w malformed class lexical digest")?;
   let shape=Shape{upos:c.upos.clone(),xpos:c.xpos.clone(),feats:c.feats.clone()};
   keys.insert(Anchor{shape:shape.clone(),context:c.context.clone(),lemma_sha256:None});
   keys.insert(Anchor{shape,context:c.context.clone(),lemma_sha256:Some(c.lemma_sha256.clone())});
  }
  let mut selected=BTreeSet::new();
  for key in keys{
   meter(&mut key_operations,1,MAX_KEY_OPERATIONS,"A9w key operations cap")?;
   if let Some(bucket)=posting_map.get(&key){
    meter(&mut postings_examined,bucket.len(),MAX_POSTINGS_EXAMINED,"A9w postings examination cap")?;
    for id in bucket{selected.insert(id.clone());}
   }
  }
  meter(&mut key_operations,all.len(),MAX_KEY_OPERATIONS,"A9w key operations cap")?;
  let omitted:BTreeSet<_>=all.difference(&selected).cloned().collect();
  need(selected.len()+omitted.len()==all.len(),"A9w incomplete complement")?;
  meter(&mut key_operations,selected.len(),MAX_KEY_OPERATIONS,"A9w key operations cap")?;
  union_add(&mut union,&selected,MAX_UNION)?;
  per.push(PathReceipt{path_id:path.path_id.clone(),selected_count:selected.len(),selected_sha256:digest_ids(&selected)?,
    omitted_count:omitted.len(),omitted_sha256:digest_ids(&omitted)?,unresolved:not_resolved,has_virtual:has_virtual(path)});
  if let Some(selected_inventory)=inventory.as_deref_mut(){selected_inventory.push(selected.into_iter().collect());}
 }
 let receipt=RelevanceReceipt{paths:per,union_count:union.len(),union_sha256:digest_ids(&union)?,
 body_count:all.len(),witness_count,postings_examined,key_operations,has_unresolved:unresolved,
 syntax_candidate_admitted:false};
 need(serde_json::to_vec(&receipt)?.len()<=MAX_RECEIPT_BYTES,"A9w receipt byte cap")?;
 Ok(receipt)
}

#[cfg(test)]
mod tests{
 use super::*;
 use super::super::a9r_catalog::{CatalogEntry,Vertex,Incoming};
 use super::super::a9u_compose::ComponentClass;
 fn h(n:usize)->String{format!("{n:064x}")}
 fn shape()->Shape{Shape{upos:"NOUN".into(),xpos:"NN".into(),feats:BTreeMap::new()}}
 fn body(lexical:Lexical,shape:Shape)->FragmentBody{
  FragmentBody{kind:"singleton".into(),vertices:vec![Vertex{vertex:0,shape,protected:false,lexical,incoming:Incoming::Root{relation:"root".into()},outbound_open:vec![],outbound_state:"closed_complete_basic_star".into()}],edges:vec![],order_pairs:vec![],abstraction:"literal".into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true}
 }
 fn catalog()->(FragmentCatalog,ContextDirectory){
  let mut entries=BTreeMap::new();
  let mut different=shape();different.feats.insert("Number".into(),"Plur".into());
  for (i,b) in [body(Lexical::Literal{lemma_sha256:h(1)},shape()),body(Lexical::Literal{lemma_sha256:h(2)},shape()),body(Lexical::Slot{slot:0},shape()),body(Lexical::Literal{lemma_sha256:h(1)},different)].into_iter().enumerate(){
   entries.insert(fragment_body_sha(&b).unwrap(),CatalogEntry{body:b,support:Support{document_count:1,witness_count:1,slots:BTreeMap::new(),reusable:false},witness_sha256:vec![h(100+i)]});
  }
  (FragmentCatalog{catalog_sha256:h(7),aggregate_sha256:h(8),receipt_sha256:h(9),entries},
   ContextDirectory{schema:"idea-a9w-context-directory-v1".into(),source_sha256:h(1),license_sha256:h(2),producer_inventory_sha256:h(3),independent_inventory_sha256:h(4),denominator_sha256:h(5),resource_contract_sha256:h(6),entries:BTreeMap::new()})
 }
 fn path(id:&str,digest:usize)->PathAlternative{
  let sh=shape();
  PathAlternative{path_id:id.into(),choices:vec![],components:vec![vec![ComponentClass{class_id:"weak".into(),form:"invented".into(),lemma:"invented".into(),lemma_sha256:h(digest),upos:sh.upos,xpos:sh.xpos,feats:sh.feats,member_ids:vec!["weak-witness".into()],admitted_member_ids:vec![],admitted:false,span_index:0,context:Context::Plain}]],unresolved:false,has_wrapper:false}
 }
 #[test]fn slots_literals_and_weak_members_exact_union(){
  let (b,c)=catalog();let idx=build_index(&b,&c).unwrap();
  let r=diagnose(&b,&c,&idx,&[path("p1",1),path("p2",2)]).unwrap();
  assert_eq!((r.paths[0].selected_count,r.paths[0].omitted_count),(2,2));
  assert_eq!((r.paths[1].selected_count,r.union_count,r.postings_examined),(2,3,4));
  assert_eq!(r.key_operations,20);assert!(!r.syntax_candidate_admitted);
 }
 #[test]fn missing_duplicate_or_wrong_postings_refuse(){
  let (b,c)=catalog();let idx=build_index(&b,&c).unwrap();let paths=[path("p",1)];
  let mut bad=idx.clone();bad.postings.pop();assert!(diagnose(&b,&c,&bad,&paths).is_err());
  let mut bad=idx.clone();bad.postings.push(bad.postings[0].clone());assert!(diagnose(&b,&c,&bad,&paths).is_err());
  let mut bad=idx;bad.postings[0].ids=bad.postings[1].ids.clone();assert!(diagnose(&b,&c,&bad,&paths).is_err());
 }
 #[test]fn union_limit_not_per_path_and_meter_overflows(){
  let mut union=BTreeSet::new();let a=["a".to_string(),"b".into()].into_iter().collect();let b=["b".to_string(),"c".into()].into_iter().collect();
  union_add(&mut union,&a,2).unwrap();assert!(union_add(&mut union,&b,2).is_err());
  let mut n=usize::MAX;assert!(meter(&mut n,1,usize::MAX,"limit").is_err());
  let mut n=1;assert!(meter(&mut n,1,1,"limit").is_err());
 }
 #[test]fn unresolved_and_virtual_and_empty_inventory(){
  let (b,c)=catalog();let idx=build_index(&b,&c).unwrap();let mut p=path("p",1);
  p.unresolved=true;p.components[0][0].context=Context::Wrapper{variant_id:"invented".into(),ordinal:0,arity:2,virtual_component:true};
  let r=diagnose(&b,&c,&idx,&[p.clone()]).unwrap();assert!(r.has_unresolved&&r.paths[0].has_virtual&&r.union_count==0&&!r.syntax_candidate_admitted);
  assert!(diagnose(&b,&c,&idx,&[]).is_err());assert!(diagnose(&b,&c,&idx,&[p.clone(),p]).is_err());
 }
 #[test]fn support_and_identity_tamper_refuse(){
  let(mut b,c)=catalog();let e=b.entries.values_mut().next().unwrap();e.support.witness_count+=1;assert!(build_index(&b,&c).is_err());
 }
}
