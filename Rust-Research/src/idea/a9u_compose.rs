//! A9u bounded exact constraint propagation across physical and virtual components.
//! Separate from frozen A9t. Monotone branch-local impossibility proofs do not discard weak alternatives.
//! Separate from frozen A9r: provenance-equivalent exact syntactic readings
//! share a class while every underlying member remains proof evidence.
//! This quotient claims neither word-sense nor semantic equivalence.
//! This is syntax only. Search joins explicit internal edges/root commitments
//! and exact lexical classes. It never uses an open port as edge evidence.
//! Full candidate trees are then checked against every compatible fragment's
//! complete basic-star interface, including multiplicity. A separate verifier
//! must independently prove derivation soundness and finite-set exhaustion.
use super::{Res,sha};
use super::a9r_catalog::{FragmentCatalog,FragmentBody,Incoming,Lexical,Shape};
use super::a9s_lattice::{A9sLattice,a9s_verify_partition};
use super::a9t_wrapper::{WrapperCatalog,WrapperVariant,Alignment};
use super::a9t_star::{StarCatalog,StarEntry,Context};
use serde::{Deserialize,Serialize};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a9u-compose-v1";
// Match the actual upstream lexical-lattice interface, not a wider claim.
const MAX_SOURCE_BYTES:usize=1024;
const MAX_CATALOG_ENTRIES:usize=50_000;
/// Bound the catalogue prefilter work across *all* complete tokenization paths,
/// independently of the number of placements that survive the prefilter.
const MAX_CATALOG_EXAMINATIONS:usize=1_000_000;
const MAX_SPANS:usize=256;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ComposeLimits{
 pub(super) max_tokens:usize,
 pub(super) max_classes_per_span:usize,
 pub(super) max_instances:usize,
 pub(super) max_states:usize,
 pub(super) max_candidates:usize,
 /// Total diagnostic/admitting placement references plus complete class-member
 /// and admitted-member references. No evidence member may be truncated.
 pub(super) max_proof_edges:usize,
}
impl Default for ComposeLimits{fn default()->Self{Self{max_tokens:16,max_classes_per_span:8,max_instances:4096,max_states:65536,max_candidates:128,max_proof_edges:4096}}}
impl ComposeLimits{fn valid(&self)->bool{
 let d=Self::default();
 [(self.max_tokens,d.max_tokens),(self.max_classes_per_span,d.max_classes_per_span),(self.max_instances,d.max_instances),(self.max_states,d.max_states),(self.max_candidates,d.max_candidates),(self.max_proof_edges,d.max_proof_edges)].into_iter().all(|(a,b)|a>0&&a<=b)
}}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(super) struct TreeEdge{pub(super) child:usize,pub(super) head:usize,pub(super) relation:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(super) struct Tree{
 pub(super) path_id:String,
 /// Path-local basic-component indices (0..n). Physical ownership is in path_inventory.
 pub(super) span_indices:Vec<usize>,
 /// Exact lexical syntax class IDs, aligned with the selected path.
 pub(super) class_ids:Vec<String>,
 pub(super) root:usize,
 /// A directed edge per non-root token, sorted by path-local child index.
 pub(super) edges:Vec<TreeEdge>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(super) struct Instance{
 pub(super) fragment_id:String,
 /// Fragment-local vertex ID -> path-local token index.
 pub(super) mapping:Vec<usize>,
 /// Exact class ID for each local vertex, in the same order.
 pub(super) class_ids:Vec<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ClassEvidence{
 /// Global index into the quotient's complete lexical lattice.
 pub(super) span_index:usize,
 pub(super) class_id:String,
 /// Complete original source-lattice provenance membership, not a representative.
 pub(super) member_ids:Vec<String>,
 pub(super) admitted_member_ids:Vec<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Candidate{
 pub(super) candidate_id:String,
 pub(super) tree:Tree,
 /// All exactly compatible placements; includes nonadmitting diagnostics.
 pub(super) instances:Vec<Instance>,
 /// Only reusable source fragments with admitted lexical classes.
 pub(super) proof_instances:Vec<Instance>,
 pub(super) class_evidence:Vec<ClassEvidence>,
 pub(super) reusable_cover:bool,
 pub(super) lexical_admitted:bool,
 /// Conservative syntactic cue; never a semantic interpretation.
 pub(super) protected:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ComposeResult{
 pub(super) schema:String,pub(super) status:String,pub(super) complete_search:bool,
 pub(super) catalog_sha256:String,pub(super) lattice_receipt_id:String,pub(super) source_lattice_receipt_id:String,pub(super) source_sha256:String,
 pub(super) limits:ComposeLimits,pub(super) path_count:usize,pub(super) catalog_entries_examined:usize,pub(super) enumerated_instances:usize,pub(super) search_states:usize,
 pub(super) candidates:Vec<Candidate>,pub(super) diagnostics:Vec<String>,
 pub(super) path_inventory:Vec<PathAlternative>,pub(super) wrapper_catalog_sha256:String,pub(super) star_catalog_sha256:String,
 pub(super) path_problems:Vec<ProblemReceipt>,pub(super) propagation_proofs:Vec<PruneCertificate>,pub(super) propagation_counts:PropagationCounts,
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub(super) enum Parent{Root,Edge{head:usize,relation:String}}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct State{class_ids:Vec<Option<String>>,parents:Vec<Option<Parent>>}
#[derive(Clone,Debug)]
struct Placement{instance:Instance,explicit_parents:Vec<(usize,Parent)>,admitting:bool,protected:bool}
type Search<T>=Result<T,&'static str>;
struct Budget<'a>{limits:&'a ComposeLimits,states:usize,catalog_entries:usize,instances:usize,proof_edges:usize}
impl Budget<'_>{
 fn step(&mut self)->Search<()>{if self.states>=self.limits.max_states{return Err("search_state_limit")}self.states+=1;Ok(())}
 fn catalog_entry(&mut self)->Search<()>{if self.catalog_entries>=MAX_CATALOG_EXAMINATIONS{return Err("catalogue_entry_examination_limit")}self.catalog_entries+=1;Ok(())}
 fn placement(&mut self)->Search<()>{if self.instances>=self.limits.max_instances{return Err("fragment_instance_limit")}self.instances+=1;Ok(())}
 fn proof(&mut self,n:usize)->Search<()>{if n>self.limits.max_proof_edges.saturating_sub(self.proof_edges){return Err("proof_reference_limit")}self.proof_edges+=n;Ok(())}
}
fn digest(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn skip_space(s:&str,p:usize)->usize{let mut q=p;while let Some(c)=s[q..].chars().next(){if !c.is_whitespace(){break}q+=c.len_utf8();}q}

/// Verify basic non-panicking catalogue structural invariants at this boundary.
/// Source receipt/reuse authenticity is the registered catalogue's job; the
/// independent checker must also replay the actual source-backed catalogue.
fn fragment_well_formed(b:&FragmentBody)->bool{
 let n=b.vertices.len();
 if !(1..=4).contains(&n)||!b.complete_basic_stars_only||b.semantic_claim||b.scope!="unresolved"{return false}
 let mut edges=BTreeMap::new();
 for e in &b.edges{if e.child>=n||e.head>=n||e.child==e.head||e.relation.is_empty()||e.relation=="root"||edges.insert(e.child,(e.head,e.relation.as_str())).is_some(){return false}}
 let mut roots=0;
 for (i,v) in b.vertices.iter().enumerate(){
  if v.vertex!=i{return false}
  match &v.incoming{
   Incoming::Consumed{head_vertex,relation}=>if edges.get(&i)!=Some(&(*head_vertex,relation.as_str())){return false},
   Incoming::Root{relation}=>{roots+=1;if relation!="root"||edges.contains_key(&i){return false}},
   Incoming::Open{relation,..}=>if relation.is_empty()||relation=="root"||edges.contains_key(&i){return false},
  }
  if v.outbound_state!=if v.outbound_open.is_empty(){"closed_complete_basic_star"}else{"open"}{return false}
  for p in &v.outbound_open{if p.state!="open"||p.relation.is_empty()||p.relation=="root"{return false}}
 }
 if roots>1||edges.len()!=n-1{return false}
 let mut pairs=BTreeSet::new();
 for p in &b.order_pairs{if p.before>=p.after||p.after>=n||!pairs.insert((p.before,p.after)){return false}}
 if pairs.len()!=n*(n-1)/2{return false}
 // Internal directed graph cannot have a cycle, even before external joins.
 for start in 0..n{let mut seen=BTreeSet::new();let mut j=start;while let Some((head,_))=edges.get(&j){if !seen.insert(j){return false}j=*head;}}
 true
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ComponentOwnership{pub(super) ordinal:usize,pub(super) raw_start:Option<usize>,pub(super) raw_end:Option<usize>,pub(super) virtual_component:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ParentChoice{
 pub(super) span_index:usize,pub(super) start:usize,pub(super) end:usize,
 pub(super) variant_id:Option<String>,pub(super) upstream_wrapper_ids:Vec<String>,pub(super) plain_variant_links:Vec<(String,String)>,
 pub(super) unresolved_reason:Option<String>,pub(super) alignment:String,pub(super) ownership:Vec<ComponentOwnership>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ComponentClass{
 pub(super) class_id:String,pub(super) form:String,pub(super) lemma:String,pub(super) lemma_sha256:String,
 pub(super) upos:String,pub(super) xpos:String,pub(super) feats:BTreeMap<String,String>,
 pub(super) member_ids:Vec<String>,pub(super) admitted_member_ids:Vec<String>,pub(super) admitted:bool,
 pub(super) span_index:usize,pub(super) context:Context,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct PathAlternative{
 pub(super) path_id:String,pub(super) choices:Vec<ParentChoice>,pub(super) components:Vec<Vec<ComponentClass>>,
 pub(super) unresolved:bool,pub(super) has_wrapper:bool,
}
#[derive(Clone)]
struct Choice{parent:ParentChoice,components:Vec<Vec<ComponentClass>>}
fn raw_choice(si:usize,start:usize,end:usize)->ParentChoice{ParentChoice{span_index:si,start,end,variant_id:None,upstream_wrapper_ids:vec![],plain_variant_links:vec![],unresolved_reason:None,alignment:"unresolved".into(),ownership:vec![]}}
fn component_feats(s:&str)->BTreeMap<String,String>{if s=="_"{BTreeMap::new()}else{s.split('|').filter_map(|x|x.split_once('=')).map(|(k,v)|(k.to_string(),v.to_string())).collect()}}
fn upstream_matches(w:&serde_json::Value,v:&WrapperVariant)->bool{
 let Some(cs)=w.get("components").and_then(|x|x.as_array())else{return false};
 cs.len()==v.components.len()&&cs.iter().zip(&v.components).all(|(a,b)|a["form"].as_str()==Some(b.form.as_str())&&a["reading"]["lemma"].as_str()==Some(b.lemma.as_str())&&a["reading"]["upos"].as_str()==Some(b.upos.as_str())&&a["reading"]["xpos"].as_str()==Some(b.xpos.as_str())&&serde_json::to_value(component_feats(&b.feats)).ok().as_ref()==Some(&a["reading"]["feats"]))
}

/// Expand every observed parent option. An unmatched source wrapper remains
/// an unresolved competing path. No assumption that case variants match a
/// learned exact-form variant. Byte ranges are never synthesized for virtual
/// replacement outputs; parent choice consumes the whole span once.
fn choices_for(lattice:&A9sLattice,si:usize,wc:&WrapperCatalog,budget:&mut Budget<'_>)->Search<Vec<Choice>>{
 let t=&lattice.tokens[si];let mut out=Vec::new();let variants=wc.propose(&t.text);
 if variants.len()>16{return Err("wrapper_alignment_limit")}
 let actual=&lattice.source_lattice.tokens[si].wrappers;
 let mut accounted=BTreeSet::<String>::new();let mut plain_links=Vec::new();
 for v in variants{budget.step()?;
  if v.surface!=t.text||v.verify_alignment().is_err(){return Err("invalid_wrapper_catalogue_alignment")}
  if v.kind=="plain"{
   if v.components.len()!=1{return Err("invalid_plain_catalogue_variant")}
   let x=&v.components[0];
   let matches=t.classes.iter().filter(|c|x.form==c.surface&&x.lemma==c.lemma&&x.upos==c.upos&&x.xpos==c.xpos&&component_feats(&x.feats)==c.feats).map(|c|c.class_id.clone()).collect::<Vec<_>>();
   if matches.is_empty(){let mut p=raw_choice(si,t.start,t.end);p.variant_id=Some(v.id.clone());p.unresolved_reason=Some("catalogue_plain_variant_missing_from_lexical_lattice".into());out.push(Choice{parent:p,components:vec![]});}else{for cid in matches{plain_links.push((v.id.clone(),cid));}}
   continue
  }
  if v.kind!="wrapper"||!(2..=4).contains(&v.components.len())||t.text.chars().count()>32||v.components.iter().map(|c|c.form.len()).sum::<usize>()>128{return Err("wrapper_component_bound")}
  let mut p=raw_choice(si,t.start,t.end);p.variant_id=Some(v.id.clone());
  p.upstream_wrapper_ids=actual.iter().filter(|w|upstream_matches(w,v)).filter_map(|w|w["id"].as_str().map(str::to_string)).collect();p.upstream_wrapper_ids.sort();
  accounted.extend(p.upstream_wrapper_ids.iter().cloned());
  // Source-catalogue acquisition can supply a typed exact wrapper not in an
  // upstream case-derived lattice; all previously observed mismatches remain.
  let virtual_component=matches!(&v.alignment,Alignment::VirtualReplaceWhole);
  match &v.alignment{
   Alignment::ExactPartition{ranges}=>{p.alignment="exact_partition".into();p.ownership=ranges.iter().enumerate().map(|(ordinal,r)|ComponentOwnership{ordinal,raw_start:Some(t.start+r.start),raw_end:Some(t.start+r.end),virtual_component:false}).collect();},
   Alignment::VirtualReplaceWhole=>{p.alignment="virtual_replace_whole".into();p.ownership=(0..v.components.len()).map(|ordinal|ComponentOwnership{ordinal,raw_start:None,raw_end:None,virtual_component:true}).collect();},
  }
  let mut ids=v.witnesses.iter().map(|w|w.id.clone()).collect::<Vec<_>>();ids.sort();
  if ids.is_empty()||ids.windows(2).any(|p|p[0]==p[1]){return Err("invalid_wrapper_witness_inventory")}
  budget.proof(ids.len()+p.upstream_wrapper_ids.len()+p.ownership.len())?;
  let mut components=Vec::new();
  let admitting=v.reusable&&!virtual_component; // Parent-wide normalization alone does not establish a reusable component alignment.
  for (ordinal,c) in v.components.iter().enumerate(){budget.step()?;budget.proof(ids.len()+if admitting{ids.len()}else{0})?;
   components.push(vec![ComponentClass{class_id:format!("a9tc-class-{}",sha(&(si,&v.id,ordinal,c)).map_err(|_|"component_digest_error")?),form:c.form.clone(),lemma:c.lemma.clone(),lemma_sha256:digest(&c.lemma),upos:c.upos.clone(),xpos:c.xpos.clone(),feats:component_feats(&c.feats),member_ids:ids.clone(),admitted_member_ids:if admitting{ids.clone()}else{vec![]},admitted:admitting,span_index:si,context:Context::Wrapper{variant_id:v.id.clone(),ordinal,arity:v.components.len(),virtual_component}}]);
  }
  out.push(Choice{parent:p,components});
 }
 if !t.classes.is_empty(){let mut p=raw_choice(si,t.start,t.end);p.alignment="plain".into();plain_links.sort();p.plain_variant_links=plain_links;p.ownership=vec![ComponentOwnership{ordinal:0,raw_start:Some(t.start),raw_end:Some(t.end),virtual_component:false}];
  let mut classes=Vec::new();for c in &t.classes{budget.step()?;budget.proof(c.member_ids.len()+c.admitted_member_ids.len())?;classes.push(ComponentClass{class_id:c.class_id.clone(),form:c.surface.clone(),lemma:c.lemma.clone(),lemma_sha256:c.lemma_sha256.clone(),upos:c.upos.clone(),xpos:c.xpos.clone(),feats:c.feats.clone(),member_ids:c.member_ids.clone(),admitted_member_ids:c.admitted_member_ids.clone(),admitted:c.admitted,span_index:si,context:Context::Plain});}
  budget.proof(p.plain_variant_links.len()*2+1)?;out.push(Choice{parent:p,components:vec![classes]});
 }
 for w in actual{let Some(id)=w["id"].as_str()else{return Err("invalid_upstream_wrapper_id")};if !accounted.contains(id){budget.step()?;budget.proof(1)?;let mut p=raw_choice(si,t.start,t.end);p.upstream_wrapper_ids=vec![id.into()];p.unresolved_reason=Some("upstream_wrapper_without_verified_exact_catalogue_alignment".into());out.push(Choice{parent:p,components:vec![]});}}
 if out.is_empty(){let mut p=raw_choice(si,t.start,t.end);p.unresolved_reason=Some("no_component_evidence".into());out.push(Choice{parent:p,components:vec![]});}
 Ok(out)
}
fn source_paths(text:&str,lattice:&A9sLattice,wc:&WrapperCatalog,budget:&mut Budget<'_>)->Search<Vec<PathAlternative>>{
 let mut heads=BTreeMap::<usize,Vec<usize>>::new();let mut options=Vec::new();
 for(i,t)in lattice.tokens.iter().enumerate(){heads.entry(t.start).or_default().push(i);options.push(choices_for(lattice,i,wc,budget)?)}
 fn visit(text:&str,heads:&BTreeMap<usize,Vec<usize>>,options:&[Vec<Choice>],at:usize,parents:&mut Vec<ParentChoice>,components:&mut Vec<Vec<ComponentClass>>,out:&mut Vec<PathAlternative>,budget:&mut Budget<'_>)->Search<()>{
  budget.step()?;let at=skip_space(text,at);
  if at==text.len(){if !parents.is_empty(){
   let unresolved=parents.iter().any(|x|x.unresolved_reason.is_some());let has_wrapper=parents.iter().any(|x|matches!(x.alignment.as_str(),"exact_partition"|"virtual_replace_whole")||!x.upstream_wrapper_ids.is_empty());
   let n=components.iter().flat_map(|x|x.iter()).map(|c|c.member_ids.len()+c.admitted_member_ids.len()+1).sum::<usize>()+parents.iter().map(|p|p.ownership.len()+p.upstream_wrapper_ids.len()+p.plain_variant_links.len()*2+1).sum::<usize>();budget.proof(n)?;
   if out.len()>=budget.limits.max_candidates{return Err("complete_path_limit")}
   out.push(PathAlternative{path_id:format!("a9tp-{}",sha(&(&*parents,&*components)).map_err(|_|"path_digest_error")?),choices:parents.clone(),components:components.clone(),unresolved,has_wrapper});}return Ok(())}
  if let Some(ix)=heads.get(&at){for &i in ix{for c in &options[i]{budget.step()?;
   if parents.len()>=budget.limits.max_tokens||components.len()+c.components.len()>budget.limits.max_tokens{return Err("token_path_limit")}
   parents.push(c.parent.clone());let n=components.len();components.extend(c.components.clone());visit(text,heads,options,c.parent.end,parents,components,out,budget)?;components.truncate(n);parents.pop();
  }}}Ok(())
 }
 let mut out=vec![];visit(text,&heads,&options,0,&mut vec![],&mut vec![],&mut out,budget)?;
 out.sort_by(|a,b|a.path_id.cmp(&b.path_id));if out.windows(2).any(|x|x[0].path_id==x[1].path_id){return Err("duplicate_component_path")};Ok(out)
}

/// A9w read-only input-path diagnostic: reuse the exact original enumerator
/// and its existing budget, without running a fragment search or consulting
/// the larger diagnostic catalogue. Any incomplete enumeration discards paths.
pub(super) fn a9w_producer_paths(text:&str,lattice:&A9sLattice,wrapper:&WrapperCatalog,limits:&ComposeLimits)->Res<serde_json::Value>{
 if !limits.valid(){return Err("A9w path limits outside declared bounds".into())}
 if digest(text)!=lattice.text_sha256||lattice.schema!="idea-a9s-class-lattice-v1"||lattice.classic_weights||lattice.human_semantics_acquired||lattice.world_commitment||lattice.semantic_equivalence_claimed||lattice.sense_resolved{return Err("A9w path source/class-lattice mismatch".into())}
 let _partition=a9s_verify_partition(text,lattice)?;
 let mut budget=Budget{limits,states:0,catalog_entries:0,instances:0,proof_edges:0};
 let (complete,reason,paths)=if lattice.status!="lexical_class_lattice_candidates"{
  (false,Some("abstain_lexical_lattice"),vec![])
 }else if text.len()>MAX_SOURCE_BYTES||lattice.tokens.len()>MAX_SPANS||!lattice.fixed_class_cap_satisfied||lattice.tokens.iter().any(|t|t.classes.len()>limits.max_classes_per_span){
  (false,Some("input_or_lexical_class_lattice_limit"),vec![])
 }else{match source_paths(text,lattice,wrapper,&mut budget){Ok(v)=>(true,None,v),Err(r)=>(false,Some(r),vec![])}};
 Ok(serde_json::json!({"schema":"idea-a9w-producer-path-inventory-v1","source_sha256":digest(text),"lattice_receipt_id":lattice.receipt_id,"source_lattice_receipt_id":lattice.source_lattice_receipt_id,"wrapper_catalog_sha256":sha(wrapper)?,"limits":limits,"complete":complete,"reason":reason,"paths":paths,"path_count":paths.len(),"search_states":budget.states,"proof_references_charged":budget.proof_edges}))
}

#[derive(Clone)]
struct ClassAt<'a>{pos:usize,class:&'a ComponentClass,lemma_sha:String}
struct PathClasses<'a>{by_shape:BTreeMap<Shape,Vec<ClassAt<'a>>>,by_pos:Vec<BTreeMap<String,(&'a ComponentClass,Shape)>>}
fn path_classes(path:&PathAlternative)->PathClasses<'_>{
 let mut by_shape=BTreeMap::<Shape,Vec<ClassAt>>::new();let mut by_pos=Vec::new();
 for (pos,cs) in path.components.iter().enumerate(){let mut here=BTreeMap::new();for r in cs{
  let shape=Shape{upos:r.upos.clone(),xpos:r.xpos.clone(),feats:r.feats.clone()};
  by_shape.entry(shape.clone()).or_default().push(ClassAt{pos,class:r,lemma_sha:digest(&r.lemma)});
  here.insert(r.class_id.clone(),(r,shape));
 }by_pos.push(here);}
 PathClasses{by_shape,by_pos}
}

struct EntryRef<'a>{body:&'a FragmentBody,reusable:bool,star:Option<&'a StarEntry>}
impl EntryRef<'_>{fn vertex_context(&self,i:usize)->&Context{self.star.map(|s|&s.contexts[i]).unwrap_or(&Context::Plain)}fn incoming_context(&self,i:usize)->&Context{self.star.and_then(|s|s.incoming_contexts[i].as_ref()).unwrap_or(&Context::Plain)}fn outbound_context(&self,i:usize,j:usize)->&Context{self.star.map(|s|&s.outbound_contexts[i][j]).unwrap_or(&Context::Plain)}}
fn instantiate<'a>(catalog:&BTreeMap<String,EntryRef<'_>>,classes:&PathClasses<'a>,budget:&mut Budget<'_>)->Search<Vec<Placement>>{
 let mut out=Vec::new();
 for (fid,entry) in catalog{
  budget.catalog_entry()?;
  let b=entry.body;let mut choices=Vec::<Vec<&ClassAt>>::new();
  for v in &b.vertices{
   let Some(rs)=classes.by_shape.get(&v.shape) else{break};
   let xs=rs.iter().filter(|r|&r.class.context==entry.vertex_context(v.vertex)&&match &v.lexical{Lexical::Literal{lemma_sha256}=>&r.lemma_sha==lemma_sha256,Lexical::Slot{..}=>true}).collect::<Vec<_>>();
   if xs.is_empty(){break}choices.push(xs);
  }
  if choices.len()!=b.vertices.len(){continue}
  fn map(fid:&str,b:&FragmentBody,reusable:bool,choices:&[Vec<&ClassAt<'_>>],selected:&mut Vec<(usize,String,String,bool)>,out:&mut Vec<Placement>,budget:&mut Budget<'_>)->Search<()>{
   let i=selected.len();
   if i==choices.len(){
    budget.placement()?;
    let m=selected.iter().map(|r|r.0).collect::<Vec<_>>();
    let mut explicit=b.edges.iter().map(|e|(m[e.child],Parent::Edge{head:m[e.head],relation:e.relation.clone()})).collect::<Vec<_>>();
    for v in &b.vertices{if matches!(&v.incoming,Incoming::Root{..}){explicit.push((m[v.vertex],Parent::Root));}}
    explicit.sort();
    out.push(Placement{instance:Instance{fragment_id:fid.into(),mapping:m,class_ids:selected.iter().map(|r|r.1.clone()).collect()},explicit_parents:explicit,admitting:reusable&&selected.iter().all(|r|r.3),protected:b.vertices.iter().any(|v|v.protected)});
    return Ok(())
   }
   for r in &choices[i]{
    // Rejected injectivity/order/slot trials also consume deterministic work.
    budget.step()?;
    if selected.iter().any(|p|p.0==r.pos){continue}
    let mut ok=true;
    for p in &b.order_pairs{
     if p.after==i&&p.before<i{let a=selected[p.before].0;if !(a<r.pos&&(r.pos-a==1)==p.adjacent){ok=false;break}}
     else if p.before==i&&p.after<i{let z=selected[p.after].0;if !(r.pos<z&&(z-r.pos==1)==p.adjacent){ok=false;break}}
    }
    if !ok{continue}
    if let Lexical::Slot{slot}=&b.vertices[i].lexical{
     if (0..i).any(|j|matches!(&b.vertices[j].lexical,Lexical::Slot{slot:s} if s==slot)&&selected[j].2!=r.lemma_sha){continue}
    }
    selected.push((r.pos,r.class.class_id.clone(),r.lemma_sha.clone(),r.class.admitted));
    map(fid,b,reusable,choices,selected,out,budget)?;selected.pop();
   }Ok(())
  }
  map(fid,b,entry.reusable,&choices,&mut Vec::new(),&mut out,budget)?;
 }
 out.sort_by(|a,b|a.instance.cmp(&b.instance));
 // The quotient validates unique exact class IDs per span; the catalogue
 // validates unique fragment IDs.
 // Adjacent duplicate placements here thus indicate a malformed boundary, not
 // additional evidence. They are deduplicated conservatively.
 out.dedup_by(|a,b|a.instance==b.instance);
 Ok(out)
}

fn partial_tree_ok(s:&State)->bool{
 let n=s.parents.len();if s.parents.iter().filter(|p|matches!(p,Some(Parent::Root))).count()>1{return false}
 for start in 0..n{let mut seen=BTreeSet::new();let mut i=start;while let Some(Parent::Edge{head,..})=&s.parents[i]{if *head>=n||!seen.insert(i){return false}i=*head;}}
 true
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct PortShape{relation:String,shape:Shape,child_before_head:bool,adjacent:bool}
fn relation_matches(p:&Parent,head:usize,relation:&str)->bool{matches!(p,Parent::Edge{head:h,relation:r} if *h==head&&r==relation)}

/// Exact validation against a completed tree. This implementation computes
/// actual child stars by subtracting explicit consumed edges, then compares
/// the resulting multiset of omitted child ports, including multiplicity.
fn compatible(p:&Placement,entry:&EntryRef<'_>,s:&State,pr:&PathClasses<'_>)->bool{
 let b=entry.body;
 let n=s.parents.len();let m=&p.instance.mapping;
 if m.iter().zip(&p.instance.class_ids).any(|(&i,r)|s.class_ids[i].as_ref()!=Some(r)){return false}
 for v in &b.vertices{
  let pos=m[v.vertex];let par=s.parents[pos].as_ref().expect("complete tree");
  match &v.incoming{
   Incoming::Root{relation}=>if relation!="root"||par!=&Parent::Root{return false},
   Incoming::Consumed{head_vertex,relation}=>if !relation_matches(par,m[*head_vertex],relation){return false},
   Incoming::Open{relation,endpoint_shape,child_before_head,adjacent}=>{
    let Parent::Edge{head,relation:actual}=par else{return false};
    if actual!=relation||m.contains(head)||(pos<*head)!=*child_before_head||(pos.abs_diff(*head)==1)!=*adjacent{return false}
    let Some((c,shape))=pr.by_pos[*head].get(s.class_ids[*head].as_ref().expect("complete class")) else{return false};if shape!=endpoint_shape||&c.context!=entry.incoming_context(v.vertex){return false}
   }
  }
  let mut consumed=BTreeSet::new();
  for e in b.edges.iter().filter(|e|e.head==v.vertex){let child=m[e.child];if !relation_matches(s.parents[child].as_ref().expect("complete tree"),pos,&e.relation){return false}consumed.insert(child);}
  let mut actual=Vec::new();
  for child in 0..n{if let Some(Parent::Edge{head,relation})=&s.parents[child]{if *head==pos&&!consumed.contains(&child){
   if m.contains(&child){return false}
   let Some((c,shape))=pr.by_pos[child].get(s.class_ids[child].as_ref().expect("complete class")) else{return false};
   actual.push((PortShape{relation:relation.clone(),shape:shape.clone(),child_before_head:child<pos,adjacent:child.abs_diff(pos)==1},c.context.clone()));
  }}}
  let mut expected=v.outbound_open.iter().enumerate().map(|(j,x)|(PortShape{relation:x.relation.clone(),shape:x.endpoint_shape.clone(),child_before_head:x.child_before_head,adjacent:x.adjacent},entry.outbound_context(v.vertex,j).clone())).collect::<Vec<_>>();
  actual.sort();expected.sort();if actual!=expected{return false}
 }
 true
}

fn cover(p:&Placement,tokens:&mut [bool],parents:&mut [bool]){for &pos in &p.instance.mapping{tokens[pos]=true}for (pos,_) in &p.explicit_parents{parents[*pos]=true}}
fn finish(path:&PathAlternative,s:&State,placements:&[Placement],catalog:&BTreeMap<String,EntryRef<'_>>,pr:&PathClasses<'_>,budget:&mut Budget<'_>)->Search<Option<Candidate>>{
 let n=path.components.len();let Some(root)=s.parents.iter().position(|p|p==&Some(Parent::Root)) else{return Ok(None)};
 if !partial_tree_ok(s)||s.class_ids.iter().any(Option::is_none)||s.parents.iter().any(Option::is_none){return Ok(None)}
 let mut all_t=vec![false;n];let mut all_p=all_t.clone();let mut proof_t=all_t.clone();let mut proof_p=all_t.clone();
 let mut instances=Vec::new();let mut proof_instances=Vec::new();let mut protected=false;
 for p in placements{budget.step()?;let b=&catalog[&p.instance.fragment_id];
  if compatible(p,b,s,pr){
   cover(p,&mut all_t,&mut all_p);instances.push(p.instance.clone());protected|=p.protected;
   if p.admitting{cover(p,&mut proof_t,&mut proof_p);proof_instances.push(p.instance.clone())}
  }
 }
 if !all_t.iter().chain(&all_p).all(|x|*x){return Ok(None)}
 let tree=Tree{path_id:path.path_id.clone(),span_indices:(0..n).collect(),class_ids:s.class_ids.iter().map(|r|r.clone().expect("complete class")).collect(),root,edges:s.parents.iter().enumerate().filter_map(|(child,p)|match p{Some(Parent::Edge{head,relation})=>Some(TreeEdge{child,head:*head,relation:relation.clone()}),_=>None}).collect()};
 let lexical_admitted=tree.class_ids.iter().enumerate().all(|(i,r)|pr.by_pos[i].get(r).is_some_and(|(x,_)|x.admitted));
 let class_evidence=tree.class_ids.iter().enumerate().map(|(i,id)|{
  let (class,_)=pr.by_pos[i].get(id).expect("class selected from this lexical path");
  ClassEvidence{span_index:i,class_id:id.clone(),member_ids:class.member_ids.clone(),admitted_member_ids:class.admitted_member_ids.clone()}
 }).collect::<Vec<_>>();
 let candidate_id=format!("a9uc-{}",sha(&tree).map_err(|_|"tree_digest_error")?);
 let member_refs=class_evidence.iter().map(|x|x.member_ids.len()+x.admitted_member_ids.len()).sum::<usize>();
 budget.proof(instances.len()+proof_instances.len()+member_refs)?;
 Ok(Some(Candidate{candidate_id,tree,instances,proof_instances,class_evidence,reusable_cover:proof_t.iter().chain(&proof_p).all(|x|*x),lexical_admitted,protected}))
}

// A9u exact propagation solver inserted here.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(super) struct JointValue{pub(super) class_id:String,pub(super) parent:Parent}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct DomainState{domains:Vec<BTreeSet<JointValue>>,active:BTreeSet<usize>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ProblemReceipt{pub(super) path_id:String,pub(super) original_placement_inventory_sha256:String,pub(super) initial_state_id:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct PlacementRemoval{pub(super) placement:usize,pub(super) reason:String,pub(super) vertex:Option<usize>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ValueRemoval{pub(super) position:usize,pub(super) value:JointValue,pub(super) reason:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub(super) enum PruneAction{
 Branch{position:usize,value:JointValue},
 RemovePlacements{items:Vec<PlacementRemoval>},
 RemoveValues{items:Vec<ValueRemoval>},
 Reject{reason:String},
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct PruneCertificate{pub(super) path_id:String,pub(super) before_state_id:String,pub(super) after_state_id:String,pub(super) action:PruneAction}
#[derive(Clone,Debug,Default,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct PropagationCounts{
 pub(super) rounds:usize,pub(super) branches:usize,pub(super) placement_removals:usize,pub(super) value_removals:usize,pub(super) rejected_branches:usize,
 pub(super) matching_calls:usize,pub(super) matching_failures:usize,pub(super) matching_steps:usize,pub(super) proof_events:usize,pub(super) initial_placements:usize,pub(super) proof_references_charged:usize,
}
fn domain_state_id(path:&PathAlternative,s:&DomainState)->Search<String>{sha(&(&path.path_id,&s.domains,&s.active)).map_err(|_|"domain_state_digest_error")}
fn state_work(s:&DomainState,budget:&mut Budget<'_>)->Search<()>{
 // Hashing or memoizing a large state is not a free unmetered operation.
 for _ in s.active.iter(){budget.step()?;}
 for d in &s.domains{for _ in d{budget.step()?;}}
 Ok(())
}
fn emit(path:&PathAlternative,before:String,after:&DomainState,action:PruneAction,budget:&mut Budget<'_>,proofs:&mut Vec<PruneCertificate>,counts:&mut PropagationCounts)->Search<()>{
 let refs=match &action{PruneAction::Branch{..}=>{counts.branches+=1;2},PruneAction::RemovePlacements{items}=>{counts.placement_removals+=items.len();items.len()},PruneAction::RemoveValues{items}=>{counts.value_removals+=items.len();items.len()*2},PruneAction::Reject{..}=>{counts.rejected_branches+=1;0}};
 budget.proof(1+refs)?;budget.step()?;state_work(after,budget)?;let after_state_id=domain_state_id(path,after)?;
 proofs.push(PruneCertificate{path_id:path.path_id.clone(),before_state_id:before,after_state_id,action});counts.proof_events+=1;Ok(())
}
fn initial_domains(path:&PathAlternative,placements:&[Placement],budget:&mut Budget<'_>)->Search<DomainState>{
 let mut domains=vec![BTreeSet::new();path.components.len()];
 let mut active=BTreeSet::new();
 for (j,p) in placements.iter().enumerate(){budget.step()?;active.insert(j);
  for (pos,parent) in &p.explicit_parents{budget.step()?;
   let Some(local)=p.instance.mapping.iter().position(|i|i==pos)else{return Err("invalid_explicit_placement_parent")};domains[*pos].insert(JointValue{class_id:p.instance.class_ids[local].clone(),parent:parent.clone()});
  }
 }
 Ok(DomainState{domains,active})
}
/// Compact exact branch projections. Each possible outgoing child endpoint is
/// an actual joint domain value, never a new parent commitment from an open port.
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct ContextPort{relation:String,shape:Shape,context:Context,child_before_head:bool,adjacent:bool}
struct DomainView{
 classes:Vec<BTreeSet<String>>,
 endpoint_types:Vec<BTreeSet<(Shape,Context)>>,
 incoming:Vec<BTreeMap<(String,String),u16>>,
 outgoing:Vec<BTreeMap<ContextPort,u16>>,
 mandatory:Vec<u16>,
}
fn bit(i:usize)->u16{1u16<<i}
fn domain_view(s:&DomainState,pr:&PathClasses<'_>,budget:&mut Budget<'_>)->Search<DomainView>{
 let n=s.domains.len();let mut v=DomainView{classes:vec![BTreeSet::new();n],endpoint_types:vec![BTreeSet::new();n],incoming:vec![BTreeMap::new();n],outgoing:vec![BTreeMap::new();n],mandatory:vec![0;n]};
 for (i,d) in s.domains.iter().enumerate(){
  let mut same_head=None;let mut every_same=true;
  for (j,x) in d.iter().enumerate(){budget.step()?;
   let Some((c,shape))=pr.by_pos[i].get(&x.class_id)else{return Err("domain_class_missing")};
   v.classes[i].insert(x.class_id.clone());v.endpoint_types[i].insert((shape.clone(),c.context.clone()));
   match &x.parent{
    Parent::Root=>every_same=false,
    Parent::Edge{head,relation}=>{
     if *head>=n||*head==i{return Err("invalid_domain_parent")}
     *v.incoming[i].entry((x.class_id.clone(),relation.clone())).or_default()|=bit(*head);
     *v.outgoing[*head].entry(ContextPort{relation:relation.clone(),shape:shape.clone(),context:c.context.clone(),child_before_head:i<*head,adjacent:i.abs_diff(*head)==1}).or_default()|=bit(i);
     if j==0{same_head=Some(*head)}else if same_head!=Some(*head){every_same=false}
    }
   }
  }
  if every_same{if let Some(h)=same_head{v.mandatory[h]|=bit(i)}}
 }
 Ok(v)
}
/// Exact finite bipartite feasibility over distinct port occurrences and
/// distinct external children. A matching must cover all ports AND every
/// mandatory child. This is only a necessary upper approximation of complete
/// tree compatibility; a successful matching never licenses an explicit edge.
fn matching_possible(masks:&[u16],mandatory:u16,budget:&mut Budget<'_>,counts:&mut PropagationCounts)->Search<bool>{
 counts.matching_calls+=1;
 fn tick(budget:&mut Budget<'_>,counts:&mut PropagationCounts)->Search<()>{budget.step()?;counts.matching_steps+=1;Ok(())}
 // Exact cheap cases avoid allocating a matching search for an empty,
 // singleton, or impossible oversized multiset. The check is still charged.
 if masks.len()<=1||masks.len()>16{tick(budget,counts)?;let ok=if masks.is_empty(){mandatory==0}else if masks.len()==1{masks[0]!=0&&mandatory.count_ones()<=1&&mandatory&!masks[0]==0}else{false};if !ok{counts.matching_failures+=1;}return Ok(ok)}
 let mut ms=masks.to_vec();
 for _ in &ms{tick(budget,counts)?;}
 // Sorting by exact cardinality never drops duplicate ports.
 ms.sort_by_key(|m|(m.count_ones(),*m));
 let mut suffix=vec![0;ms.len()+1];for i in (0..ms.len()).rev(){tick(budget,counts)?;suffix[i]=suffix[i+1]|ms[i];}
 fn walk(ms:&[u16],suffix:&[u16],i:usize,used:u16,mandatory:u16,seen:&mut BTreeSet<(usize,u16)>,budget:&mut Budget<'_>,counts:&mut PropagationCounts)->Search<bool>{
  tick(budget,counts)?;
  if i==ms.len(){return Ok(mandatory&!used==0)}
  if !seen.insert((i,used)){return Ok(false)}
  let remain=mandatory&!used;let possible=suffix[i]&!used;
  if remain&!possible!=0||remain.count_ones() as usize>ms.len()-i||(possible.count_ones() as usize)<ms.len()-i{return Ok(false)}
  let mut choices=ms[i]&!used;
  while choices!=0{tick(budget,counts)?;let b=choices&choices.wrapping_neg();choices&=!b;if walk(ms,suffix,i+1,used|b,mandatory,seen,budget,counts)?{return Ok(true)}}
  Ok(false)
 }
 let possible=walk(&ms,&suffix,0,0,mandatory,&mut BTreeSet::new(),budget,counts)?;
 if !possible{counts.matching_failures+=1;}Ok(possible)
}
/// First exact necessary impossibility reason for a placement in this state.
/// The branch domains may overapproximate correlations between distinct ports;
/// only failure of this upper approximation is used to delete a placement.
fn impossible_placement(id:usize,p:&Placement,e:&EntryRef<'_>,s:&DomainState,v:&DomainView,budget:&mut Budget<'_>,counts:&mut PropagationCounts)->Search<Option<PlacementRemoval>>{
 let m=&p.instance.mapping;let b=e.body;let mut mapped=0u16;
 for (i,&pos) in m.iter().enumerate(){budget.step()?;mapped|=bit(pos);
  if !v.classes[pos].contains(&p.instance.class_ids[i]){return Ok(Some(PlacementRemoval{placement:id,reason:"explicit_commitment_absent".into(),vertex:Some(i)}))}
 }
 for (pos,parent) in &p.explicit_parents{budget.step()?;
  let Some(i)=m.iter().position(|p|p==pos)else{return Err("invalid_explicit_commitment_vertex")};
  if !s.domains[*pos].contains(&JointValue{class_id:p.instance.class_ids[i].clone(),parent:parent.clone()}){return Ok(Some(PlacementRemoval{placement:id,reason:"explicit_commitment_absent".into(),vertex:Some(i)}))}
 }
 for x in &b.vertices{budget.step()?;let i=x.vertex;let pos=m[i];
  if let Incoming::Open{relation,endpoint_shape,child_before_head,adjacent}=&x.incoming{
   let mut heads=v.incoming[pos].get(&(p.instance.class_ids[i].clone(),relation.clone())).copied().unwrap_or(0)&!mapped;let mut possible=false;
   while heads!=0{budget.step()?;let h=heads.trailing_zeros() as usize;heads&=!bit(h);
    if (pos<h)==*child_before_head&&(pos.abs_diff(h)==1)==*adjacent&&v.endpoint_types[h].contains(&(endpoint_shape.clone(),e.incoming_context(i).clone())){possible=true;break}
   }
   if !possible{return Ok(Some(PlacementRemoval{placement:id,reason:"incoming_pair_absent".into(),vertex:Some(i)}))}
  }
  let mut consumed=0u16;for edge in b.edges.iter().filter(|x|x.head==i){budget.step()?;consumed|=bit(m[edge.child]);}
  let mandatory=v.mandatory[pos]&!consumed;
  // A mapped child with nonconsumed attachment contradicts the observed
  // explicit fragment; it is not an omitted external endpoint.
  if mandatory&mapped!=0{return Ok(Some(PlacementRemoval{placement:id,reason:"outbound_matching_impossible".into(),vertex:Some(i)}))}
  let mut masks=Vec::new();
  for (j,port) in x.outbound_open.iter().enumerate(){budget.step()?;
   let key=ContextPort{relation:port.relation.clone(),shape:port.endpoint_shape.clone(),context:e.outbound_context(i,j).clone(),child_before_head:port.child_before_head,adjacent:port.adjacent};
   masks.push(v.outgoing[pos].get(&key).copied().unwrap_or(0)&!mapped);
  }
  if !matching_possible(&masks,mandatory,budget,counts)?{return Ok(Some(PlacementRemoval{placement:id,reason:"outbound_matching_impossible".into(),vertex:Some(i)}))}
 }
 Ok(None)
}
fn rejection(s:&DomainState,budget:&mut Budget<'_>)->Search<Option<&'static str>>{
 let mut possible_roots=0;let mut forced_roots=0;let mut parents=vec![None;s.domains.len()];
 for(i,d)in s.domains.iter().enumerate(){budget.step()?;
  if d.is_empty(){return Ok(Some("empty_domain"))}
  let mut roots=0;let first=&d.first().expect("nonempty").parent;let mut same=true;
  for x in d{budget.step()?;if matches!(&x.parent,Parent::Root){roots+=1;}same&=first==&x.parent;}
  if roots>0{possible_roots+=1}if roots==d.len(){forced_roots+=1}if same{parents[i]=Some(first.clone())}
 }
 if possible_roots==0{return Ok(Some("no_possible_root"))}if forced_roots>1{return Ok(Some("multiple_forced_roots"))}
 for start in 0..parents.len(){let mut seen=0u16;let mut at=start;
  while let Some(Parent::Edge{head,..})=&parents[at]{budget.step()?;if *head>=parents.len()||seen&bit(at)!=0{return Ok(Some("committed_cycle"))}seen|=bit(at);at=*head;}
 }
 Ok(None)
}
fn propagation(path:&PathAlternative,s:&mut DomainState,placements:&[Placement],catalog:&BTreeMap<String,EntryRef<'_>>,pr:&PathClasses<'_>,budget:&mut Budget<'_>,proofs:&mut Vec<PruneCertificate>,counts:&mut PropagationCounts)->Search<bool>{
 loop{budget.step()?;counts.rounds+=1;
  if let Some(reason)=rejection(s,budget)?{state_work(s,budget)?;let id=domain_state_id(path,s)?;emit(path,id,s,PruneAction::Reject{reason:reason.into()},budget,proofs,counts)?;return Ok(false)}
  let v=domain_view(s,pr,budget)?;let mut removed=Vec::new();
  // Batch decisions use the exact same prior state. No decision depends
  // on a later value deletion; witness elimination follows separately.
  for &id in &s.active{budget.step()?;let p=&placements[id];if let Some(r)=impossible_placement(id,p,&catalog[&p.instance.fragment_id],s,&v,budget,counts)?{removed.push(r);}}
  if !removed.is_empty(){state_work(s,budget)?;let before=domain_state_id(path,s)?;for x in &removed{budget.step()?;s.active.remove(&x.placement);}emit(path,before,s,PruneAction::RemovePlacements{items:removed},budget,proofs,counts)?;}
  let mut supported=vec![BTreeSet::<JointValue>::new();s.domains.len()];
  for &id in &s.active{budget.step()?;let p=&placements[id];for(pos,parent)in &p.explicit_parents{budget.step()?;let Some(i)=p.instance.mapping.iter().position(|x|x==pos)else{return Err("invalid_explicit_commitment_vertex")};supported[*pos].insert(JointValue{class_id:p.instance.class_ids[i].clone(),parent:parent.clone()});}}
  let mut forced_root=None;for(i,d)in s.domains.iter().enumerate(){let mut all=!d.is_empty();for x in d{budget.step()?;all&=matches!(&x.parent,Parent::Root);}if all{forced_root=Some(i);}}
  let mut values=Vec::new();
  for(i,d)in s.domains.iter().enumerate(){for x in d{budget.step()?;
   let reason=if !supported[i].contains(x){Some("no_surviving_explicit_witness")}else if forced_root.is_some_and(|r|r!=i)&&matches!(&x.parent,Parent::Root){Some("unique_root_constraint")}else{None};
   if let Some(reason)=reason{values.push(ValueRemoval{position:i,value:x.clone(),reason:reason.into()})}
  }}
  // Placement impossibility depends only on the joint domains, not on the
  // active placement set. Once value support is unchanged, rerunning the
  // same placement checks would be redundant; the fixed point is complete.
  if values.is_empty(){return Ok(true)}
  {state_work(s,budget)?;let before=domain_state_id(path,s)?;for x in &values{budget.step()?;s.domains[x.position].remove(&x.value);}emit(path,before,s,PruneAction::RemoveValues{items:values},budget,proofs,counts)?;}
 }
}
fn constraint_search(path:&PathAlternative,placements:&[Placement],catalog:&BTreeMap<String,EntryRef<'_>>,pr:&PathClasses<'_>,budget:&mut Budget<'_>,out:&mut BTreeMap<Tree,Candidate>,problems:&mut Vec<ProblemReceipt>,proofs:&mut Vec<PruneCertificate>,counts:&mut PropagationCounts)->Search<()>{
 let s=initial_domains(path,placements,budget)?;counts.initial_placements+=placements.len();
 state_work(&s,budget)?;budget.proof(1)?;
 let instances=placements.iter().map(|p|&p.instance).collect::<Vec<_>>();for _ in &instances{budget.step()?;}
 problems.push(ProblemReceipt{path_id:path.path_id.clone(),original_placement_inventory_sha256:sha(&instances).map_err(|_|"placement_inventory_digest_error")?,initial_state_id:domain_state_id(path,&s)?});
 fn visit(path:&PathAlternative,placements:&[Placement],catalog:&BTreeMap<String,EntryRef<'_>>,pr:&PathClasses<'_>,mut s:DomainState,seen:&mut BTreeSet<DomainState>,budget:&mut Budget<'_>,out:&mut BTreeMap<Tree,Candidate>,proofs:&mut Vec<PruneCertificate>,counts:&mut PropagationCounts)->Search<()>{
  budget.step()?;if !propagation(path,&mut s,placements,catalog,pr,budget,proofs,counts)?{return Ok(())}
  state_work(&s,budget)?;if !seen.insert(s.clone()){return Ok(())}
  let mut best=None;for(i,d)in s.domains.iter().enumerate(){budget.step()?;if d.len()>1&&best.is_none_or(|(n,j)|(d.len(),i)<(n,j)){best=Some((d.len(),i));}}
  if let Some((_,i))=best{
   state_work(&s,budget)?;let before=domain_state_id(path,&s)?;
   for value in &s.domains[i]{budget.step()?;let mut branch=s.clone();branch.domains[i]=BTreeSet::from([value.clone()]);
    emit(path,before.clone(),&branch,PruneAction::Branch{position:i,value:value.clone()},budget,proofs,counts)?;
    visit(path,placements,catalog,pr,branch,seen,budget,out,proofs,counts)?;
   }
  }else{
   let t=State{class_ids:s.domains.iter().map(|d|d.first().map(|x|x.class_id.clone())).collect(),parents:s.domains.iter().map(|d|d.first().map(|x|x.parent.clone())).collect()};
   // Deliberately recompute the full exact proof set from ORIGINAL placement
   // inventory, not merely the surviving propagated set. Every weak witness
   // remains in the exact diagnostic proof, independent of pruning history.
   if let Some(c)=finish(path,&t,placements,catalog,pr,budget)?{
    if !out.contains_key(&c.tree)&&out.len()>=budget.limits.max_candidates{return Err("complete_candidate_limit")}
    out.insert(c.tree.clone(),c);
   }
  }Ok(())
 }
 visit(path,placements,catalog,pr,s,&mut BTreeSet::new(),budget,out,proofs,counts)
}


/// The current contextual catalogue pins wrapper variant and ordinal but not
/// relative same-parent-occurrence versus cross-parent constraints. Distinct
/// variants cannot refer to one parent. Repeating an identical variant can;
/// keep its typed trees as diagnostics but do not claim unique admission.
fn repeated_wrapper_variant(path:&PathAlternative)->bool{
 let mut seen=BTreeSet::new();path.choices.iter().filter(|x|matches!(x.alignment.as_str(),"exact_partition"|"virtual_replace_whole")).filter_map(|x|x.variant_id.as_ref()).any(|id|!seen.insert(id))
}

/// Pure composer. Runtime authenticates both catalogues and verifies the
/// original lexical source before entering this method. No injected catalogue
/// through the public runtime path. Strictly fixed budgets; a cap abort returns
/// no apparently complete partial candidate set.
pub(super) fn compose_finite(catalog:&FragmentCatalog,lattice:&A9sLattice,text:&str,wrapper_catalog:&WrapperCatalog,star_catalog:&StarCatalog,limits:&ComposeLimits)->Res<ComposeResult>{
 if !limits.valid(){return Err("A9t composition resource limits outside declared bounds".into())}
 let source_sha256=digest(text);
 let mut result=ComposeResult{schema:SCHEMA.into(),status:"abstain_lexical_lattice".into(),complete_search:false,catalog_sha256:catalog.catalog_sha256.clone(),lattice_receipt_id:lattice.receipt_id.clone(),source_lattice_receipt_id:lattice.source_lattice_receipt_id.clone(),source_sha256:source_sha256.clone(),limits:limits.clone(),path_count:0,catalog_entries_examined:0,enumerated_instances:0,search_states:0,candidates:vec![],diagnostics:vec![],path_inventory:vec![],wrapper_catalog_sha256:sha(wrapper_catalog)?,star_catalog_sha256:sha(star_catalog)?,path_problems:vec![],propagation_proofs:vec![],propagation_counts:PropagationCounts::default()};
 if source_sha256!=lattice.text_sha256||lattice.schema!="idea-a9s-class-lattice-v1"||lattice.classic_weights||lattice.human_semantics_acquired||lattice.world_commitment||lattice.semantic_equivalence_claimed||lattice.sense_resolved{return Err("A9t composition source/class-lattice digest, schema or claim mismatch".into())}
 let _partition=a9s_verify_partition(text,lattice)?;
 if lattice.status!="lexical_class_lattice_candidates"{result.diagnostics.push(format!("lexical_lattice_status:{}",lattice.status));return Ok(result)}
 if text.len()>MAX_SOURCE_BYTES||catalog.entries.len().saturating_add(star_catalog.entries.len())>MAX_CATALOG_ENTRIES||lattice.tokens.len()>MAX_SPANS||!lattice.fixed_class_cap_satisfied||lattice.tokens.iter().any(|t|t.classes.len()>limits.max_classes_per_span){result.status="abstain_resource_limit".into();result.diagnostics.push("input_catalog_or_lexical_class_lattice_limit".into());return Ok(result)}
 let mut combined=BTreeMap::new();
 for (id,e) in &catalog.entries{if !fragment_well_formed(&e.body){return Err("invalid plain catalogue fragment structure".into())}combined.insert(id.clone(),EntryRef{body:&e.body,reusable:e.support.reusable,star:None});}
 for (id,e) in &star_catalog.entries{
  let n=e.body.vertices.len();
  if !fragment_well_formed(&e.body)||e.contexts.len()!=n||e.incoming_contexts.len()!=n||e.outbound_contexts.len()!=n||e.body.vertices.iter().enumerate().any(|(i,v)|e.outbound_contexts[i].len()!=v.outbound_open.len()||e.incoming_contexts[i].is_some()!=matches!(&v.incoming,Incoming::Open{..})){return Err("invalid contextual star catalogue fragment structure".into())}
  if combined.insert(id.clone(),EntryRef{body:&e.body,reusable:e.support.reusable,star:Some(e)}).is_some(){return Err("plain and contextual fragment identity collision".into())}
 }
 let mut budget=Budget{limits,states:0,catalog_entries:0,instances:0,proof_edges:0};
 let mut missing_cover=false;let mut unresolved=false;let mut weak_wrapper=false;let mut out=BTreeMap::new();
 let run=(||->Search<()>{
  let paths=source_paths(text,lattice,wrapper_catalog,&mut budget)?;result.path_count=paths.len();
  if paths.is_empty(){unresolved=true;return Ok(())}
  result.path_inventory=paths;
  for path in &result.path_inventory{
   if path.unresolved{unresolved=true;result.diagnostics.push(format!("{}:unresolved_component_path",path.path_id));continue}
   if repeated_wrapper_variant(path){unresolved=true;result.diagnostics.push(format!("{}:repeated_wrapper_variant_unresolved_occurrence_contract",path.path_id));}
   if path.components.iter().flatten().any(|c|matches!(&c.context,Context::Wrapper{..})&&!c.admitted){weak_wrapper=true;result.diagnostics.push(format!("{}:weak_wrapper_variant",path.path_id));}
   if path.components.is_empty()||path.components.iter().any(|x|x.is_empty()){unresolved=true;continue}
   let pr=path_classes(path);let placements=instantiate(&combined,&pr,&mut budget)?;
   let mut parent_supported=vec![false;path.components.len()];for p in &placements{for(pos,_)in &p.explicit_parents{parent_supported[*pos]=true}}
   let missing=parent_supported.iter().enumerate().filter_map(|(i,ok)|(!ok).then_some(i)).collect::<Vec<_>>();
   let count_before=out.len();constraint_search(path,&placements,&combined,&pr,&mut budget,&mut out,&mut result.path_problems,&mut result.propagation_proofs,&mut result.propagation_counts)?;
   if out.len()==count_before{missing_cover=true;if !missing.is_empty(){result.diagnostics.push(format!("{}:missing_explicit_parent_or_root_evidence_at:{missing:?}",path.path_id));}else{result.diagnostics.push(format!("{}:no_complete_compatible_star_cover",path.path_id));}}
  }Ok(())
 })();
 result.catalog_entries_examined=budget.catalog_entries;result.enumerated_instances=budget.instances;result.search_states=budget.states;result.propagation_counts.proof_references_charged=budget.proof_edges;
 if let Err(reason)=run{result.status="abstain_resource_limit".into();result.path_inventory.clear();result.path_problems.clear();result.propagation_proofs.clear();result.diagnostics.push(reason.into());return Ok(result)}
 result.complete_search=true;result.candidates=out.into_values().collect();
 result.status=if unresolved||weak_wrapper{"abstain_unresolved_component_path"}else if result.candidates.is_empty(){"abstain_no_complete_syntax"}else if missing_cover{"abstain_unresolved_star_path"}else if result.candidates.len()!=1{"abstain_ambiguous_syntax"}else if !result.candidates[0].reusable_cover||!result.candidates[0].lexical_admitted{"abstain_unadmitted_syntax"}else{"syntax_candidate_requires_independent_verification"}.into();
 Ok(result)
}
#[cfg(test)]
mod tests{
 use super::*;
 use super::super::a9r_catalog::{CatalogEntry,Edge,Vertex,OpenPort,OrderPair,Support};
 use super::super::a9r_lattice::{A9rLattice,A9rReading,A9rToken};
 use super::super::a9s_lattice::a9s_partition;
 use super::super::a9t_wrapper::{ByteRange,Component,WrapperWitness};
 use serde_json::{json,Value};
 const TEXT:&str="VoDú yik";
 fn seal(v:&impl Serialize,omit:&[&str],prefix:&str)->String{let mut j=serde_json::to_value(v).unwrap();for f in omit{j.as_object_mut().unwrap().remove(*f);}format!("{prefix}{}",sha(&j).unwrap())}
 fn fixture_lattice()->A9sLattice{
  let mut r=A9rReading{id:String::new(),start:6,end:9,surface:"yik".into(),lemma:"yik".into(),lemma_sha256:digest("yik"),upos:"VERB".into(),xpos:"VERB".into(),feats:BTreeMap::new(),provenance:"authored_test_only".into(),admitted:true,source_attested_exact_form:false,evidence:json!({"authored_test_only":true})};r.id=seal(&r,&["id"],"a9r-read-");
  let t=|start,end,readings|A9rToken{start,end,text:TEXT[start..end].into(),kind:"word".into(),orthographic:true,readings,wrappers:vec![],morphology:json!({"status":"not_attempted","reason":"authored_test_only"})};
  let mut l=A9rLattice{schema:"idea-a9r-raw-lexical-lattice-v1".into(),status:"lexical_lattice_candidates".into(),text_sha256:digest(TEXT),source_artifact_sha256:Some(digest("authored A9t source pin")),tokens:vec![t(0,5,vec![]),t(6,9,vec![r])],diagnostics:vec![],receipt_id:String::new(),classic_weights:false,human_semantics_acquired:false,world_commitment:false};
  l.receipt_id=seal(&l,&["receipt_id"],"a9r-lattice-");let replay:Value=json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":l.receipt_id,"text_sha256":l.text_sha256,"source_artifact_sha256":l.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":true,"world_commitment":false,"human_semantics_acquired":false});a9s_partition(TEXT,l,replay).unwrap()
 }
 fn comp(form:&str,lemma:&str,upos:&str)->Component{Component{form:form.into(),lemma:lemma.into(),upos:upos.into(),xpos:upos.into(),feats:"_".into()}}
 fn variant(virtual_component:bool,reusable:bool)->WrapperVariant{
  let mut v=WrapperVariant{id:String::new(),kind:"wrapper".into(),surface:"VoDú".into(),components:vec![comp(if virtual_component{"Voa"}else{"Vo"},"vo","ADJ"),comp("Dú","du","NOUN")],alignment:if virtual_component{Alignment::VirtualReplaceWhole}else{Alignment::ExactPartition{ranges:vec![ByteRange{start:0,end:2},ByteRange{start:2,end:5}]}},witnesses:vec![],reusable};
  v.id=seal(&v,&["id","witnesses","reusable"],"");
  for i in 0..if reusable{2}else{1}{let h=|s:&str|digest(&format!("{s}-{i}-{}",v.id));let mut w=WrapperWitness{id:String::new(),group:h("authored group"),sentence_id_sha256:h("authored sentence ID"),sentence_sha256:h("authored sentence"),block_sha256:h("authored block"),parent_row_sha256:h("authored parent"),span:ByteRange{start:0,end:5},component_rows:vec![h("authored component one"),h("authored component two")],component_ids:vec![1,2],complete_tree_sha256:h("authored tree")};w.id=seal(&w,&["id"],"");v.witnesses.push(w);}
  v.witnesses.sort_by(|a,b|a.id.cmp(&b.id));v.verify_witnesses().unwrap();v
 }
 fn wc(mut variants:Vec<WrapperVariant>)->WrapperCatalog{variants.sort_by(|a,b|a.id.cmp(&b.id));WrapperCatalog{schema:"idea-a9t-wrapper-catalog-v1".into(),source_sha256:super::super::a9t_wrapper::SOURCE_SHA.into(),license_sha256:super::super::a9t_wrapper::LICENSE_SHA.into(),prereg_sha256:super::super::a9t_wrapper::PREREG_SHA.into(),variants}}
 fn shape(upos:&str)->Shape{Shape{upos:upos.into(),xpos:upos.into(),feats:BTreeMap::new()}}
 fn vert(i:usize,lemma:&str,upos:&str,incoming:Incoming,outbound_open:Vec<OpenPort>)->Vertex{Vertex{vertex:i,shape:shape(upos),lexical:Lexical::Literal{lemma_sha256:digest(lemma)},protected:upos=="VERB",incoming,outbound_state:if outbound_open.is_empty(){"closed_complete_basic_star".into()}else{"open".into()},outbound_open}}
 fn support(reusable:bool)->Support{Support{document_count:if reusable{2}else{1},witness_count:if reusable{2}else{1},slots:BTreeMap::new(),reusable}}
 fn body(v:Vec<Vertex>,rel:&str)->FragmentBody{FragmentBody{kind:"edge".into(),vertices:v,edges:vec![Edge{child:0,head:1,relation:rel.into()}],order_pairs:vec![OrderPair{before:0,after:1,adjacent:true}],abstraction:"literal".into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true}}
 fn bodies()->(FragmentBody,FragmentBody){(body(vec![vert(0,"vo","ADJ",Incoming::Consumed{head_vertex:1,relation:"amod".into()},vec![]),vert(1,"du","NOUN",Incoming::Open{relation:"nsubj".into(),endpoint_shape:shape("VERB"),child_before_head:true,adjacent:true},vec![])],"amod"),body(vec![vert(0,"du","NOUN",Incoming::Consumed{head_vertex:1,relation:"nsubj".into()},vec![OpenPort{state:"open".into(),relation:"amod".into(),endpoint_shape:shape("ADJ"),child_before_head:true,adjacent:true}]),vert(1,"yik","VERB",Incoming::Root{relation:"root".into()},vec![])],"nsubj"))}
 fn base_catalog()->FragmentCatalog{let (a,b)=bodies();FragmentCatalog{catalog_sha256:digest("authored plain catalogue"),aggregate_sha256:digest("authored plain aggregate"),receipt_sha256:digest("authored plain receipt"),entries:[("authored-plain-left".into(),CatalogEntry{body:a,support:support(true),witness_sha256:vec![digest("authored plain left")]}),("authored-plain-right".into(),CatalogEntry{body:b,support:support(true),witness_sha256:vec![digest("authored plain right")]})].into_iter().collect()}}
 fn contexts(v:&WrapperVariant)->(Context,Context){let virt=matches!(&v.alignment,Alignment::VirtualReplaceWhole);(Context::Wrapper{variant_id:v.id.clone(),ordinal:0,arity:2,virtual_component:virt},Context::Wrapper{variant_id:v.id.clone(),ordinal:1,arity:2,virtual_component:virt})}
 fn stars(v:&WrapperVariant)->StarCatalog{let (a,b)=bodies();let (x,y)=contexts(v);let e1=StarEntry{body:a,support:support(true),witness_sha256:vec![digest("authored contextual left")],contexts:vec![x.clone(),y.clone()],incoming_contexts:vec![None,Some(Context::Plain)],outbound_contexts:vec![vec![],vec![]]};let e2=StarEntry{body:b,support:support(true),witness_sha256:vec![digest("authored contextual right")],contexts:vec![y,Context::Plain],incoming_contexts:vec![None,None],outbound_contexts:vec![vec![x],vec![]]};StarCatalog{catalog_sha256:digest("authored context catalogue"),entries:[("authored-context-left".into(),e1),("authored-context-right".into(),e2)].into_iter().collect()}}
 fn run(w:&WrapperCatalog,s:&StarCatalog)->ComposeResult{compose_finite(&base_catalog(),&fixture_lattice(),TEXT,w,s,&ComposeLimits::default()).unwrap()}
 #[test]fn complete_contextual_star_cover_not_plain_reuse(){let v=variant(false,true);let r=run(&wc(vec![v.clone()]),&stars(&v));assert_eq!(r.status,"syntax_candidate_requires_independent_verification");assert_eq!(r.candidates.len(),1);let c=&r.candidates[0];assert_eq!(c.tree.span_indices,vec![0,1,2]);assert_eq!(c.instances.len(),2);assert!(c.instances.iter().all(|i|i.fragment_id.starts_with("authored-context")));assert!(c.reusable_cover&&c.lexical_admitted);assert_eq!(r.path_inventory[0].choices[0].ownership[1].raw_end,Some(5));}
 #[test]fn virtual_parent_replacement_consumes_once_and_no_fake_ranges(){let v=variant(true,true);let r=run(&wc(vec![v.clone()]),&stars(&v));assert_eq!(r.status,"abstain_unresolved_component_path");assert_eq!(r.candidates.len(),1);assert!(!r.candidates[0].lexical_admitted&&!r.candidates[0].reusable_cover);let p=&r.path_inventory[0].choices[0];assert_eq!(p.alignment,"virtual_replace_whole");assert_eq!((p.start,p.end),(0,5));assert!(p.ownership.iter().all(|o|o.virtual_component&&o.raw_start.is_none()&&o.raw_end.is_none()));}
 #[test]fn port_context_and_explicit_edge_cannot_be_fabricated(){let v=variant(false,true);let w=wc(vec![v.clone()]);let mut s=stars(&v);s.entries.get_mut("authored-context-right").unwrap().outbound_contexts[0][0]=Context::Plain;assert_eq!(run(&w,&s).status,"abstain_no_complete_syntax");let mut s=stars(&v);s.entries.remove("authored-context-left");assert_eq!(run(&w,&s).status,"abstain_no_complete_syntax");}
 #[test]fn weak_competing_wrapper_and_missing_context_abstain(){let v=variant(false,true);let w=wc(vec![v.clone(),variant(true,false)]);let r=run(&w,&stars(&v));assert_eq!(r.path_inventory.len(),2);assert_eq!(r.candidates.len(),1);assert_eq!(r.status,"abstain_unresolved_component_path");let mut s=stars(&v);s.entries.clear();let r=run(&wc(vec![v]),&s);assert_eq!(r.status,"abstain_no_complete_syntax");}
 #[test]fn proof_cap_refuses_no_partial_path_or_tree(){let v=variant(false,true);let r=compose_finite(&base_catalog(),&fixture_lattice(),TEXT,&wc(vec![v.clone()]),&stars(&v),&ComposeLimits{max_proof_edges:2,..ComposeLimits::default()}).unwrap();assert_eq!(r.status,"abstain_resource_limit");assert!(!r.complete_search&&r.candidates.is_empty()&&r.path_inventory.is_empty());}
 #[test]fn unmatched_upstream_wrapper_is_not_silently_removed(){
  let v=variant(false,true);let mut raw=fixture_lattice().source_lattice;
  let mut w=json!({"start":0,"end":5,"surface":"VoDú","reusable":false,"admitted":false,"exact_component_alignment":false,"components":[{"form":"voZ","reading":{"lemma":"voZ","upos":"ADJ","xpos":"ADJ","feats":{}}},{"form":"Dú","reading":{"lemma":"du","upos":"NOUN","xpos":"NOUN","feats":{}}}]});w["id"]=json!(seal(&w,&["id"],"a9r-wrapper-"));let id=w["id"].as_str().unwrap().to_string();raw.tokens[0].wrappers.push(w);
  raw.receipt_id=seal(&raw,&["receipt_id"],"a9r-lattice-");let replay=json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":raw.receipt_id,"text_sha256":raw.text_sha256,"source_artifact_sha256":raw.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":true,"world_commitment":false,"human_semantics_acquired":false});let l=a9s_partition(TEXT,raw,replay).unwrap();
  let r=compose_finite(&base_catalog(),&l,TEXT,&wc(vec![v.clone()]),&stars(&v),&ComposeLimits::default()).unwrap();assert_eq!(r.status,"abstain_unresolved_component_path");assert_eq!(r.path_inventory.len(),2);assert_eq!(r.candidates.len(),1);let unresolved=r.path_inventory.iter().find(|p|p.unresolved).unwrap();assert_eq!(unresolved.choices[0].upstream_wrapper_ids,vec![id]);}

 #[test]fn repeated_identical_wrapper_variant_requires_occurrence_contract(){let v=variant(false,true);let r=run(&wc(vec![v.clone()]),&stars(&v));let mut p=r.path_inventory[0].clone();assert!(!repeated_wrapper_variant(&p));let mut second=p.choices[0].clone();second.start=10;second.end=15;second.span_index=2;p.choices.push(second);assert!(repeated_wrapper_variant(&p));p.choices.last_mut().unwrap().variant_id=Some(digest("authored distinct wrapper variant"));assert!(!repeated_wrapper_variant(&p));}

 #[test]fn a9w_actual_enumerators_keep_complete_weak_virtual_competitor(){
  let w=wc(vec![variant(false,true),variant(true,false)]);
  let l=fixture_lattice();
  let r=super::super::a9w_paths::enumerate_verified(TEXT,&l,&w).unwrap();
  assert!(r.complete&&!r.unresolved);assert_eq!(r.paths.len(),2);
  assert_eq!(r.producer["paths"],r.independent["paths"]);
  let virtual_path=r.paths.iter().find(|p|p.choices[0].alignment=="virtual_replace_whole").unwrap();
  assert!(virtual_path.choices[0].ownership.iter().all(|o|o.virtual_component&&o.raw_start.is_none()&&o.raw_end.is_none()));
  assert!(virtual_path.components[0].iter().all(|c|!c.admitted&&!c.member_ids.is_empty()&&c.admitted_member_ids.is_empty()));
 }
 #[test]fn a9w_actual_enumerators_preserve_unknown_component_and_atomic_limit(){
  let l=fixture_lattice();let w=wc(vec![]);
  let r=super::super::a9w_paths::enumerate_verified(TEXT,&l,&w).unwrap();
  assert!(r.complete&&r.unresolved);assert_eq!(r.paths.len(),1);assert!(r.paths[0].choices[0].unresolved_reason.is_some());
  let w=wc(vec![variant(false,true)]);
  let r=super::super::a9w_paths::enumerate_with_limits(TEXT,&l,&w,&ComposeLimits{max_proof_edges:2,..ComposeLimits::default()}).unwrap();
  assert!(!r.complete&&r.paths.is_empty()&&r.producer["paths"]==serde_json::json!([])&&r.independent["paths"]==serde_json::json!([]));
 }
 #[test]fn exact_bipartite_masks_match_small_exhaustive_oracle(){
  // Authored finite bitmask mechanics: all 0..3 port multisets over
  // three child positions, every mandatory-child subset. Brute-force
  // assignment does not use matching memoization or cardinality pruning.
  fn exhaustive(m:&[u16],mandatory:u16,i:usize,chosen:&mut Vec<usize>)->bool{
   if i==m.len(){return (0..3).filter(|c|mandatory&(1<<c)!=0).all(|c|chosen.contains(&c))}
   (0..3).any(|c|m[i]&(1<<c)!=0&&!chosen.contains(&c)&&{chosen.push(c);let b=exhaustive(m,mandatory,i+1,chosen);chosen.pop();b})
  }
  let mut count=0;let lim=ComposeLimits::default();
  for n in 0..=3{
   for packed in 0..8usize.pow(n){
    let masks=(0..n).map(|i|((packed>>(3*i))&7)as u16).collect::<Vec<_>>();
    for required in 0..8{
     let mut budget=Budget{limits:&lim,states:0,catalog_entries:0,instances:0,proof_edges:0};let mut c=PropagationCounts::default();
     assert_eq!(matching_possible(&masks,required,&mut budget,&mut c).unwrap(),exhaustive(&masks,required,0,&mut vec![]),"mask {masks:?}, mandatory {required}");count+=1;
    }
   }
  }assert_eq!(count,4680);
 }
 #[test]fn propagation_refusal_has_explicit_impossible_star_reason_and_no_partial_tree(){
  let v=variant(false,true);let mut s=stars(&v);s.entries.get_mut("authored-context-right").unwrap().outbound_contexts[0][0]=Context::Plain;
  let r=run(&wc(vec![v]),&s);assert_eq!(r.status,"abstain_no_complete_syntax");assert!(r.complete_search&&r.candidates.is_empty());assert_eq!(r.path_problems.len(),1);
  assert!(r.propagation_proofs.iter().any(|p|matches!(&p.action,PruneAction::RemovePlacements{items}if items.iter().any(|r|r.reason=="outbound_matching_impossible"))));
  assert!(r.propagation_proofs.iter().any(|p|matches!(&p.action,PruneAction::RemoveValues{items}if items.iter().any(|r|r.reason=="no_surviving_explicit_witness"))));
  assert!(r.propagation_proofs.iter().any(|p|matches!(&p.action,PruneAction::Reject{reason}if reason=="empty_domain")&&p.before_state_id==p.after_state_id));
 }
 #[test]fn authored_finite_exhaustive_candidate_and_proof_sets_match_a9t(){
  for (virtual_component,reusable) in [(false,true),(true,true),(false,false)]{
   let v=variant(virtual_component,reusable);let w=wc(vec![v.clone()]);let star=stars(&v);let cat=base_catalog();let l=fixture_lattice();
   let old=super::super::a9t_compose::compose_finite(&cat,&l,TEXT,&w,&star,&super::super::a9t_compose::ComposeLimits::default()).unwrap();
   let new=compose_finite(&cat,&l,TEXT,&w,&star,&ComposeLimits::default()).unwrap();
   assert!(old.complete_search&&new.complete_search);assert_eq!(old.status,new.status);assert_eq!(serde_json::to_value(old.path_inventory).unwrap(),serde_json::to_value(new.path_inventory).unwrap());
   fn strip(v:&impl serde::Serialize)->serde_json::Value{let mut j=serde_json::to_value(v).unwrap();for x in j.as_array_mut().unwrap(){x.as_object_mut().unwrap().remove("candidate_id");}j}
   assert_eq!(strip(&old.candidates),strip(&new.candidates));
  }
 }

}
