//! A9s bounded proof composition over exact lexical syntax classes.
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
use super::a9s_lattice::{A9sLattice,A9sReadingClass,a9s_verify_partition};
use serde::{Deserialize,Serialize};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a9s-compose-v1";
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
 /// Indices into the complete lexical lattice, in original source order.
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
}

#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Parent{Root,Edge{head:usize,relation:String}}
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

fn source_paths(text:&str,lattice:&A9sLattice,budget:&mut Budget<'_>)->Search<Vec<Vec<usize>>>{
 let mut heads:BTreeMap<usize,Vec<usize>>=BTreeMap::new();
 for (i,t) in lattice.tokens.iter().enumerate(){heads.entry(t.start).or_default().push(i)}
 fn visit(text:&str,lattice:&A9sLattice,heads:&BTreeMap<usize,Vec<usize>>,at:usize,path:&mut Vec<usize>,out:&mut Vec<Vec<usize>>,budget:&mut Budget<'_>)->Search<()>{
  budget.step()?;let at=skip_space(text,at);
  if at==text.len(){if !path.is_empty(){out.push(path.clone())}return Ok(())}
  if let Some(ix)=heads.get(&at){for &i in ix{
   if path.len()==budget.limits.max_tokens{return Err("token_path_limit")}
   path.push(i);visit(text,lattice,heads,lattice.tokens[i].end,path,out,budget)?;path.pop();
  }}Ok(())
 }
 let mut out=Vec::new();visit(text,lattice,&heads,0,&mut Vec::new(),&mut out,budget)?;Ok(out)
}

#[derive(Clone)]
struct ClassAt<'a>{pos:usize,class:&'a A9sReadingClass,lemma_sha:String}
struct PathClasses<'a>{by_shape:BTreeMap<Shape,Vec<ClassAt<'a>>>,by_pos:Vec<BTreeMap<String,(&'a A9sReadingClass,Shape)>>}
fn path_classes<'a>(path:&[usize],lattice:&'a A9sLattice)->PathClasses<'a>{
 let mut by_shape=BTreeMap::<Shape,Vec<ClassAt>>::new();let mut by_pos=Vec::new();
 for (pos,&si) in path.iter().enumerate(){let mut here=BTreeMap::new();for r in &lattice.tokens[si].classes{
  let shape=Shape{upos:r.upos.clone(),xpos:r.xpos.clone(),feats:r.feats.clone()};
  by_shape.entry(shape.clone()).or_default().push(ClassAt{pos,class:r,lemma_sha:digest(&r.lemma)});
  here.insert(r.class_id.clone(),(r,shape));
 }by_pos.push(here);}
 PathClasses{by_shape,by_pos}
}

