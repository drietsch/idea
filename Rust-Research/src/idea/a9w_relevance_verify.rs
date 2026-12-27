//! Independent finite relevance receipt checker. No call to the producer's
//! anchor/index/selection functions. Inputs must already carry complete
//! authenticated source and independently enumerated physical-path receipts.
//! Known-class complements on unresolved paths do not certify absence.
use super::{Res,a9r_catalog::{FragmentCatalog,Shape,Lexical,FragmentBody,Support},
 a9t_star::Context,a9u_compose::PathAlternative,
 a9w_relevance::{ContextDirectory,AnchorIndex,RelevanceReceipt}};
use serde_json::{Value,json};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};

const BODY_MAX:usize=100_000;
const WITNESS_MAX:usize=150_000;
const WORK_MAX:usize=2_000_000;
const REQUEST_MAX:usize=1_000_000;
const PAIRS_MAX:usize=4_000_000;
const UNION_MAX:usize=50_000;
type Key=(Shape,Context,Option<String>);
struct RawBody<'a>{shape:&'a Shape,lexical:&'a Lexical,context:Context}
fn require(ok:bool,reason:&'static str)->Res<()> {if ok{Ok(())}else{Err(reason.into())}}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn digest<T:serde::Serialize>(x:&T)->Res<String>{
 Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(x)?)))
}
fn add(n:&mut usize,x:usize,cap:usize)->Res<()>{
 *n=n.checked_add(x).ok_or("A9w verifier count overflow")?;
 require(*n<=cap,"A9w verifier resource ceiling")
}
fn manifest_member(ids:&[String],support:&Support,seen:&mut BTreeSet<String>,witness_count:&mut usize,work:&mut usize)->Res<()> {
 require(!ids.is_empty()&&ids.len()==support.witness_count&&support.document_count>0&&support.document_count<=ids.len(),"A9w verifier malformed member support")?;
 require(ids.windows(2).all(|p|p[0]<p[1]),"A9w verifier unsorted witness IDs")?;
 for id in ids {
  add(witness_count,1,WITNESS_MAX)?;add(work,1,WORK_MAX)?;
  require(hex(id)&&seen.insert(id.clone()),"A9w verifier duplicate or malformed member")?;
 }
 Ok(())
}
fn raw_anchor<'a>(body:&'a FragmentBody,context:Context)->Res<RawBody<'a>>{
 let v=body.vertices.first().ok_or("A9w verifier empty body")?;
 require(body.vertices.iter().enumerate().all(|(i,x)|i==x.vertex)&&!v.shape.upos.is_empty()&&!v.shape.xpos.is_empty()&&!body.semantic_claim&&body.complete_basic_stars_only,"A9w verifier malformed first vertex/body authority")?;
 if let Lexical::Literal{lemma_sha256}=&v.lexical{require(hex(lemma_sha256),"A9w verifier malformed literal digest")?}
 Ok(RawBody{shape:&v.shape,lexical:&v.lexical,context})
}
fn lexical_key(x:&RawBody<'_>)->Option<String>{
 match x.lexical{Lexical::Literal{lemma_sha256}=>Some(lemma_sha256.clone()),Lexical::Slot{..}=>None}
}