fn instantiate<'a>(catalog:&FragmentCatalog,classes:&PathClasses<'a>,budget:&mut Budget<'_>)->Search<Vec<Placement>>{
 let mut out=Vec::new();
 for (fid,entry) in &catalog.entries{
  budget.catalog_entry()?;
  let b=&entry.body;let mut choices=Vec::<Vec<&ClassAt>>::new();
  for v in &b.vertices{
   let Some(rs)=classes.by_shape.get(&v.shape) else{break};
   let xs=rs.iter().filter(|r|match &v.lexical{Lexical::Literal{lemma_sha256}=>&r.lemma_sha==lemma_sha256,Lexical::Slot{..}=>true}).collect::<Vec<_>>();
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
  map(fid,b,entry.support.reusable,&choices,&mut Vec::new(),&mut out,budget)?;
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
fn join(s:&State,p:&Placement)->Option<State>{
 let mut next=s.clone();
 for (&pos,r) in p.instance.mapping.iter().zip(&p.instance.class_ids){match &next.class_ids[pos]{Some(old) if old!=r=>return None,Some(_)=>{},None=>next.class_ids[pos]=Some(r.clone())}}
 for (pos,par) in &p.explicit_parents{match &next.parents[*pos]{Some(old) if old!=par=>return None,Some(_)=>{},None=>next.parents[*pos]=Some(par.clone())}}
 partial_tree_ok(&next).then_some(next)
}

#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct PortShape{relation:String,shape:Shape,child_before_head:bool,adjacent:bool}
fn relation_matches(p:&Parent,head:usize,relation:&str)->bool{matches!(p,Parent::Edge{head:h,relation:r} if *h==head&&r==relation)}

/// Exact validation against a completed tree. This implementation computes
/// actual child stars by subtracting explicit consumed edges, then compares
/// the resulting multiset of omitted child ports, including multiplicity.
fn compatible(p:&Placement,b:&FragmentBody,s:&State,pr:&PathClasses<'_>)->bool{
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
    let Some((_,shape))=pr.by_pos[*head].get(s.class_ids[*head].as_ref().expect("complete class")) else{return false};if shape!=endpoint_shape{return false}
   }
  }
  let mut consumed=BTreeSet::new();
  for e in b.edges.iter().filter(|e|e.head==v.vertex){let child=m[e.child];if !relation_matches(s.parents[child].as_ref().expect("complete tree"),pos,&e.relation){return false}consumed.insert(child);}
  let mut actual=Vec::new();
  for child in 0..n{if let Some(Parent::Edge{head,relation})=&s.parents[child]{if *head==pos&&!consumed.contains(&child){
   if m.contains(&child){return false}
   let Some((_,shape))=pr.by_pos[child].get(s.class_ids[child].as_ref().expect("complete class")) else{return false};
   actual.push(PortShape{relation:relation.clone(),shape:shape.clone(),child_before_head:child<pos,adjacent:child.abs_diff(pos)==1});
  }}}
  let mut expected=v.outbound_open.iter().map(|x|PortShape{relation:x.relation.clone(),shape:x.endpoint_shape.clone(),child_before_head:x.child_before_head,adjacent:x.adjacent}).collect::<Vec<_>>();
  actual.sort();expected.sort();if actual!=expected{return false}
 }
 true
}

fn cover(p:&Placement,tokens:&mut [bool],parents:&mut [bool]){for &pos in &p.instance.mapping{tokens[pos]=true}for (pos,_) in &p.explicit_parents{parents[*pos]=true}}
fn finish(path:&[usize],s:&State,placements:&[Placement],catalog:&FragmentCatalog,pr:&PathClasses<'_>,budget:&mut Budget<'_>)->Search<Option<Candidate>>{
 let n=path.len();let Some(root)=s.parents.iter().position(|p|p==&Some(Parent::Root)) else{return Ok(None)};
 if !partial_tree_ok(s)||s.class_ids.iter().any(Option::is_none)||s.parents.iter().any(Option::is_none){return Ok(None)}
 let mut all_t=vec![false;n];let mut all_p=all_t.clone();let mut proof_t=all_t.clone();let mut proof_p=all_t.clone();
 let mut instances=Vec::new();let mut proof_instances=Vec::new();let mut protected=false;
 for p in placements{budget.step()?;let b=&catalog.entries[&p.instance.fragment_id].body;
  if compatible(p,b,s,pr){
   cover(p,&mut all_t,&mut all_p);instances.push(p.instance.clone());protected|=p.protected;
   if p.admitting{cover(p,&mut proof_t,&mut proof_p);proof_instances.push(p.instance.clone())}
  }
 }
 if !all_t.iter().chain(&all_p).all(|x|*x){return Ok(None)}
 let tree=Tree{span_indices:path.to_vec(),class_ids:s.class_ids.iter().map(|r|r.clone().expect("complete class")).collect(),root,edges:s.parents.iter().enumerate().filter_map(|(child,p)|match p{Some(Parent::Edge{head,relation})=>Some(TreeEdge{child,head:*head,relation:relation.clone()}),_=>None}).collect()};
 let lexical_admitted=tree.class_ids.iter().enumerate().all(|(i,r)|pr.by_pos[i].get(r).is_some_and(|(x,_)|x.admitted));
 let class_evidence=tree.class_ids.iter().enumerate().map(|(i,id)|{
  let (class,_)=pr.by_pos[i].get(id).expect("class selected from this lexical path");
  ClassEvidence{span_index:path[i],class_id:id.clone(),member_ids:class.member_ids.clone(),admitted_member_ids:class.admitted_member_ids.clone()}
 }).collect::<Vec<_>>();
 let candidate_id=format!("a9sc-{}",sha(&tree).map_err(|_|"tree_digest_error")?);
 let member_refs=class_evidence.iter().map(|x|x.member_ids.len()+x.admitted_member_ids.len()).sum::<usize>();
 budget.proof(instances.len()+proof_instances.len()+member_refs)?;
 Ok(Some(Candidate{candidate_id,tree,instances,proof_instances,class_evidence,reusable_cover:proof_t.iter().chain(&proof_p).all(|x|*x),lexical_admitted,protected}))
}

/// Search joins explicit parent/root commitments from fragment instances.
/// Ports are intentionally *not* commitments in the memoized partial state:
/// no selected placement is accepted as evidence merely because it supplied
/// an edge. At completion every candidate is recomputed against the full
/// compatible-placement set and exact port closure. Thus merging two states
/// with the same class_ids/parents loses no accepted proof or alternative.
fn join_search(path:&[usize],placements:&[Placement],catalog:&FragmentCatalog,pr:&PathClasses<'_>,budget:&mut Budget<'_>,out:&mut BTreeMap<Tree,Candidate>)->Search<()>{
 let n=path.len();let mut by_child=vec![Vec::<usize>::new();n];
 for (j,p) in placements.iter().enumerate(){for &(child,_) in &p.explicit_parents{by_child[child].push(j)}}
 if by_child.iter().any(Vec::is_empty){return Ok(())}
 fn visit(path:&[usize],placements:&[Placement],catalog:&FragmentCatalog,pr:&PathClasses<'_>,by_child:&[Vec<usize>],s:State,seen:&mut BTreeSet<State>,budget:&mut Budget<'_>,out:&mut BTreeMap<Tree,Candidate>)->Search<()>{
  budget.step()?;if !seen.insert(s.clone()){return Ok(())}
  // Deterministic minimum available branching, no evidence score. Every
  // possible placement for the chosen uncommitted parent is considered.
  let next=s.parents.iter().enumerate().filter(|(_,p)|p.is_none()).min_by_key(|(i,_)|(by_child[*i].len(),*i)).map(|(i,_)|i);
  if let Some(child)=next{
   for &j in &by_child[child]{budget.step()?;if let Some(t)=join(&s,&placements[j]){visit(path,placements,catalog,pr,by_child,t,seen,budget,out)?}}
  }else if let Some(c)=finish(path,&s,placements,catalog,pr,budget)?{
   if !out.contains_key(&c.tree)&&out.len()>=budget.limits.max_candidates{return Err("complete_candidate_limit")}
   out.insert(c.tree.clone(),c);
  }Ok(())
 }
 visit(path,placements,catalog,pr,&by_child,State{class_ids:vec![None;n],parents:vec![None;n]},&mut BTreeSet::new(),budget,out)
}