/// Reconstruct every anchor membership from raw source directory data.
fn audit_directory<'a>(base:&'a FragmentCatalog,context:&'a ContextDirectory,index:&AnchorIndex)->Res<(BTreeMap<&'a str,RawBody<'a>>,usize,usize)>{
 require(context.schema=="idea-a9w-context-directory-v1","A9w verifier source directory schema")?;
 for h in [&context.source_sha256,&context.license_sha256,&context.producer_inventory_sha256,&context.independent_inventory_sha256,&context.denominator_sha256,&context.resource_contract_sha256]{
  require(hex(h),"A9w verifier malformed source pin")?;
 }
 let body_count=base.entries.len().checked_add(context.entries.len()).ok_or("A9w verifier body overflow")?;
 require(body_count>0&&body_count<=BODY_MAX,"A9w verifier body count")?;
 let mut bodies=BTreeMap::<&str,RawBody<'_>>::new();
 let mut members=BTreeSet::<String>::new();
 let mut witnesses=0usize;let mut work=0usize;
 for(id,e)in &base.entries{
  add(&mut work,1,WORK_MAX)?;
  require(hex(id)&&digest(&serde_json::to_value(&e.body)?)?==*id,"A9w verifier base body identity mismatch")?;
  manifest_member(&e.witness_sha256,&e.support,&mut members,&mut witnesses,&mut work)?;
  require(bodies.insert(id,raw_anchor(&e.body,Context::Plain)?).is_none(),"A9w verifier duplicate base body")?;
 }
 for(id,e)in &context.entries{
  add(&mut work,1,WORK_MAX)?;
  let raw=json!({"body":e.body,"contexts":e.contexts,"incoming_contexts":e.incoming_contexts,"outbound_contexts":e.outbound_contexts,"owner_partition":e.owner_partition});
  require(hex(id)&&digest(&raw)?==*id,"A9w verifier contextual body identity mismatch")?;
  require(e.contexts.len()==e.body.vertices.len()&&e.incoming_contexts.len()==e.body.vertices.len()&&e.outbound_contexts.len()==e.body.vertices.len(),"A9w verifier contextual vector mismatch")?;
  let context=e.contexts.first().ok_or("A9w verifier empty contextual body")?.clone();
  manifest_member(&e.witness_sha256,&e.support,&mut members,&mut witnesses,&mut work)?;
  require(bodies.insert(id,raw_anchor(&e.body,context)?).is_none(),"A9w verifier overlapping catalogue body")?;
 }
 // Validate the producer directory as a bijection against raw body IDs.
 // Every individual posting member must have the anchor re-derived from
 // its original typed first vertex, not the producer's key helper.
 require(serde_json::to_vec(index)?.len()<=128*1024*1024,"A9w verifier index byte limit")?;
 require(index.postings.windows(2).all(|p|p[0].anchor<p[1].anchor),"A9w verifier noncanonical posting order")?;
 let mut buckets=BTreeSet::<Key>::new();let mut posted=BTreeSet::<&str>::new();
 for posting in &index.postings{
  add(&mut work,1,WORK_MAX)?;
  let key=(posting.anchor.shape.clone(),posting.anchor.context.clone(),posting.anchor.lemma_sha256.clone());
  require(buckets.insert(key.clone())&&!posting.ids.is_empty()&&posting.ids.len()<=BODY_MAX,"A9w verifier duplicate/empty posting key")?;
  require(posting.ids.windows(2).all(|p|p[0]<p[1]),"A9w verifier unsorted or duplicate posting members")?;
  for id in &posting.ids{
   add(&mut work,1,WORK_MAX)?;
   let b=bodies.get(id.as_str()).ok_or("A9w verifier extra posting member")?;
   require(posted.insert(id.as_str())&&(&key.0,&key.1,&key.2)==(b.shape,&b.context,&lexical_key(b)),
    "A9w verifier wrong or duplicate posting member")?;
  }
 }
 require(posted.len()==bodies.len()&&bodies.keys().all(|id|posted.contains(id)),"A9w verifier missing posting member")?;
 Ok((bodies,witnesses,work))
}
pub(super) fn verify_index(base:&FragmentCatalog,context:&ContextDirectory,index:&AnchorIndex)->Res<Value>{
 let (bodies,witnesses,work)=audit_directory(base,context,index)?;
 Ok(json!({"schema":"a9w-independent-index-bijection-v1","index_bijection_verified":true,
  "body_count":bodies.len(),"witness_count":witnesses,"source_directory_accounting_operations":work,
  "syntax_candidate_admitted":false,"source_truth_verified":false,"semantic_claim":false}))
}
/// Exact exhaustive raw-body/path complement replay. No positive syntax admission.
/// An Err refuses the entire certificate; no partial inventory returned.
pub(super) fn verify_relevance(base:&FragmentCatalog,context:&ContextDirectory,index:&AnchorIndex,
 paths:&[PathAlternative],receipt:&RelevanceReceipt)->Res<Value>{
 verify_relevance_inner(base,context,index,paths,receipt,None)
}
/// Independent scan's exact selected IDs; no producer-selected list is used
/// as input. Hash/count/complement checks remain the frozen A9w contract.
pub(super) fn verify_relevance_selected(base:&FragmentCatalog,context:&ContextDirectory,index:&AnchorIndex,
 paths:&[PathAlternative],receipt:&RelevanceReceipt)->Res<(Value,Vec<Vec<String>>)>{
 let mut selected=Vec::new();let v=verify_relevance_inner(base,context,index,paths,receipt,Some(&mut selected))?;Ok((v,selected))
}
fn verify_relevance_inner(base:&FragmentCatalog,context:&ContextDirectory,index:&AnchorIndex,
 paths:&[PathAlternative],receipt:&RelevanceReceipt,mut inventory:Option<&mut Vec<Vec<String>>>)->Res<Value>{
 require(!receipt.syntax_candidate_admitted,"A9w verifier received forbidden syntax admission")?;
 require(serde_json::to_vec(receipt)?.len()<=3*1024*1024,"A9w verifier receipt byte limit")?;
 let body_count=base.entries.len().checked_add(context.entries.len()).ok_or("A9w verifier body overflow")?;
 require(body_count>0&&body_count<=BODY_MAX&&body_count==receipt.body_count,"A9w verifier body count")?;
 require(!paths.is_empty()&&paths.len()<=128&&paths.len()==receipt.paths.len(),"A9w verifier path count")?;
 let estimated_pairs=body_count.checked_mul(paths.len()).ok_or("A9w verifier body-path overflow")?;
 require(estimated_pairs<=PAIRS_MAX,"A9w verifier body-path certificate cap")?;
 let (bodies,witnesses,work)=audit_directory(base,context,index)?;
 require(witnesses==receipt.witness_count,"A9w verifier witness denominator mismatch")?;
 // Derive query-side match classes without producer's key builder or
 // postings. Compare each actual body directly to a structural bag of
 // exact typed class lemma sets at every supplied physical path.
 let mut path_ids=BTreeSet::<&str>::new();let mut union=BTreeSet::<&str>::new();
 let mut pairs=0usize;let mut operations=0usize;let mut examined=0usize;
 let mut weak_selected=0usize;let mut all_resolved=true;
 for(p,r)in paths.iter().zip(&receipt.paths){
  require(!p.path_id.is_empty()&&path_ids.insert(p.path_id.as_str())&&r.path_id==p.path_id,"A9w verifier aliased path ID/order")?;
  require(p.components.len()<=16&&p.choices.len()<=16,"A9w verifier token cap")?;
  let mut typed=BTreeMap::<(Shape,Context),BTreeSet<&str>>::new();
  let unresolved=p.unresolved||p.components.is_empty()||p.components.iter().any(|c|c.is_empty())||p.choices.iter().any(|c|c.unresolved_reason.is_some());
  let mut virtual_component=p.choices.iter().flat_map(|x|&x.ownership).any(|x|x.virtual_component);
  for classes in &p.components{
   require(classes.len()<=8,"A9w verifier class cap")?;
   for c in classes{
    add(&mut operations,2,REQUEST_MAX)?;
    require(hex(&c.lemma_sha256),"A9w verifier malformed class lemma digest")?;
    virtual_component|=matches!(c.context,Context::Wrapper{virtual_component:true,..});
    typed.entry((Shape{upos:c.upos.clone(),xpos:c.xpos.clone(),feats:c.feats.clone()},c.context.clone())).or_default().insert(&c.lemma_sha256);
   }
  }
  // Two key families: one slot key per structural pair; one literal key
  // for each distinct exact lemma in that structural pair.
  let keys=typed.len().checked_add(typed.values().map(BTreeSet::len).sum()).ok_or("A9w verifier key overflow")?;
  add(&mut operations,keys,REQUEST_MAX)?;
  let(mut selected,mut omitted)=(Vec::new(),Vec::new());
  for(id,b)in &bodies{
   add(&mut pairs,1,PAIRS_MAX)?;add(&mut operations,1,REQUEST_MAX)?;
   let found=typed.get(&(b.shape.clone(),b.context.clone())).is_some_and(|lemmas|match b.lexical{
    Lexical::Slot{..}=>!lemmas.is_empty(),Lexical::Literal{lemma_sha256}=>lemmas.contains(lemma_sha256.as_str())});
   if found{
    selected.push(*id);add(&mut examined,1,REQUEST_MAX)?;add(&mut operations,1,REQUEST_MAX)?;
    union.insert(*id);require(union.len()<=UNION_MAX,"A9w verifier global relevant union cap")?;
    let reusable=if let Some(e)=base.entries.get(*id){e.support.reusable}else{context.entries.get(*id).ok_or("A9w verifier missing context body")?.support.reusable};
    weak_selected+=usize::from(!reusable);
   }else{omitted.push(*id)}
  }
  require(r.selected_count==selected.len()&&r.selected_sha256==digest(&selected)?&&r.omitted_count==omitted.len()&&r.omitted_sha256==digest(&omitted)?,"A9w verifier exact complement mismatch")?;
  require(r.unresolved==unresolved&&r.has_virtual==virtual_component,"A9w verifier path uncertainty mismatch")?;
  all_resolved&=!unresolved;
  if let Some(selected_inventory)=inventory.as_deref_mut(){selected_inventory.push(selected.into_iter().map(str::to_owned).collect());}
 }
 require(receipt.union_count==union.len()&&receipt.union_sha256==digest(&union.iter().copied().collect::<Vec<_>>())?
  &&receipt.postings_examined==examined&&receipt.key_operations==operations&&receipt.has_unresolved==!all_resolved,
  "A9w verifier union or resource receipt mismatch")?;
 require(pairs==estimated_pairs,"A9w verifier incomplete exhaustive body-path replay")?;
 Ok(json!({"schema":"a9w-independent-anchor-complement-v1","index_bijection_verified":true,
  "known_class_complements_verified":true,"all_paths_resolved":all_resolved,"complete_omission_necessity_verified":all_resolved,
  "body_count":body_count,"witness_count":witnesses,"path_count":paths.len(),"body_path_checks":pairs,
  "omitted_body_path_pairs":pairs-examined,"selected_body_path_pairs":examined,"weak_selected_body_path_pairs":weak_selected,
  "source_directory_accounting_operations":work,"key_operations":operations,"union_count":union.len(),
  "syntax_candidate_admitted":false,"placement_closure_verified":false,"source_truth_verified":false,"semantic_claim":false}))
}