/// Pure composer; only registered runtime callers may provide live catalogue
/// and lexical receipts. No public authored-catalogue injection route.
pub(super) fn compose_finite(catalog:&FragmentCatalog,lattice:&A9sLattice,text:&str,limits:&ComposeLimits)->Res<ComposeResult>{
 if !limits.valid(){return Err("composition resource limits outside declared bounds".into())}
 let source_sha256=digest(text);
 let mut result=ComposeResult{schema:SCHEMA.into(),status:"abstain_lexical_lattice".into(),complete_search:false,catalog_sha256:catalog.catalog_sha256.clone(),lattice_receipt_id:lattice.receipt_id.clone(),source_lattice_receipt_id:lattice.source_lattice_receipt_id.clone(),source_sha256:source_sha256.clone(),limits:limits.clone(),path_count:0,catalog_entries_examined:0,enumerated_instances:0,search_states:0,candidates:vec![],diagnostics:vec![]};
 if source_sha256!=lattice.text_sha256||lattice.schema!="idea-a9s-class-lattice-v1"||lattice.classic_weights||lattice.human_semantics_acquired||lattice.world_commitment||lattice.semantic_equivalence_claimed||lattice.sense_resolved{return Err("composition source/class-lattice digest, schema or claim mismatch".into())}
 // Recompute the exact partition and all preserved source member references,
 // including weak provenance, before using any syntactic class. Runtime
 // separately replays the original A9r source-lattice against registered data.
 let _partition=a9s_verify_partition(text,lattice)?;
 if lattice.status!="lexical_class_lattice_candidates"{result.diagnostics.push(format!("lexical_lattice_status:{}",lattice.status));return Ok(result)}
 if text.len()>MAX_SOURCE_BYTES||catalog.entries.len()>MAX_CATALOG_ENTRIES||lattice.tokens.len()>MAX_SPANS||!lattice.fixed_class_cap_satisfied||lattice.tokens.iter().any(|t|t.classes.len()>limits.max_classes_per_span){result.status="abstain_resource_limit".into();result.diagnostics.push("input_catalog_or_lexical_class_lattice_limit".into());return Ok(result)}
 for b in catalog.entries.values(){if !fragment_well_formed(&b.body){return Err("invalid composition catalogue fragment structure".into())}}
 let mut spans=BTreeSet::new();
 for t in &lattice.tokens{
  if t.start>=t.end||text.get(t.start..t.end)!=Some(t.text.as_str())||t.text.chars().any(char::is_whitespace)||!spans.insert((t.start,t.end)){return Err("invalid or duplicate exact lexical span".into())}
  let mut ids=BTreeSet::new();if t.classes.iter().any(|r|r.class_id.is_empty()||!ids.insert(&r.class_id)||r.start!=t.start||r.end!=t.end||r.surface!=t.text||r.lemma_sha256!=digest(&r.lemma)||r.member_ids.is_empty()||r.admitted!=!r.admitted_member_ids.is_empty()){return Err("duplicate or mismatched lexical class/span/lemma receipt".into())}
  if t.wrappers.iter().any(|w|w.get("reusable").and_then(|v|v.as_bool()).is_none()){return Err("wrapper lacks explicit reusable status".into())}
 }
 let mut budget=Budget{limits,states:0,catalog_entries:0,instances:0,proof_edges:0};
 let mut unknown_path=false;let mut reusable_wrapper=false;let mut weak_wrapper=false;let mut out=BTreeMap::new();
 let run=(||->Search<()>{
  let paths=source_paths(text,lattice,&mut budget)?;result.path_count=paths.len();
  if paths.is_empty(){unknown_path=true;return Ok(())}
  for path in paths{
   for &i in &path{for w in &lattice.tokens[i].wrappers{if w.get("reusable").and_then(|v|v.as_bool())==Some(true){reusable_wrapper=true}else{weak_wrapper=true}}}
   if path.iter().any(|&i|lattice.tokens[i].classes.is_empty()){unknown_path=true;continue}
   let pr=path_classes(&path,lattice);let placements=instantiate(catalog,&pr,&mut budget)?;
   let mut parent_supported=vec![false;path.len()];for p in &placements{for (i,_) in &p.explicit_parents{parent_supported[*i]=true}}
   let missing=parent_supported.iter().enumerate().filter_map(|(i,ok)|(!ok).then_some(i)).collect::<Vec<_>>();
   let count_before=out.len();join_search(&path,&placements,catalog,&pr,&mut budget,&mut out)?;
   if out.len()==count_before{
    if !missing.is_empty(){result.diagnostics.push(format!("path:{path:?}:missing_explicit_parent_or_root_evidence_at:{missing:?}"));}
    else{result.diagnostics.push(format!("path:{path:?}:no_complete_compatible_star_cover"));}
   }
  }Ok(())
 })();
 result.catalog_entries_examined=budget.catalog_entries;result.enumerated_instances=budget.instances;result.search_states=budget.states;
 if let Err(reason)=run{result.status="abstain_resource_limit".into();result.diagnostics.push(reason.into());return Ok(result)}
 result.complete_search=true;result.candidates=out.into_values().collect();
 if weak_wrapper{result.diagnostics.push("nonreusable_wrapper_retained_in_lattice".into())}
 if reusable_wrapper{result.diagnostics.push("reusable_wrapper_path_not_composed".into())}
 if unknown_path{result.diagnostics.push("complete_path_with_unresolved_lexical_inventory_or_missing_cover".into())}
 result.status=if reusable_wrapper{"abstain_unsupported_wrapper"}else if weak_wrapper{"abstain_unresolved_weak_wrapper"}else if unknown_path{"abstain_unresolved_lexical_path"}else if result.candidates.is_empty(){"abstain_no_complete_syntax"}else if result.candidates.len()!=1{"abstain_ambiguous_syntax"}else if !result.candidates[0].reusable_cover||!result.candidates[0].lexical_admitted{"abstain_unadmitted_syntax"}else{"syntax_candidate_requires_independent_verification"}.into();
 Ok(result)
}

#[cfg(test)]
mod tests{
 use super::*;
 use super::super::a9r_catalog::{CatalogEntry,Edge,Vertex,OpenPort,OrderPair,Support,SlotSupport};
 use super::super::a9r_lattice::{A9rLattice,A9rReading,A9rToken};
 use super::super::a9s_lattice::a9s_partition;
 use serde_json::{json,Value};

 // Reuse the prior A9r inventions, not a human source row. All source-lattice
 // provenance records below are fabricated mechanics-only typed fixtures.
 // No test invokes a Store registration or external lexical source.
 const INPUT:&str="XevYul zix";
 fn shape(upos:&str)->Shape{Shape{upos:upos.into(),xpos:upos.into(),feats:BTreeMap::new()}}
 fn canonical_id(v:&impl Serialize,field:&str,prefix:&str)->String{let mut j=serde_json::to_value(v).unwrap();j.as_object_mut().unwrap().remove(field);format!("{prefix}{}",sha(&j).unwrap())}
 fn reading(start:usize,end:usize,lemma:&str,upos:&str,member:usize,admitted:bool)->A9rReading{
  let mut r=A9rReading{id:String::new(),start,end,surface:INPUT[start..end].into(),lemma:lemma.into(),lemma_sha256:digest(lemma),upos:upos.into(),xpos:upos.into(),feats:BTreeMap::new(),provenance:"authored_test_only".into(),admitted,source_attested_exact_form:false,evidence:json!({"authored_test_only":true,"member":member})};
  r.id=canonical_id(&r,"id","a9r-read-");r
 }
 fn token(start:usize,end:usize,readings:Vec<A9rReading>)->A9rToken{
  let mut readings=readings;readings.sort_by(|a,b|a.id.cmp(&b.id));
  A9rToken{start,end,text:INPUT[start..end].into(),kind:"word".into(),orthographic:true,readings,wrappers:vec![],morphology:json!({"status":"not_attempted","reason":"authored_test_only"})}
 }
 fn source(left:Vec<A9rReading>)->A9rLattice{
  let mut l=A9rLattice{schema:"idea-a9r-raw-lexical-lattice-v1".into(),status:"lexical_lattice_candidates".into(),text_sha256:digest(INPUT),source_artifact_sha256:Some(digest("authored A9s source pin")),tokens:vec![token(0,3,left),token(3,6,vec![reading(3,6,"Yul","NOUN",0,true)]),token(7,10,vec![reading(7,10,"zix","VERB",0,true)])],diagnostics:vec![],receipt_id:String::new(),classic_weights:false,human_semantics_acquired:false,world_commitment:false};
  l.receipt_id=canonical_id(&l,"receipt_id","a9r-lattice-");l
 }
 fn partition(mut l:A9rLattice)->A9sLattice{
  l.receipt_id=canonical_id(&l,"receipt_id","a9r-lattice-");
  let replay:Value=json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":l.receipt_id,"text_sha256":l.text_sha256,"source_artifact_sha256":l.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":l.status=="lexical_lattice_candidates","world_commitment":false,"human_semantics_acquired":false});
  a9s_partition(INPUT,l,replay).unwrap()
 }
 fn lit(s:&str)->Lexical{Lexical::Literal{lemma_sha256:digest(s)}}
 fn vert(i:usize,upos:&str,lexical:Lexical,incoming:Incoming,outbound_open:Vec<OpenPort>)->Vertex{
  Vertex{vertex:i,shape:shape(upos),lexical,protected:upos=="VERB",incoming,outbound_state:if outbound_open.is_empty(){"closed_complete_basic_star".into()}else{"open".into()},outbound_open}
 }
 fn port(rel:&str,upos:&str,before:bool,adjacent:bool)->OpenPort{OpenPort{state:"open".into(),relation:rel.into(),endpoint_shape:shape(upos),child_before_head:before,adjacent}}
 fn entry(vertices:Vec<Vertex>,edge:Edge,reusable:bool)->CatalogEntry{
  let slots=vertices.iter().filter_map(|v|if let Lexical::Slot{slot}=&v.lexical{Some((slot.to_string(),SlotSupport{doc_count:2,lemma_count:2,cross_doc_distinct:true}))}else{None}).collect::<BTreeMap<_,_>>();
  CatalogEntry{body:FragmentBody{kind:"edge".into(),vertices,edges:vec![edge],order_pairs:vec![OrderPair{before:0,after:1,adjacent:true}],abstraction:if slots.is_empty(){"literal".into()}else{"abstract".into()},scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true},support:Support{document_count:if reusable{2}else{1},witness_count:if reusable{2}else{1},slots,reusable},witness_sha256:vec![digest("authored local fragment receipt")]}
 }
 fn catalog(slot:bool)->FragmentCatalog{
  let left=if slot{Lexical::Slot{slot:0}}else{lit("Xev")};
  let e1=entry(vec![vert(0,"ADJ",left,Incoming::Consumed{head_vertex:1,relation:"amod".into()},vec![]),vert(1,"NOUN",lit("Yul"),Incoming::Open{relation:"nsubj".into(),endpoint_shape:shape("VERB"),child_before_head:true,adjacent:true},vec![])],Edge{child:0,head:1,relation:"amod".into()},true);
  let e2=entry(vec![vert(0,"NOUN",lit("Yul"),Incoming::Consumed{head_vertex:1,relation:"nsubj".into()},vec![port("amod","ADJ",true,true)]),vert(1,"VERB",lit("zix"),Incoming::Root{relation:"root".into()},vec![])],Edge{child:0,head:1,relation:"nsubj".into()},true);
  FragmentCatalog{catalog_sha256:digest("authored catalogue"),aggregate_sha256:digest("authored aggregate"),receipt_sha256:digest("authored receipt"),entries:[("authored-amod-left".into(),e1),("authored-amod-right".into(),e2)].into_iter().collect()}
 }
 fn run(c:&FragmentCatalog,l:&A9sLattice)->ComposeResult{compose_finite(c,l,INPUT,&ComposeLimits::default()).unwrap()}

 #[test]
 fn exact_provenance_members_share_one_syntax_class_and_all_evidence_survives(){
  let raw=source((0..12).map(|i|reading(0,3,"Xev","ADJ",i,i==7)).collect());
  let old=super::super::a9r_compose::compose_finite(&catalog(false),&raw,INPUT,&super::super::a9r_compose::ComposeLimits::default()).unwrap();assert_eq!(old.status,"abstain_resource_limit");
  let l=partition(raw);assert_eq!(l.tokens[0].classes.len(),1);
  let r=run(&catalog(false),&l);assert_eq!(r.status,"syntax_candidate_requires_independent_verification");assert_eq!(r.candidates.len(),1);assert!(r.complete_search);
  let c=&r.candidates[0];assert!(c.lexical_admitted&&c.reusable_cover);assert_eq!(c.class_evidence.len(),3);assert_eq!(c.class_evidence[0].span_index,0);
  assert_eq!(c.class_evidence[0].member_ids,l.tokens[0].classes[0].member_ids);assert_eq!(c.class_evidence[0].member_ids.len(),12);assert_eq!(c.class_evidence[0].admitted_member_ids.len(),1);assert_eq!(c.class_evidence[0].class_id,c.tree.class_ids[0]);
  assert_eq!(c.instances.len(),2);assert_eq!(c.proof_instances,c.instances);assert_eq!(r,run(&catalog(false),&l));
  // Even the weak members' references consume the unchanged proof budget.
  let cap=compose_finite(&catalog(false),&l,INPUT,&ComposeLimits{max_proof_edges:20,..ComposeLimits::default()}).unwrap();assert_eq!(cap.status,"abstain_resource_limit");assert!(!cap.complete_search&&cap.candidates.is_empty());
 }
 #[test]
 fn genuinely_distinct_weak_class_is_a_competing_tree_not_a_quotient(){
  let l=partition(source(vec![reading(0,3,"Xev","ADJ",0,true),reading(0,3,"Xev-variant","ADJ",1,false)]));assert_eq!(l.tokens[0].classes.len(),2);
  let r=run(&catalog(true),&l);assert_eq!(r.status,"abstain_ambiguous_syntax");assert_eq!(r.candidates.len(),2);assert_eq!(r.candidates.iter().filter(|c|c.lexical_admitted&&c.reusable_cover).count(),1);
  let weak=partition(source(vec![reading(0,3,"Xev","ADJ",0,false),reading(0,3,"Xev","ADJ",1,false)]));let r=run(&catalog(false),&weak);assert_eq!(r.status,"abstain_unadmitted_syntax");assert_eq!(r.candidates.len(),1);assert!(!r.candidates[0].lexical_admitted);assert_eq!(r.candidates[0].class_evidence[0].member_ids.len(),2);
 }
 #[test]
 fn nine_distinct_classes_keep_full_receipt_but_refuse_search(){
  let l=partition(source((0..9).map(|i|reading(0,3,&format!("synthetic-A9s-class-{i}"),"ADJ",i,true)).collect()));assert_eq!(l.tokens[0].classes.len(),9);assert!(!l.fixed_class_cap_satisfied);
  let r=run(&catalog(true),&l);assert_eq!(r.status,"abstain_resource_limit");assert!(!r.complete_search);assert!(r.candidates.is_empty());assert_eq!(r.search_states,0);
 }
 #[test]
 fn class_member_omission_tamper_and_semantic_claim_refused_before_search(){
  let mut l=partition(source(vec![reading(0,3,"Xev","ADJ",0,true),reading(0,3,"Xev","ADJ",1,false)]));l.tokens[0].classes[0].member_ids.pop();
  assert!(compose_finite(&catalog(false),&l,INPUT,&ComposeLimits::default()).is_err());
  let mut l=partition(source(vec![reading(0,3,"Xev","ADJ",0,true)]));l.semantic_equivalence_claimed=true;assert!(compose_finite(&catalog(false),&l,INPUT,&ComposeLimits::default()).is_err());
 }
 #[test]
 fn alternative_raw_path_with_unknown_class_blocks_unique_complete_tree(){
  // The merged path is a genuinely observed, typed source alternative. Its
  // orthographic subspan lacks any reading; do not silently drop that path.
  let mut raw=source(vec![]);let mut merged=token(0,6,vec![reading(0,6,"Yul","NOUN",1,true)]);merged.orthographic=false;raw.tokens.insert(1,merged);
  let mut cat=catalog(false);cat.entries.remove("authored-amod-left");let v=&mut cat.entries.get_mut("authored-amod-right").unwrap().body.vertices[0];v.outbound_open.clear();v.outbound_state="closed_complete_basic_star".into();
  let l=partition(raw);let r=run(&cat,&l);assert_eq!(r.status,"abstain_unresolved_lexical_path");assert_eq!(r.path_count,2);assert_eq!(r.candidates.len(),1);assert_eq!(r.candidates[0].tree.span_indices,vec![1,3]);assert_eq!(r.candidates[0].class_evidence[1].span_index,3);
 }
}