#[cfg(test)]
mod tests{
 use super::*;
 use super::super::a9w_relevance::{build_index,diagnose,ContextEntry};
 use super::super::a9r_catalog::{CatalogEntry,Vertex,Incoming,OpenPort};
 use super::super::a9v_owner_partition::{OwnerGroup,OwnerRole};
 use super::super::a9u_compose::ComponentClass;

 fn h(n:usize)->String{format!("{n:064x}")}
 fn shape(n:usize)->Shape{
  Shape{upos:"NOUN".into(),xpos:"NN".into(),feats:BTreeMap::from([("invented_number".into(),format!("n{n}"))])}
 }
 fn wrapper(virtual_component:bool)->Context{Context::Wrapper{variant_id:"invented-wrapper".into(),ordinal:1,arity:2,virtual_component}}
 fn body(sh:Shape,lexical:Lexical,nonce:usize)->FragmentBody{
  let abstraction=if matches!(lexical,Lexical::Slot{..}){"abstract"}else{"literal"};
  let outbound_open=if nonce==0{vec![]}else{vec![OpenPort{state:"open".into(),relation:format!("invented-{nonce}"),endpoint_shape:shape(9),child_before_head:false,adjacent:true}]};
  FragmentBody{kind:"root_singleton".into(),vertices:vec![Vertex{vertex:0,shape:sh,protected:false,lexical,incoming:Incoming::Root{relation:"root".into()},outbound_open,
    outbound_state:if nonce==0{"closed_complete_basic_star".into()}else{"open".into()}}],
    edges:vec![],order_pairs:vec![],abstraction:abstraction.into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true}
 }
 fn support(reusable:bool)->Support{Support{document_count:if reusable{2}else{1},witness_count:if reusable{2}else{1},slots:BTreeMap::new(),reusable}}
 fn empty()->(FragmentCatalog,ContextDirectory){
  (FragmentCatalog{catalog_sha256:h(1),aggregate_sha256:h(2),receipt_sha256:h(3),entries:BTreeMap::new()},
  ContextDirectory{schema:"idea-a9w-context-directory-v1".into(),source_sha256:h(4),license_sha256:h(5),producer_inventory_sha256:h(6),independent_inventory_sha256:h(7),denominator_sha256:h(8),resource_contract_sha256:h(9),entries:BTreeMap::new()})
 }
 fn catalog()->(FragmentCatalog,ContextDirectory,BTreeMap<String,(usize,Option<usize>,usize)>){
  let(mut b,mut c)=empty();let mut raw=BTreeMap::new();
  // Exhaustively enumerate a finite authored body space: shape, literal/slot,
  // plain/exact/virtual context; weak and reusable support retained.
  let mut i=0;
  for sh in 0..2{for lit in [None,Some(1),Some(2)]{for own in 0..3{
    if own>0&&lit.is_none(){continue} // contextual slots cannot bind wrappers
    i+=1;
    let lexical=lit.map_or(Lexical::Slot{slot:0},|n|Lexical::Literal{lemma_sha256:h(n)});
    let f=body(shape(sh),lexical,0);
    let s=support(i%3==0);let witnesses=(0..s.witness_count).map(|w|h(1_000+2*i+w)).collect();
    let id=if own==0{
     let id=digest(&serde_json::to_value(&f).unwrap()).unwrap();
     b.entries.insert(id.clone(),CatalogEntry{body:f,support:s,witness_sha256:witnesses});id
    }else{
     let cx=wrapper(own==2);
     let e=ContextEntry{body:f,contexts:vec![cx.clone()],incoming_contexts:vec![None],outbound_contexts:vec![vec![]],
      owner_partition:vec![OwnerGroup{variant_id:"invented-wrapper".into(),arity:2,alignment:if own==2{"virtual_replace_whole"}else{"exact_partition"}.into(),
      roles:vec![OwnerRole::Vertex{center:0,shape:shape(sh),context:cx}]}],support:s,witness_sha256:witnesses};
     let id=digest(&json!({"body":e.body,"contexts":e.contexts,"incoming_contexts":e.incoming_contexts,"outbound_contexts":e.outbound_contexts,"owner_partition":e.owner_partition})).unwrap();
     c.entries.insert(id.clone(),e);id
    };
    assert!(raw.insert(id,(sh,lit,own)).is_none());
  }}}
  (b,c,raw)
 }
 fn class(sh:usize,lemma:usize,own:usize)->ComponentClass{
  let sh=shape(sh);
  ComponentClass{class_id:format!("invented-{lemma}-{own}"),form:"invented".into(),lemma:"invented".into(),lemma_sha256:h(lemma),
  upos:sh.upos,xpos:sh.xpos,feats:sh.feats,member_ids:vec!["invented".into()],admitted_member_ids:vec![],admitted:false,span_index:0,
  context:if own==0{Context::Plain}else{wrapper(own==2)}}
 }
 fn path(id:usize,d:&[(usize,usize,usize)])->PathAlternative{
  PathAlternative{path_id:format!("invented-p{id}"),choices:vec![],components:vec![d.iter().map(|(s,l,c)|class(*s,*l,*c)).collect()],unresolved:false,has_wrapper:d.iter().any(|d|d.2>0)}
 }
 #[test]fn raw_finite_oracle_and_complete_complement_replay(){
  let(b,c,raw)=catalog();let idx=build_index(&b,&c).unwrap();
  let possibilities=(0..2).flat_map(|sh|(1..=3).flat_map(move|l|(0..3).map(move|o|(sh,l,o)))).collect::<Vec<_>>();
  let mut checks=0;let mut selected_pairs=0;
  // All ordered two-class combinations, including duplicates, ambiguity,
  // virtual and weak classes. Oracle compares unencoded numeric triples,
  // not either implementation's anchor or posting representation.
  for a in &possibilities{for z in &possibilities{
   let p=path(1,&[*a,*z]);let receipt=diagnose(&b,&c,&idx,&[p.clone()]).unwrap();
   let want=raw.iter().filter(|(_,r)|[a,z].iter().any(|x|x.0==r.0&&x.2==r.2&&r.1.is_none_or(|l|l==x.1))).map(|(id,_)|id).collect::<Vec<_>>();
   let omitted=raw.keys().filter(|id|!want.contains(id)).collect::<Vec<_>>();
   assert_eq!((receipt.paths[0].selected_count,receipt.paths[0].omitted_count),(want.len(),omitted.len()));
   assert_eq!(receipt.paths[0].selected_sha256,digest(&want).unwrap());
   assert_eq!(receipt.paths[0].omitted_sha256,digest(&omitted).unwrap());
   let v=verify_relevance(&b,&c,&idx,&[p],&receipt).unwrap();
   assert_eq!(v["body_path_checks"],raw.len());
   assert_eq!(v["syntax_candidate_admitted"],false);checks+=raw.len();selected_pairs+=want.len();
  }}
  assert_eq!(checks,4536);assert_eq!(selected_pairs,618);
 }
 #[test]fn malformed_or_tampered_posting_receipt_and_path_refuse(){
  let(b,c,_)=catalog();let idx=build_index(&b,&c).unwrap();let paths=[path(1,&[(0,1,0)]),path(2,&[(1,2,2)])];
  let r=diagnose(&b,&c,&idx,&paths).unwrap();assert!(verify_relevance(&b,&c,&idx,&paths,&r).is_ok());
  let mut bad=idx.clone();bad.postings.pop();assert!(verify_index(&b,&c,&bad).is_err());
  let mut bad=idx.clone();bad.postings.push(bad.postings[0].clone());assert!(verify_index(&b,&c,&bad).is_err());
  let mut bad=idx.clone();bad.postings[0].ids=bad.postings[1].ids.clone();assert!(verify_index(&b,&c,&bad).is_err());
  let mut bad=idx.clone();bad.postings.reverse();assert!(verify_index(&b,&c,&bad).is_err());
  let mut bad=r.clone();bad.paths[0].omitted_sha256=h(0);assert!(verify_relevance(&b,&c,&idx,&paths,&bad).is_err());
  let mut bad=r.clone();bad.key_operations+=1;assert!(verify_relevance(&b,&c,&idx,&paths,&bad).is_err());
  let mut bad=r.clone();bad.syntax_candidate_admitted=true;assert!(verify_relevance(&b,&c,&idx,&paths,&bad).is_err());
  let mut bad=r.clone();bad.union_sha256=h(0);assert!(verify_relevance(&b,&c,&idx,&paths,&bad).is_err());
  let mut bad=r.clone();bad.paths[1].has_virtual=false;assert!(verify_relevance(&b,&c,&idx,&paths,&bad).is_err());
  let mut bad=c.clone();bad.entries.values_mut().next().unwrap().witness_sha256.push(h(9));assert!(verify_index(&b,&bad,&idx).is_err());
  let mut bad=b.clone();bad.entries.values_mut().next().unwrap().body.semantic_claim=true;assert!(verify_index(&bad,&c,&idx).is_err());
  assert!(verify_relevance(&b,&c,&idx,&[],&r).is_err());
  let paths=[paths[0].clone(),paths[0].clone()];assert!(verify_relevance(&b,&c,&idx,&paths,&r).is_err());
 }
 #[test]fn unresolved_path_never_certifies_global_omission_necessity(){
  let(b,c,_)=catalog();let idx=build_index(&b,&c).unwrap();
  let mut p=path(1,&[(0,1,2)]);p.unresolved=true;
  let r=diagnose(&b,&c,&idx,&[p.clone()]).unwrap();
  let v=verify_relevance(&b,&c,&idx,&[p],&r).unwrap();
  assert_eq!(v["known_class_complements_verified"],true);
  assert_eq!(v["complete_omission_necessity_verified"],false);
  assert_eq!(v["placement_closure_verified"],false);
 }
 #[test]fn exact_actual_union_and_pair_ceiling_refusals(){
  // 50,001 distinct authored predicates, split across two disjoint
  // typed classes; each path individually fits, their exact union fails.
  let (mut b,c)=empty();
  for i in 0..50_001{
   let f=body(shape(i%2),Lexical::Literal{lemma_sha256:h(1)},i+1);
   let id=digest(&serde_json::to_value(&f).unwrap()).unwrap();
   assert!(b.entries.insert(id,CatalogEntry{body:f,support:support(false),witness_sha256:vec![h(100_000+i)]}).is_none());
  }
  let idx=build_index(&b,&c).unwrap();
  let p1=path(1,&[(0,1,0)]);let p2=path(2,&[(1,1,0)]);
  let a=diagnose(&b,&c,&idx,&[p1.clone()]).unwrap();let z=diagnose(&b,&c,&idx,&[p2.clone()]).unwrap();
  assert_eq!(a.union_count+z.union_count,50_001);
  assert!(verify_relevance(&b,&c,&idx,&[p1.clone()],&a).is_ok());
  assert!(verify_relevance(&b,&c,&idx,&[p2.clone()],&z).is_ok());
  let mut forged=a.clone();forged.paths.extend(z.paths);forged.union_count=50_001;
  forged.postings_examined+=z.postings_examined;forged.key_operations+=z.key_operations;
  assert!(verify_relevance(&b,&c,&idx,&[p1.clone(),p2],&forged).is_err());
  let mut many=forged.clone();many.paths.resize(81,many.paths[0].clone());
  assert!(verify_relevance(&b,&c,&idx,&vec![p1;81],&many).is_err());
  let mut n=usize::MAX;assert!(add(&mut n,1,usize::MAX).is_err());
 }
}
