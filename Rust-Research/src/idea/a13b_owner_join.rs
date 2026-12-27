//! Separate bounded A9w expanded-directory placement closure. The old A9u
//! global catalogue/admission route remains untouched. Relevance is necessary,
//! never an edge witness. Every accepted tree needs *compatible*, explicit
//! incoming/root evidence; owner partitions constrain whole dependency stars.
//! No syntax authority is promoted even when two finite engines agree.
use super::{Res,sha};
use super::a9r_catalog::{FragmentCatalog,FragmentBody,Incoming,Lexical,Shape,Support};
use super::a9u_compose::{ComposeLimits,PathAlternative,ComponentClass,Tree,TreeEdge,Instance,Candidate,ClassEvidence};
use super::a9t_star::{Context,StarEntry};
use super::a9v_owner_partition::{OwnerPartition,OwnerRole,OwnerGroup,match_complete_placement};
use super::a9w_relevance::{ContextDirectory,ContextEntry,RelevanceReceipt};
use super::a13c_obligation_index::{PlacementObligations,CompleteTree,ObligationIndex,Work,direct_verify};
use serde::Serialize;
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};

const MAX_EXAMINATIONS:usize=1_000_000;
const MAX_WORK:usize=8_000_000;
const MAX_RECEIPT_BYTES:usize=3*1024*1024;
type Stop=Result<(),String>;
fn need(ok:bool,msg:&str)->Stop{if ok{Ok(())}else{Err(format!("invalid:{msg}"))}}
#[derive(Clone,Copy)]
enum StateStage{Placement,Domain,ProducerEnter,ProducerTrial,ProducerMatcher,CheckerLexical,CheckerParent}
#[derive(Clone,Debug,Default,Serialize,PartialEq,Eq)]
struct StageCounts{
 path_inventory_states:usize,placement_option_trials:usize,domain_commitment_trials:usize,
 producer_parent_search_entries:usize,producer_parent_option_trials:usize,producer_full_matcher_trials:usize,
 checker_lexical_search_entries:usize,checker_parent_search_entries:usize,
 // Independently bounded structural-work diagnostics, not extra search states.
 checker_full_matcher_trials:usize,
}
impl StageCounts{
 fn state_sum(&self)->usize{self.path_inventory_states+self.placement_option_trials+self.domain_commitment_trials+self.producer_parent_search_entries+self.producer_parent_option_trials+self.producer_full_matcher_trials+self.checker_lexical_search_entries+self.checker_parent_search_entries}
}
#[derive(Clone,Debug,Default,Serialize,PartialEq,Eq)]
struct ComplementCounts{verified_trees:usize,selected_obligations:usize,omitted_obligations:usize,index_work:usize,independent_scan_work:usize}
#[derive(Clone,Debug,Default,Serialize,PartialEq,Eq)]
pub(super) struct Counts{
 states:usize,instances:usize,body_examinations:usize,proof_refs:usize,structural_work:usize,candidates:usize,
 // Legacy A13b exact receipt schema and values are unchanged.
 #[serde(skip_serializing_if="Option::is_none")]
 stage_counts:Option<StageCounts>,
 #[serde(skip_serializing_if="Option::is_none")]
 complement_counts:Option<ComplementCounts>,
}
struct Meter{limits:ComposeLimits,counts:Counts}
impl Meter{
 fn add(x:&mut usize,n:usize,cap:usize,label:&str)->Stop{let next=x.checked_add(n).ok_or("invalid:counter_overflow")?;if next>cap{return Err(format!("resource:{label}"))}*x=next;Ok(())}
 fn state(&mut self,stage:StateStage)->Stop{
  Self::add(&mut self.counts.states,1,self.limits.max_states,"search_state_limit")?;
  if let Some(s)=self.counts.stage_counts.as_mut(){let v=match stage{
   StateStage::Placement=>&mut s.placement_option_trials,StateStage::Domain=>&mut s.domain_commitment_trials,
   StateStage::ProducerEnter=>&mut s.producer_parent_search_entries,StateStage::ProducerTrial=>&mut s.producer_parent_option_trials,
   StateStage::ProducerMatcher=>&mut s.producer_full_matcher_trials,StateStage::CheckerLexical=>&mut s.checker_lexical_search_entries,StateStage::CheckerParent=>&mut s.checker_parent_search_entries};*v+=1;}
  Ok(())
 }
 fn instance(&mut self)->Stop{Self::add(&mut self.counts.instances,1,self.limits.max_instances,"fragment_instance_limit")}
 fn examination(&mut self)->Stop{Self::add(&mut self.counts.body_examinations,1,MAX_EXAMINATIONS,"catalogue_examination_limit")}
 fn proof(&mut self,n:usize)->Stop{Self::add(&mut self.counts.proof_refs,n,self.limits.max_proof_edges,"proof_reference_limit")}
 fn work(&mut self,n:usize)->Stop{Self::add(&mut self.counts.structural_work,n,MAX_WORK,"structural_work_limit")}
 fn candidate(&mut self)->Stop{Self::add(&mut self.counts.candidates,1,self.limits.max_candidates,"candidate_limit")}
 fn start(limits:ComposeLimits,initial:Counts)->Result<Self,String>{
  let mut m=Self{limits,counts:initial};m.proof(0)?;m.work(0)?;Self::add(&mut m.counts.states,0,m.limits.max_states,"search_state_limit")?;
  Ok(m)
 }
}
#[derive(Clone,Copy)]
struct Entry<'a>{body:&'a FragmentBody,support:&'a Support,context:Option<&'a ContextEntry>}
impl<'a> Entry<'a>{
 fn context(&self,i:usize)->&Context{self.context.map(|c|&c.contexts[i]).unwrap_or(&Context::Plain)}
 fn incoming(&self,i:usize)->&Context{self.context.and_then(|c|c.incoming_contexts[i].as_ref()).unwrap_or(&Context::Plain)}
 fn outgoing(&self,i:usize,j:usize)->&Context{self.context.map(|c|&c.outbound_contexts[i][j]).unwrap_or(&Context::Plain)}
 fn partition(&self)->&[OwnerGroup]{self.context.map(|c|c.owner_partition.as_slice()).unwrap_or(&[])}
 fn star(&self)->StarEntry{
  let n=self.body.vertices.len();
  StarEntry{body:self.body.clone(),contexts:(0..n).map(|i|self.context(i).clone()).collect(),
   incoming_contexts:self.body.vertices.iter().enumerate().map(|(i,v)|matches!(v.incoming,Incoming::Open{..}).then(||self.incoming(i).clone())).collect(),
   outbound_contexts:self.body.vertices.iter().enumerate().map(|(i,v)|v.outbound_open.iter().enumerate().map(|(j,_)|self.outgoing(i,j).clone()).collect()).collect(),
   support:self.support.clone(),witness_sha256:vec![]}
 }
}
struct Directory<'a>{base:&'a FragmentCatalog,context:&'a ContextDirectory}
impl<'a> Directory<'a>{
 fn entry(&self,id:&str)->Result<Entry<'a>,String>{
  match (self.base.entries.get(id),self.context.entries.get(id)){
   (Some(e),None)=>Ok(Entry{body:&e.body,support:&e.support,context:None}),
   (None,Some(e))=>Ok(Entry{body:&e.body,support:&e.support,context:Some(e)}),
   _=>Err("invalid:unbound_or_aliased_fragment".into())
  }
 }
}
fn shape(c:&ComponentClass)->Shape{Shape{upos:c.upos.clone(),xpos:c.xpos.clone(),feats:c.feats.clone()}}
fn fits(e:Entry<'_>,v:usize,c:&ComponentClass)->bool{
 let x=&e.body.vertices[v];x.shape==shape(c)&&e.context(v)==&c.context&&match &x.lexical{
  Lexical::Literal{lemma_sha256}=>lemma_sha256==&c.lemma_sha256,
  Lexical::Slot{slot}=>*slot==v&&!x.protected&&matches!(c.context,Context::Plain)&&matches!(c.upos.as_str(),"NOUN"|"ADJ"),
 }
}
fn admissible_order(body:&FragmentBody,map:&[usize])->bool{
 body.order_pairs.iter().filter(|o|o.after<map.len()).all(|o|map[o.before]<map[o.after]&&(map[o.before].abs_diff(map[o.after])==1)==o.adjacent)
}
/// Producer: enumerate typed, ordered placements vertex-first and preserve
/// exact class IDs, including unadmitted alternatives.
fn placements_producer(d:&Directory,ids:&[String],path:&PathAlternative,m:&mut Meter)->Result<Vec<Instance>,String>{
 fn rec(e:Entry<'_>,id:&str,opts:&[Vec<(usize,String)>],map:&mut Vec<usize>,cs:&mut Vec<String>,out:&mut Vec<Instance>,m:&mut Meter)->Stop{
  m.work(1)?;let i=map.len();
  if i==opts.len(){m.instance()?;out.push(Instance{fragment_id:id.into(),mapping:map.clone(),class_ids:cs.clone()});return Ok(())}
  for (p,c) in &opts[i]{m.state(StateStage::Placement)?;m.work(1)?;if map.last().is_some_and(|x|*x>=*p){continue}map.push(*p);
   if admissible_order(e.body,map){cs.push(c.clone());rec(e,id,opts,map,cs,out,m)?;cs.pop();}map.pop();
  }Ok(())
 }
 let mut out=Vec::new();
 for id in ids{m.examination()?;m.work(1)?;let e=d.entry(id)?;let mut opts=Vec::new();
  for v in 0..e.body.vertices.len(){let mut x=Vec::new();for (p,classes) in path.components.iter().enumerate(){for c in classes{
   m.work(1)?;if fits(e,v,c){x.push((p,c.class_id.clone()))}
  }}opts.push(x);}
  if opts.iter().any(Vec::is_empty){continue}
  rec(e,id,&opts,&mut vec![],&mut vec![],&mut out,m)?;
 }
 out.sort();need(out.windows(2).all(|p|p[0]!=p[1]),"duplicate producer placement")?;Ok(out)
}
/// Independent enumeration: choose increasing physical component tuples,
/// then independently check every lexical tuple at those positions. No
/// producer-selected placement list, domain, pruning trace or owner matcher.
fn placements_checker(d:&Directory,ids:&[String],path:&PathAlternative,m:&mut Meter)->Result<Vec<Instance>,String>{
 fn lex(e:Entry<'_>,id:&str,path:&PathAlternative,map:&[usize],cs:&mut Vec<String>,out:&mut Vec<Instance>,m:&mut Meter)->Stop{
  m.work(1)?;let v=cs.len();
  if v==map.len(){m.instance()?;out.push(Instance{fragment_id:id.into(),mapping:map.to_vec(),class_ids:cs.clone()});return Ok(())}
  let x=&e.body.vertices[v];
  for c in &path.components[map[v]]{
   m.work(1)?;
   if x.shape.upos!=c.upos||x.shape.xpos!=c.xpos||x.shape.feats!=c.feats||e.context(v)!=&c.context{continue}
   let lexical=match &x.lexical{Lexical::Literal{lemma_sha256}=>lemma_sha256==&c.lemma_sha256,
     Lexical::Slot{slot}=>*slot==v&&!x.protected&&matches!(c.context,Context::Plain)&&matches!(c.upos.as_str(),"ADJ"|"NOUN")};
   if lexical{cs.push(c.class_id.clone());lex(e,id,path,map,cs,out,m)?;cs.pop();}
  }Ok(())
 }
 fn maps(e:Entry<'_>,id:&str,path:&PathAlternative,at:usize,map:&mut Vec<usize>,out:&mut Vec<Instance>,m:&mut Meter)->Stop{
  m.work(1)?;
  if map.len()==e.body.vertices.len(){
   if e.body.order_pairs.iter().any(|o|(map[o.after]==map[o.before]+1)!=o.adjacent){return Ok(())}
   return lex(e,id,path,map,&mut vec![],out,m)
  }
  for p in at..path.components.len(){m.work(1)?;if path.components.len()-p<e.body.vertices.len()-map.len(){break}
   // Safe independent class-existence check avoids materializing impossible position tuples.
   m.work(path.components[p].len())?;
   if !path.components[p].iter().any(|c|{let v=map.len();let x=&e.body.vertices[v];x.shape.upos==c.upos&&x.shape.xpos==c.xpos&&x.shape.feats==c.feats&&e.context(v)==&c.context}){continue}
   map.push(p);maps(e,id,path,p+1,map,out,m)?;map.pop();
  }Ok(())
 }
 let mut out=Vec::new();for id in ids{m.examination()?;let e=d.entry(id)?;maps(e,id,path,0,&mut vec![],&mut out,m)?;}
 out.sort();need(out.windows(2).all(|p|p[0]!=p[1]),"duplicate checker placement")?;Ok(out)
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct Parent{child_class:String,head:Option<(usize,String)>,relation:String}
fn domains(d:&Directory,p:&[Instance],n:usize,m:&mut Meter)->Result<Vec<BTreeSet<Parent>>,String>{
 let mut ds=vec![BTreeSet::new();n];
 for i in p{let e=d.entry(&i.fragment_id)?;
  for v in &e.body.vertices{m.state(StateStage::Domain)?;m.work(1)?;if let Incoming::Root{relation}=&v.incoming{ds[i.mapping[v.vertex]].insert(Parent{child_class:i.class_ids[v.vertex].clone(),head:None,relation:relation.clone()});}}
  for a in &e.body.edges{m.state(StateStage::Domain)?;m.work(1)?;ds[i.mapping[a.child]].insert(Parent{child_class:i.class_ids[a.child].clone(),head:Some((i.mapping[a.head],i.class_ids[a.head].clone())),relation:a.relation.clone()});}
 }Ok(ds)
}
fn class<'a>(path:&'a PathAlternative,i:usize,id:&str)->Result<&'a ComponentClass,String>{
 path.components[i].iter().find(|c|c.class_id==id).ok_or("invalid:missing_selected_class".into())
}
/// Verify independently enumerated physical owner positions are still exact.
/// Upstream path inventory already checks raw input and complete tokenization.
fn owner_positions(path:&PathAlternative)->Result<Vec<usize>,String>{
 let mut out=vec![];let mut old=0;let mut seen=BTreeSet::new();
 for (i,p) in path.choices.iter().enumerate(){
  need(p.start>=old&&p.start<p.end&&seen.insert(p.span_index)&&p.unresolved_reason.is_none(),"invalid owner choice")?;old=p.end;
  let plain=p.alignment=="plain";let virt=p.alignment=="virtual_replace_whole";
  need(if plain{p.variant_id.is_none()&&p.ownership.len()==1}else{p.variant_id.is_some()&&(virt||p.alignment=="exact_partition")&&(2..=4).contains(&p.ownership.len())},"invalid owner alignment")?;
  let mut cursor=p.start;
  for (j,o) in p.ownership.iter().enumerate(){let pos=out.len();
   need(pos<path.components.len()&&o.ordinal==j&&o.virtual_component==virt,"invalid owner position")?;
   if virt{need(o.raw_start.is_none()&&o.raw_end.is_none(),"virtual has offsets")?;}
   else{need(o.raw_start==Some(cursor)&&o.raw_end.is_some_and(|e|e>cursor&&e<=p.end),"invalid exact owner partition")?;cursor=o.raw_end.unwrap();}
   let expected=if plain{Context::Plain}else{Context::Wrapper{variant_id:p.variant_id.clone().unwrap(),ordinal:j,arity:p.ownership.len(),virtual_component:virt}};
   need(!path.components[pos].is_empty()&&path.components[pos].iter().all(|c|c.span_index==p.span_index&&c.context==expected),"component ownership disagreement")?;
   out.push(i);
  }
  need(virt||cursor==p.end,"owner does not cover parent")?;
 }
 need(out.len()==path.components.len(),"omitted owner components")?;Ok(out)
}
fn parent_vector(tree:&Tree,n:usize)->Result<Vec<Option<(usize,String)>>,String>{
 let mut p=vec![None;n];need(tree.root<n&&tree.edges.len()+1==n,"invalid tree denominator")?;
 for e in &tree.edges{need(e.child<n&&e.head<n&&e.child!=tree.root&&e.child!=e.head&&!e.relation.is_empty()&&e.relation!="root","invalid tree edge")?;need(p[e.child].replace((e.head,e.relation.clone())).is_none(),"duplicate parent")?;}
 Ok(p)
}
fn rooted(p:&[Option<(usize,String)>],root:usize)->bool{
 p.iter().filter(|x|x.is_none()).count()==1&&(0..p.len()).all(|i|{
  let mut j=i;for _ in 0..p.len(){if j==root{return true}let Some((h,_))=&p[j]else{return false};j=*h;}false
 })
}
/// Separate verifier for complete owner/star compatibility. Compare every
/// actual external endpoint descriptor and exact multiplicity, then compare
/// normalized groups of actual parent-occurrence roles. It never uses the
/// producer's owner projection or canonical_partition implementation.
fn checker_match(e:Entry<'_>,i:&Instance,tree:&Tree,path:&PathAlternative,m:&mut Meter)->Result<bool,String>{
 let n=path.components.len();let parents=parent_vector(tree,n)?;
 let selected=(0..n).map(|k|class(path,k,&tree.class_ids[k])).collect::<Result<Vec<_>,_>>()?;
 // The verifier resolves each selected lexical class's independently verified
 // physical parent-span ID back to its owning choice; it does not use the
 // producer's flattened parent-position mapping.
 let physical_parents=selected.iter().map(|c|path.choices.iter().position(|p|p.span_index==c.span_index)
  .ok_or("invalid:checker class parent span absent")).collect::<Result<Vec<_>,_>>()?;
 let mut groups=BTreeMap::<usize,Vec<OwnerRole>>::new();
 let mut record=|r:OwnerRole,pos:usize|{if !matches!(selected[pos].context,Context::Plain){groups.entry(physical_parents[pos]).or_default().push(r)}};
 for (v,x) in e.body.vertices.iter().enumerate(){
  m.work(n+1)?;let pos=i.mapping[v];let c=selected[pos];
  if i.class_ids[v]!=c.class_id||x.shape.upos!=c.upos||x.shape.xpos!=c.xpos||x.shape.feats!=c.feats||e.context(v)!=&c.context{return Ok(false)}
  match &x.lexical{Lexical::Literal{lemma_sha256} if lemma_sha256!=&c.lemma_sha256=>return Ok(false),
    Lexical::Slot{slot} if *slot!=v||x.protected||!matches!(c.context,Context::Plain)||!matches!(c.upos.as_str(),"NOUN"|"ADJ")=>return Ok(false),_=>{}}
  record(OwnerRole::Vertex{center:v,shape:shape(c),context:c.context.clone()},pos);
  match (&x.incoming,&parents[pos]){
   (Incoming::Root{relation},None) if relation=="root"=>{},
   (Incoming::Consumed{head_vertex,relation},Some((h,r))) if *h==i.mapping[*head_vertex]&&r==relation=>{},
   (Incoming::Open{relation,endpoint_shape,child_before_head,adjacent},Some((h,r))) if !i.mapping.contains(h)&&r==relation&&shape(selected[*h])==*endpoint_shape&&(pos<*h)==*child_before_head&&(pos.abs_diff(*h)==1)==*adjacent&&e.incoming(v)==&selected[*h].context=>{
     record(OwnerRole::Incoming{center:v,relation:r.clone(),endpoint_shape:shape(selected[*h]),child_before_head:pos<*h,adjacent:pos.abs_diff(*h)==1,context:selected[*h].context.clone()},*h);
   },
   _=>return Ok(false)
  }
  let mut actual=Vec::new();
  for (child,p) in parents.iter().enumerate(){if let Some((head,r))=p{if *head!=pos{continue}
   if let Some(k)=i.mapping.iter().position(|q|*q==child){
     if !e.body.edges.iter().any(|a|a.child==k&&a.head==v&&a.relation==*r){return Ok(false)}
   }else{
    let role=OwnerRole::Outbound{center:v,relation:r.clone(),endpoint_shape:shape(selected[child]),child_before_head:child<pos,adjacent:child.abs_diff(pos)==1,context:selected[child].context.clone()};
    actual.push(role.clone());record(role,child);
   }
  }}
  let mut expected=x.outbound_open.iter().enumerate().map(|(j,p)|OwnerRole::Outbound{center:v,relation:p.relation.clone(),endpoint_shape:p.endpoint_shape.clone(),child_before_head:p.child_before_head,adjacent:p.adjacent,context:e.outgoing(v,j).clone()}).collect::<Vec<_>>();
  actual.sort();expected.sort();if actual!=expected{return Ok(false)}
 }
 if e.body.order_pairs.iter().any(|o|i.mapping[o.before]>=i.mapping[o.after]||(i.mapping[o.after]==i.mapping[o.before]+1)!=o.adjacent){return Ok(false)}
 // Compare typed multisets of unordered groups. The normalized roles are
 // sorted by Ord, independently of the source's canonical JSON sort.
 let mut actual=Vec::new();for (owner,mut roles) in groups{roles.sort();let p=&path.choices[owner];
  actual.push((p.variant_id.clone().ok_or("invalid:wrapper role owned by plain choice")?,p.ownership.len(),p.alignment.clone(),roles));
 }
 let mut expected=e.partition().iter().map(|g|{let mut roles=g.roles.clone();roles.sort();(g.variant_id.clone(),g.arity,g.alignment.clone(),roles)}).collect::<Vec<_>>();
 actual.sort();expected.sort();Ok(actual==expected)
}
#[derive(Default)]
struct Cover{vertices:BTreeSet<usize>,heads:BTreeSet<usize>}
impl Cover{
 fn add(&mut self,e:Entry<'_>,i:&Instance){self.vertices.extend(i.mapping.iter().copied());
  for v in &e.body.vertices{if matches!(v.incoming,Incoming::Root{..}){self.heads.insert(i.mapping[v.vertex]);}}
  for a in &e.body.edges{self.heads.insert(i.mapping[a.child]);}
 }
 fn complete(&self,n:usize)->bool{self.vertices.len()==n&&self.heads.len()==n}
}
/// Source producer and independent checker build exact obligation rows from
/// separate full placement inventories and distinct edge/vertex representations.
/// No open port is a parent obligation, and weak rows remain in the universe.
fn obligations(d:&Directory,instances:&[Instance],checker:bool,m:&mut Meter)->Result<Vec<PlacementObligations>,String>{
 let mut out=Vec::new();
 for i in instances{let e=d.entry(&i.fragment_id)?;let k=i.mapping.len();m.work(1+4*k+e.body.edges.len())?;
  need(e.body.vertices.len()==k&&i.class_ids.len()==k,"obligation mapping cardinality")?;
  let mut explicit=vec![None;k];
  for (v,x) in e.body.vertices.iter().enumerate(){need(x.vertex==v,"invalid obligation vertex")?;
   match &x.incoming{Incoming::Root{relation}=>explicit[v]=Some((None,relation.clone())),
    Incoming::Consumed{head_vertex,relation} if checker=>{need(*head_vertex<k,"invalid consumed head")?;explicit[v]=Some((Some(i.mapping[*head_vertex]),relation.clone()));},_=>{}}
  }
  if !checker{for a in &e.body.edges{need(a.child<k&&a.head<k&&explicit[a.child].is_none(),"invalid explicit edge obligation")?;explicit[a.child]=Some((Some(i.mapping[a.head]),a.relation.clone()));}}
  out.push(PlacementObligations{mapping:i.mapping.clone(),classes:i.class_ids.clone(),explicit});
 }
 Ok(out)
}
/// Both independent complement checking and index operations draw on the
/// same producer structural-work budget. All charged work remains counted
/// even when an operation refuses, and no new budget is introduced.
fn index_work<T>(m:&mut Meter,independent:bool,f:impl FnOnce(&mut Work)->Result<T,String>)->Result<T,String>{
 let remaining=MAX_WORK.checked_sub(m.counts.structural_work).ok_or("invalid:work meter overflow")?;
 if remaining==0{return Err("resource:structural_work_limit".into())}
 let mut w=Work::new(remaining)?;let result=f(&mut w);let used=w.used();m.work(used)?;
 let stats=m.counts.complement_counts.as_mut().ok_or("invalid:missing complement meter")?;
 if independent{stats.independent_scan_work+=used}else{stats.index_work+=used};result
}
struct IndexedPath{index:ObligationIndex,independent:Vec<PlacementObligations>,chain:String,trees:usize,selected:usize,omitted:usize}
impl IndexedPath{
 fn new(d:&Directory,a:&[Instance],b:&[Instance],n:usize,m:&mut Meter)->Result<Self,String>{
  let raw=obligations(d,a,false,m)?;let independent=obligations(d,b,true,m)?;
  m.work(raw.iter().chain(&independent).map(|p|1+3*p.mapping.len()).sum::<usize>())?;
  need(raw==independent,"independent obligation inventories disagree")?;
  // Account for inventory serialization before building its index seal.
  m.work(raw.iter().map(|p|1+3*p.mapping.len()).sum::<usize>())?;
  let index=index_work(m,false,|w|ObligationIndex::build(n,&raw,w))?;
  m.work(a.iter().map(|p|2+3*p.mapping.len()).sum::<usize>())?;
  Ok(Self{index,independent,chain:sha(&("idea-a13c-exact-complement-chain-v1",a)).map_err(|e|format!("invalid:{e}"))?,trees:0,selected:0,omitted:0})
 }
 fn filter(&mut self,tree:&Tree,m:&mut Meter)->Result<Vec<usize>,String>{
  let n=tree.class_ids.len();m.work(n*n+2*n)?;let p=parent_vector(tree,n)?;
  let complete=CompleteTree{classes:tree.class_ids.clone(),parents:p.iter().map(|x|x.as_ref().map(|(h,_)|*h)).collect(),relations:p.iter().map(|x|x.as_ref().map(|(_,r)|r.clone()).unwrap_or_else(||"root".into())).collect()};
  // The frozen core's index work and direct all-row independent scan are
  // further charged for complete inventory/digest and receipt construction.
  m.work(self.independent.len()+n*n+n)?;
  let complement=index_work(m,false,|w|self.index.propose(&complete,w))?;
  m.work(self.independent.iter().map(|p|1+3*p.mapping.len()).sum::<usize>()+self.independent.len()+n*n+n)?;
  index_work(m,true,|w|direct_verify(&self.independent,&complete,&complement,w))?;
  m.work(complement.selected.len()+complement.omitted_count+1)?;m.proof(1)?;
  self.chain=sha(&(&self.chain,tree,&complement)).map_err(|e|format!("invalid:{e}"))?;self.trees+=1;self.selected+=complement.selected.len();self.omitted+=complement.omitted_count;
  let c=m.counts.complement_counts.as_mut().ok_or("invalid:missing complement meter")?;
  c.verified_trees+=1;c.selected_obligations+=complement.selected.len();c.omitted_obligations+=complement.omitted_count;
  Ok(complement.selected)
 }
}
/// Candidate output intentionally uses original path-local indices. A9v's
/// owner matcher historically expects repeated raw parent span indices, so
/// pass a *separate clone* carrying that convention only to that matcher.
fn candidate(d:&Directory,instances:&[Instance],tree:Tree,path:&PathAlternative,owners:&[usize],checker:bool,m:&mut Meter)->Result<Option<Candidate>,String>{
 let n=path.components.len();let mut all=Cover::default();let mut admitted=Cover::default();
 let mut checker_vertices=vec![false;n];let mut checker_parents=vec![false;n];
 let mut checker_proof_vertices=vec![false;n];let mut checker_proof_parents=vec![false;n];
 let mut compatible=Vec::new();let mut proof=Vec::new();let mut protected=false;
 let mut physical_tree=tree.clone();physical_tree.span_indices=owners.iter().map(|i|path.choices[*i].span_index).collect();
 for i in instances{let e=d.entry(&i.fragment_id)?;
  if !checker{m.state(StateStage::ProducerMatcher)?;}else if let Some(s)=m.counts.stage_counts.as_mut(){s.checker_full_matcher_trials+=1;}
  let k=e.body.vertices.len();
  // Conservative charge covers complete selected-class lookup, owner
  // reconstruction and each mapped vertex's full n-component star scan.
  m.work(1+n*(8+k+4)+k*n)?;
  let valid=if checker{checker_match(e,i,&tree,path,m)?}else{
   let partition:OwnerPartition=e.partition().to_vec();
   match_complete_placement(&e.star(),&partition,i,&physical_tree,path).map_err(|why|format!("invalid:{why}"))?
  };
  if !valid{continue}
  compatible.push(i.clone());protected|=e.body.vertices.iter().any(|v|v.protected);
  let usable=e.support.reusable&&i.mapping.iter().all(|p|class(path,*p,&tree.class_ids[*p]).is_ok_and(|c|c.admitted));
  if checker{
   // Independent explicit-parent coverage uses source incoming variants,
   // not the producer's internal-edge inventory accumulator.
   for (v,&pos) in i.mapping.iter().enumerate(){
    checker_vertices[pos]=true;if usable{checker_proof_vertices[pos]=true}
    if matches!(e.body.vertices[v].incoming,Incoming::Root{..}|Incoming::Consumed{..}){
     checker_parents[pos]=true;if usable{checker_proof_parents[pos]=true}
    }
   }
  }else{all.add(e,i);if usable{admitted.add(e,i);}}
  if usable{proof.push(i.clone());}
 }
 let complete=if checker{checker_vertices.iter().chain(&checker_parents).all(|x|*x)}else{all.complete(n)};
 if !complete{return Ok(None)}
 let reusable_cover=if checker{checker_proof_vertices.iter().chain(&checker_proof_parents).all(|x|*x)}else{admitted.complete(n)};
 let class_evidence=(0..n).map(|p|{
  let c=class(path,p,&tree.class_ids[p])?;
  Ok(ClassEvidence{span_index:p,class_id:c.class_id.clone(),member_ids:c.member_ids.clone(),admitted_member_ids:c.admitted_member_ids.clone()})
 }).collect::<Result<Vec<_>,String>>()?;
 let refs=compatible.len()+proof.len()+class_evidence.iter().map(|x|x.member_ids.len()+x.admitted_member_ids.len()).sum::<usize>();
 m.proof(refs)?;m.candidate()?;
 compatible.sort();proof.sort();
 let candidate_id=format!("a13bc-{}",sha(&tree).map_err(|e|format!("invalid:{e}"))?);
 Ok(Some(Candidate{candidate_id,tree,instances:compatible,proof_instances:proof,class_evidence,reusable_cover,
  lexical_admitted:(0..n).all(|p|class(path,p,&physical_tree.class_ids[p]).is_ok_and(|c|c.admitted)),protected}))
}
fn build_tree(path:&PathAlternative,parents:&[Parent])->Option<Tree>{
 let root=parents.iter().position(|p|p.head.is_none())?;
 let choices=parents.iter().map(|p|p.head.as_ref().map(|(h,_)|(*h,p.relation.clone()))).collect::<Vec<_>>();
 if !rooted(&choices,root)||parents.iter().enumerate().any(|(i,p)|p.head.as_ref().is_some_and(|(h,c)|*h==i||parents[*h].child_class!=*c)){return None}
 Some(Tree{path_id:path.path_id.clone(),span_indices:(0..parents.len()).collect(),class_ids:parents.iter().map(|p|p.child_class.clone()).collect(),root,
  edges:choices.into_iter().enumerate().filter_map(|(child,x)|x.map(|(head,relation)|TreeEdge{child,head,relation})).collect()})
}
/// Independent verifier reconstructs roots and follows chains using a visited
/// set; the producer's rooted/build_tree decisions are not used here.
fn checked_tree(path:&PathAlternative,parents:&[Parent])->Option<Tree>{
 let roots=parents.iter().enumerate().filter_map(|(i,p)|p.head.is_none().then_some(i)).collect::<Vec<_>>();
 if roots.len()!=1{return None}let root=roots[0];let n=parents.len();
 for i in 0..n{
  let mut j=i;let mut seen=BTreeSet::new();
  while j!=root{
   if !seen.insert(j){return None}let (h,c)=parents[j].head.as_ref()?;
   if *h>=n||parents[*h].child_class!=*c{return None}j=*h;
  }
 }
 let edges=parents.iter().enumerate().filter_map(|(child,x)|x.head.as_ref().map(|(head,_)|TreeEdge{child,head:*head,relation:x.relation.clone()})).collect();
 Some(Tree{path_id:path.path_id.clone(),span_indices:(0..n).collect(),class_ids:parents.iter().map(|p|p.child_class.clone()).collect(),root,edges})
}
fn add_result(out:&mut BTreeMap<String,Candidate>,c:Option<Candidate>)->Stop{
 if let Some(c)=c{need(out.insert(c.candidate_id.clone(),c).is_none(),"duplicate candidate identity")?}Ok(())
}
/// Producer chooses incoming decisions position-by-position, checking already
/// fixed child/head class consistency. Open ports never enter the domains.
fn produce_trees(d:&Directory,p:&[Instance],path:&PathAlternative,owners:&[usize],m:&mut Meter,indexed:&mut Option<IndexedPath>)->Result<BTreeMap<String,Candidate>,String>{
 fn walk(d:&Directory,p:&[Instance],path:&PathAlternative,owners:&[usize],domains:&[BTreeSet<Parent>],chosen:&mut Vec<Parent>,out:&mut BTreeMap<String,Candidate>,m:&mut Meter,indexed:&mut Option<IndexedPath>)->Stop{
  m.state(StateStage::ProducerEnter)?;let i=chosen.len();
  if i==domains.len(){if let Some(t)=build_tree(path,chosen){
    if let Some(index)=indexed.as_mut(){let selected=index.filter(&t,m)?;
     // Exact independent complement excludes only provably impossible
     // obligations. Every retained original instance uses the unmodified
     // full star/owner matcher and retains original weak/proof provenance.
     m.work(selected.len()+selected.iter().map(|j|p[*j].mapping.len()).sum::<usize>())?;
     let full=selected.iter().map(|j|p[*j].clone()).collect::<Vec<_>>();
     add_result(out,candidate(d,&full,t,path,owners,false,m)?)?;
    }else{add_result(out,candidate(d,p,t,path,owners,false,m)?)?;}
   }return Ok(())}
  for x in &domains[i]{m.state(StateStage::ProducerTrial)?;m.work(1)?;
   if x.head.is_none()&&chosen.iter().any(|q|q.head.is_none()){continue}
   if x.head.as_ref().is_some_and(|(h,c)|*h<i&&chosen[*h].child_class!=*c){continue}
   if chosen.iter().any(|q|q.head.as_ref().is_some_and(|(h,c)|*h==i&&*c!=x.child_class)){continue}
   chosen.push(x.clone());walk(d,p,path,owners,domains,chosen,out,m,indexed)?;chosen.pop();
  }Ok(())
 }
 let domains=domains(d,p,path.components.len(),m)?;let mut out=BTreeMap::new();walk(d,p,path,owners,&domains,&mut vec![],&mut out,m,indexed)?;Ok(out)
}
/// Checker chooses lexical classes first, then explicit incoming choices
/// from its own placements. It does not depend on producer tree search.
fn check_trees(d:&Directory,p:&[Instance],path:&PathAlternative,owners:&[usize],m:&mut Meter)->Result<BTreeMap<String,Candidate>,String>{
 fn parents(d:&Directory,p:&[Instance],path:&PathAlternative,owners:&[usize],ds:&[Vec<Parent>],chosen:&mut Vec<Parent>,out:&mut BTreeMap<String,Candidate>,m:&mut Meter)->Stop{
  m.state(StateStage::CheckerParent)?;let i=chosen.len();
  if i==ds.len(){if let Some(t)=checked_tree(path,chosen){add_result(out,candidate(d,p,t,path,owners,true,m)?)?}return Ok(())}
  for x in &ds[i]{m.work(1)?;chosen.push(x.clone());parents(d,p,path,owners,ds,chosen,out,m)?;chosen.pop();}
  Ok(())
 }
 fn lexical(d:&Directory,p:&[Instance],path:&PathAlternative,owners:&[usize],chosen:&mut Vec<String>,out:&mut BTreeMap<String,Candidate>,m:&mut Meter)->Stop{
  m.state(StateStage::CheckerLexical)?;let n=path.components.len();
  if chosen.len()!=n{for c in &path.components[chosen.len()]{m.work(1)?;chosen.push(c.class_id.clone());lexical(d,p,path,owners,chosen,out,m)?;chosen.pop();}return Ok(())}
  let mut ds=vec![BTreeSet::new();n];
  for i in p{m.work(i.mapping.len()+1)?;if i.mapping.iter().enumerate().any(|(j,k)|chosen[*k]!=i.class_ids[j]){continue}let e=d.entry(&i.fragment_id)?;
   for (v,x) in e.body.vertices.iter().enumerate(){if let Incoming::Root{relation}=&x.incoming{ds[i.mapping[v]].insert(Parent{child_class:chosen[i.mapping[v]].clone(),head:None,relation:relation.clone()});}}
   for a in &e.body.edges{ds[i.mapping[a.child]].insert(Parent{child_class:chosen[i.mapping[a.child]].clone(),head:Some((i.mapping[a.head],chosen[i.mapping[a.head]].clone())),relation:a.relation.clone()});}
  }
  if ds.iter().any(BTreeSet::is_empty){return Ok(())}
  let ds=ds.into_iter().map(|x|x.into_iter().collect()).collect::<Vec<Vec<_>>>();
  parents(d,p,path,owners,&ds,&mut vec![],out,m)
 }
 let mut out=BTreeMap::new();lexical(d,p,path,owners,&mut vec![],&mut out,m)?;Ok(out)
}
fn entry_counts(path_receipt:&Value)->Res<Counts>{
 let field=|k:&str|->Res<usize>{Ok(path_receipt[k].as_u64().ok_or("missing path work receipt")?.try_into()?)};
 Ok(Counts{states:field("search_states")?,proof_refs:field("proof_references_charged")?,structural_work:if path_receipt.get("structural_work").is_some(){field("structural_work")?}else{0},..Counts::default()})
}
fn refusal(status:&str,reason:&str,p:&Counts,c:&Counts)->Value{
 json!({"schema":"idea-a13b-owner-closure-v1","status":status,"reason":reason,"producer_counts":p,"independent_counts":c,
 "placement_closure_verified":false,"complete_candidate_set_verified":false,"candidates":[],"path_receipts":[],
 "syntax_candidate_admitted":false,"new_catalog_admitted":false,"human_parse_attested":false,"human_semantics_acquired":false,"world_commitment":false,"scope_verified":false,"classic_weights":false})
}
/// Only called with the exact two runtime path receipts and independently
/// replayed full directory relevance selection. No caller-supplied list.
pub(super) fn close_selected(base:&FragmentCatalog,context:&ContextDirectory,paths:&[PathAlternative],
 selection_receipt:&RelevanceReceipt,producer_selection:&[Vec<String>],checker_selection:&[Vec<String>],producer_path_receipt:&Value,checker_path_receipt:&Value)->Res<Value>{
 let limits=ComposeLimits::default();
 close_with_limits(base,context,paths,selection_receipt,producer_selection,checker_selection,producer_path_receipt,checker_path_receipt,&limits)
}
/// Distinct measurement-only route. It reuses the exact historical closure
/// algorithm, charging exactly the same states/work/proofs in the same order.
pub(super) fn close_selected_measured(base:&FragmentCatalog,context:&ContextDirectory,paths:&[PathAlternative],
 selection_receipt:&RelevanceReceipt,producer_selection:&[Vec<String>],checker_selection:&[Vec<String>],producer_path_receipt:&Value,checker_path_receipt:&Value)->Res<Value>{
 close_measured_with_limits(base,context,paths,selection_receipt,producer_selection,checker_selection,producer_path_receipt,checker_path_receipt,&ComposeLimits::default())
}
pub(super) fn close_selected_indexed(base:&FragmentCatalog,context:&ContextDirectory,paths:&[PathAlternative],
 selection_receipt:&RelevanceReceipt,producer_selection:&[Vec<String>],checker_selection:&[Vec<String>],producer_path_receipt:&Value,checker_path_receipt:&Value)->Res<Value>{
 close_profiled_with_limits(base,context,paths,selection_receipt,producer_selection,checker_selection,producer_path_receipt,checker_path_receipt,&ComposeLimits::default(),true)
}
fn close_measured_with_limits(base:&FragmentCatalog,context:&ContextDirectory,paths:&[PathAlternative],
 selection_receipt:&RelevanceReceipt,producer_selection:&[Vec<String>],checker_selection:&[Vec<String>],producer_path_receipt:&Value,checker_path_receipt:&Value,limits:&ComposeLimits)->Res<Value>{
 close_profiled_with_limits(base,context,paths,selection_receipt,producer_selection,checker_selection,producer_path_receipt,checker_path_receipt,limits,false)
}
fn close_profiled_with_limits(base:&FragmentCatalog,context:&ContextDirectory,paths:&[PathAlternative],
 selection_receipt:&RelevanceReceipt,producer_selection:&[Vec<String>],checker_selection:&[Vec<String>],producer_path_receipt:&Value,checker_path_receipt:&Value,limits:&ComposeLimits,indexed:bool)->Res<Value>{
 let mut v=close_with_limits_mode(base,context,paths,selection_receipt,producer_selection,checker_selection,producer_path_receipt,checker_path_receipt,limits,true,indexed)?;
 for k in ["producer_counts","independent_counts"]{
  let c=&v[k];let s:serde_json::Value=c["stage_counts"].clone();
  let total=["path_inventory_states","placement_option_trials","domain_commitment_trials","producer_parent_search_entries","producer_parent_option_trials","producer_full_matcher_trials","checker_lexical_search_entries","checker_parent_search_entries"]
   .iter().try_fold(0u64,|acc,k|acc.checked_add(s[*k].as_u64()?)).ok_or("measured state accounting missing")?;
  if c["states"]!=total||total>limits.max_states as u64{return Err("measured state accounting disagreement".into())}
 }
 v["schema"]=json!(if indexed{"idea-a13c-owner-closure-indexed-v1"}else{"idea-a13c-owner-closure-measure-v1"});v["aggregate_state_cap"]=json!(limits.max_states);
 v["measured_state_accounting_verified"]=json!(true);v["search_algorithm_changed"]=json!(indexed);
 if indexed{v["exact_necessary_filter_only"]=json!(true);v["complete_complement_verified"]=v["placement_closure_verified"].clone();
  let c=&v["producer_counts"];let sc=&c["complement_counts"];let actual=c["stage_counts"]["producer_full_matcher_trials"].as_u64().ok_or("missing actual matcher count")?;
  let selected=sc["selected_obligations"].as_u64().ok_or("missing indexed selected count")?;
  if actual>selected||(v["placement_closure_verified"]==true&&actual!=selected){return Err("indexed selected versus full matcher accounting mismatch".into())}
 }
 if serde_json::to_vec(&v)?.len()>MAX_RECEIPT_BYTES-100{
  v["status"]=json!("abstain_resource_limit");v["reason"]=json!("closure_receipt_byte_limit");
  v["placement_closure_verified"]=json!(false);v["complete_candidate_set_verified"]=json!(false);if indexed{v["complete_complement_verified"]=json!(false);}
  v["candidates"]=json!([]);v["path_receipts"]=json!([]);if let Some(obj)=v.as_object_mut(){obj.remove("candidate_count");obj.remove("candidate_set_sha256");}
 }
 Ok(v)
}
fn close_with_limits(base:&FragmentCatalog,context:&ContextDirectory,paths:&[PathAlternative],
 selection_receipt:&RelevanceReceipt,producer_selection:&[Vec<String>],checker_selection:&[Vec<String>],producer_path_receipt:&Value,checker_path_receipt:&Value,limits:&ComposeLimits)->Res<Value>{
 close_with_limits_mode(base,context,paths,selection_receipt,producer_selection,checker_selection,producer_path_receipt,checker_path_receipt,limits,false,false)
}
fn close_with_limits_mode(base:&FragmentCatalog,context:&ContextDirectory,paths:&[PathAlternative],
 selection_receipt:&RelevanceReceipt,producer_selection:&[Vec<String>],checker_selection:&[Vec<String>],producer_path_receipt:&Value,checker_path_receipt:&Value,limits:&ComposeLimits,measured:bool,indexed:bool)->Res<Value>{
 if producer_path_receipt["complete"]!=true||checker_path_receipt["complete"]!=true||
    producer_path_receipt["paths"]!=serde_json::to_value(paths)?||checker_path_receipt["paths"]!=serde_json::to_value(paths)?{
  return Err("A13b closure requires complete exact independently agreed physical paths".into())
 }
 let d=Directory{base,context};
 let init=|r:&Value|->Res<Counts>{let mut c=entry_counts(r)?;if measured{c.stage_counts=Some(StageCounts{path_inventory_states:c.states,..StageCounts::default()});}Ok(c)};
 let mut producer=Meter::start(limits.clone(),init(producer_path_receipt)?).map_err(|e|format!("A13b {e}"))?;
 let mut checker=Meter::start(limits.clone(),init(checker_path_receipt)?).map_err(|e|format!("A13b {e}"))?;
 if indexed{producer.counts.complement_counts=Some(ComplementCounts::default());}
 if paths.is_empty()||paths.iter().any(|p|p.unresolved||p.components.is_empty()){return Ok(refusal("abstain_unresolved_input_paths","no_complete_known_path_inventory",&producer.counts,&checker.counts))}
 if paths.len()!=producer_selection.len()||producer_selection!=checker_selection{return Err("A13b full independent selected-ID inventories disagree".into())}
 // Both materialized lists must also be exactly the independently replayed
 // count/digest commitments, not merely equal to one another. A joint
 // omitted or reordered body cannot silently become the search universe.
 if selection_receipt.has_unresolved||selection_receipt.syntax_candidate_admitted||selection_receipt.paths.len()!=paths.len()||
    selection_receipt.body_count!=base.entries.len().checked_add(context.entries.len()).ok_or("A13b body count overflow")?{
  return Err("A13b invalid verified selection receipt envelope".into())
 }
 let mut union=BTreeSet::<&String>::new();
 for ((path,ids),r) in paths.iter().zip(producer_selection).zip(&selection_receipt.paths){
  if r.path_id!=path.path_id||r.unresolved||r.selected_count!=ids.len()||r.selected_sha256!=sha(ids)?||
     r.selected_count.checked_add(r.omitted_count)!=Some(selection_receipt.body_count)||ids.windows(2).any(|p|p[0]>=p[1]){
   return Err("A13b selected list differs from verified path commitment".into())
  }
  union.extend(ids.iter());
 }
 if selection_receipt.union_count!=union.len()||selection_receipt.union_sha256!=sha(&union.iter().copied().collect::<Vec<_>>())?{
  return Err("A13b selected union differs from verified commitment".into())
 }
 if paths.len()>limits.max_candidates||paths.iter().any(|p|p.components.len()>limits.max_tokens||p.components.iter().any(|x|x.is_empty()||x.len()>limits.max_classes_per_span))||union.len()>50_000{return Ok(refusal("abstain_resource_limit","input_or_union_limit",&producer.counts,&checker.counts))}
 let run=(||->Result<(Vec<Value>,BTreeMap<String,Candidate>),String>{
  let mut out=BTreeMap::new();let mut summary=Vec::new();
  for (path,ids) in paths.iter().zip(producer_selection){
   need(ids.windows(2).all(|p|p[0]<p[1]),"noncanonical selection list")?;
   let owners=owner_positions(path)?;
   let a=placements_producer(&d,ids,path,&mut producer)?;
   let b=placements_checker(&d,ids,path,&mut checker)?;
   need(a==b,"independent complete placement inventories disagree")?;
   let mut filter=if indexed{Some(IndexedPath::new(&d,&a,&b,path.components.len(),&mut producer)?)}else{None};
   let prod=produce_trees(&d,&a,path,&owners,&mut producer,&mut filter)?;
   let verify=check_trees(&d,&b,path,&owners,&mut checker)?;
   need(prod==verify,"independent candidate/proof sets disagree")?;
   let mut path_summary=json!({"path_id":path.path_id,"selected_body_count":ids.len(),"selected_ids_sha256":sha(ids).map_err(|e|format!("invalid:{e}"))?,
     "compatible_class_mapping_count":a.len(),"placement_inventory_sha256":sha(&a).map_err(|e|format!("invalid:{e}"))?,
     "complete_candidate_count":prod.len(),"candidate_proof_set_sha256":sha(&prod).map_err(|e|format!("invalid:{e}"))?,
     "every_candidate_has_reusable_cover_and_admitted_classes":!prod.is_empty()&&prod.values().all(|c|c.reusable_cover&&c.lexical_admitted),
     "has_virtual":path.choices.iter().any(|p|p.alignment=="virtual_replace_whole")});
   if let Some(f)=filter{
    need(f.selected.checked_add(f.omitted)==f.trees.checked_mul(a.len()),"complete complement pair accounting mismatch")?;
    path_summary["complete_necessary_complement_chain_sha256"]=json!(f.chain);path_summary["complete_rooted_tree_count"]=json!(f.trees);
    path_summary["complete_selected_obligation_pairs"]=json!(f.selected);path_summary["complete_omitted_obligation_pairs"]=json!(f.omitted);
   }
   summary.push(path_summary);
   for (_,c) in prod{need(out.insert(c.candidate_id.clone(),c).is_none(),"candidate identity across paths")?;}
  }
  Ok((summary,out))
 })();
 let (summary,candidates)=match run{
  Ok(x)=>x,Err(reason) if reason.starts_with("resource:")=>return Ok(refusal("abstain_resource_limit",&reason,&producer.counts,&checker.counts)),
  Err(e)=>return Err(format!("A13b {e}").into())
 };
 let status=if candidates.is_empty(){"verified_complete_finite_empty_diagnostic_only"}else{"verified_complete_finite_owner_candidate_set_diagnostic_only"};
 let v=json!({"schema":"idea-a13b-owner-closure-v1","status":status,"producer_counts":producer.counts,"independent_counts":checker.counts,
 "placement_closure_verified":true,"complete_candidate_set_verified":true,"candidate_count":candidates.len(),"candidate_set_sha256":sha(&candidates)?,
 "candidates":candidates.into_values().collect::<Vec<_>>(),"path_receipts":summary,
 "syntax_candidate_admitted":false,"new_catalog_admitted":false,"human_parse_attested":false,"human_semantics_acquired":false,"world_commitment":false,"scope_verified":false,"classic_weights":false});
 if serde_json::to_vec(&v)?.len()>MAX_RECEIPT_BYTES-100{return Ok(refusal("abstain_resource_limit","closure_receipt_byte_limit",&producer.counts,&checker.counts))}
 Ok(v)
}

#[cfg(test)]
mod tests{
 use super::*;
 use super::super::a9r_catalog::{Edge,Vertex,OrderPair,OpenPort};
 use super::super::a9u_compose::{ComponentOwnership,ParentChoice};
 use super::super::a9v_owner_partition::{OwnerObservation,expected_wrapper_roles,canonical_partition};
 use super::super::a9w_relevance::{build_index,diagnose,diagnose_selected};
 use super::super::a9w_relevance_verify::{verify_relevance,verify_relevance_selected};

 fn h(n:usize)->String{format!("{n:064x}")}
 fn ctx(i:usize)->Context{Context::Wrapper{variant_id:"invented-repeat".into(),ordinal:i%2,arity:2,virtual_component:false}}
 fn class_at(i:usize)->ComponentClass{ComponentClass{class_id:format!("invented-{i}"),form:if i%2==0{"µ"}else{"β"}.into(),
  lemma:format!("l{}",i%2),lemma_sha256:h(500+i%2),upos:"X".into(),xpos:"X".into(),feats:BTreeMap::new(),
  member_ids:vec![h(1000+i)],admitted_member_ids:vec![h(1000+i)],admitted:true,span_index:i/2,context:ctx(i)}}
 fn repeated_path()->PathAlternative{
  let choices=(0..2).map(|p|{
   let start=p*5;ParentChoice{span_index:p,start,end:start+4,variant_id:Some("invented-repeat".into()),upstream_wrapper_ids:vec![],plain_variant_links:vec![],unresolved_reason:None,alignment:"exact_partition".into(),
    ownership:(0..2).map(|i|ComponentOwnership{ordinal:i,raw_start:Some(start+2*i),raw_end:Some(start+2*i+2),virtual_component:false}).collect()}
  }).collect();
  PathAlternative{path_id:"authored-repeated-owner-path".into(),choices,components:(0..4).map(|i|vec![class_at(i)]).collect(),unresolved:false,has_wrapper:true}
 }
 fn empty()->(FragmentCatalog,ContextDirectory){
  (FragmentCatalog{catalog_sha256:h(1),aggregate_sha256:h(2),receipt_sha256:h(3),entries:BTreeMap::new()},
   ContextDirectory{schema:"idea-a9w-context-directory-v1".into(),source_sha256:h(4),license_sha256:h(5),producer_inventory_sha256:h(6),independent_inventory_sha256:h(7),denominator_sha256:h(8),resource_contract_sha256:h(9),entries:BTreeMap::new()})
 }
 fn full_parents(tree:&Tree)->Vec<Option<usize>>{let mut p=vec![None;tree.class_ids.len()];for e in &tree.edges{p[e.child]=Some(e.head)}p}
 fn tree(path:&PathAlternative,root:usize,ps:&[Option<usize>])->Tree{Tree{path_id:path.path_id.clone(),span_indices:(0..4).collect(),class_ids:path.components.iter().map(|cs|cs[0].class_id.clone()).collect(),root,edges:ps.iter().enumerate().filter_map(|(child,x)|x.map(|head|TreeEdge{child,head,relation:"dep".into()})).collect()}}
 fn support(reusable:bool)->Support{Support{document_count:if reusable{2}else{1},witness_count:if reusable{2}else{1},slots:BTreeMap::new(),reusable}}
 /// Source fragment projection from fully authored tree and physical occurrence
 /// map. Crossed owners model an alternative source predicate with identical
 /// local context labels but a different same/different physical grouping.
 fn fragment(t:&Tree,map:&[usize],crossed:bool,nonce:usize,reusable:bool)->ContextEntry{
  let p=full_parents(t);let mut vertices=Vec::new();let mut edges=Vec::new();let mut obs=Vec::new();let mut incoming_contexts=Vec::new();let mut outbound_contexts=Vec::new();
  let observe=|r:OwnerRole,pos:usize|OwnerObservation{role:r,owner_id:if crossed{[0,1,1,0][pos]}else{pos/2}.to_string(),component_id:pos.to_string()};
  for (i,&pos) in map.iter().enumerate(){
   let s=shape(&class_at(pos));let c=ctx(pos);
   obs.push(observe(OwnerRole::Vertex{center:i,shape:s.clone(),context:c.clone()},pos));
   let (incoming,inc_context)=match p[pos]{
    None=>(Incoming::Root{relation:"root".into()},None),
    Some(head) if map.contains(&head)=>{
     let local=map.iter().position(|q|*q==head).unwrap();edges.push(Edge{child:i,head:local,relation:"dep".into()});
     (Incoming::Consumed{head_vertex:local,relation:"dep".into()},None)
    },
    Some(head)=>{
     let sh=shape(&class_at(head));let c=ctx(head);let before=pos<head;let adj=pos.abs_diff(head)==1;
     obs.push(observe(OwnerRole::Incoming{center:i,relation:"dep".into(),endpoint_shape:sh.clone(),child_before_head:before,adjacent:adj,context:c.clone()},head));
     (Incoming::Open{relation:"dep".into(),endpoint_shape:sh,child_before_head:before,adjacent:adj},Some(c))
    }
   };
   incoming_contexts.push(inc_context);
   let mut outbound=Vec::new();let mut out_ctx=Vec::new();
   for (child,h) in p.iter().enumerate(){if *h!=Some(pos)||map.contains(&child){continue}
    let sh=shape(&class_at(child));let c=ctx(child);let before=child<pos;let adj=child.abs_diff(pos)==1;
    obs.push(observe(OwnerRole::Outbound{center:i,relation:"dep".into(),endpoint_shape:sh.clone(),child_before_head:before,adjacent:adj,context:c.clone()},child));
    outbound.push(OpenPort{state:"open".into(),relation:"dep".into(),endpoint_shape:sh,child_before_head:before,adjacent:adj});out_ctx.push(c);
   }
   outbound_contexts.push(out_ctx);
   vertices.push(Vertex{vertex:i,shape:s,lexical:Lexical::Literal{lemma_sha256:class_at(pos).lemma_sha256},protected:false,incoming,
    outbound_state:if outbound.is_empty(){"closed_complete_basic_star"}else{"open"}.into(),outbound_open:outbound});
  }
  let order_pairs=(0..map.len()).flat_map(|i|((i+1)..map.len()).map(move|j|OrderPair{before:i,after:j,adjacent:map[j]==map[i]+1})).collect();
  let body=FragmentBody{kind:"authored".into(),vertices,edges,order_pairs,abstraction:"literal".into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true};
  let support=support(reusable);let witness_sha256=(0..support.witness_count).map(|i|h(20_000+nonce*2+i)).collect::<Vec<_>>();
  let star=StarEntry{body:body.clone(),contexts:map.iter().map(|i|ctx(*i)).collect(),incoming_contexts:incoming_contexts.clone(),outbound_contexts:outbound_contexts.clone(),support:support.clone(),witness_sha256:vec![]};
  let partition=canonical_partition(&expected_wrapper_roles(&star).unwrap(),&obs).unwrap();
  ContextEntry{body,contexts:star.contexts,incoming_contexts,outbound_contexts,owner_partition:partition,support,witness_sha256}
 }
 fn insert(dir:&mut ContextDirectory,e:ContextEntry)->String{
  let id=sha(&json!({"body":e.body,"contexts":e.contexts,"incoming_contexts":e.incoming_contexts,"outbound_contexts":e.outbound_contexts,"owner_partition":e.owner_partition})).unwrap();
  assert!(dir.entries.insert(id.clone(),e).is_none());id
 }
 fn receipt(paths:&[PathAlternative])->Value{json!({"complete":true,"paths":paths,"search_states":0,"proof_references_charged":0,"structural_work":0})}
 fn closure(base:&FragmentCatalog,dir:&ContextDirectory,paths:&[PathAlternative],limits:&ComposeLimits)->Value{
  let idx=build_index(base,dir).unwrap();let (r,a)=diagnose_selected(base,dir,&idx,paths).unwrap();
  assert_eq!(r,diagnose(base,dir,&idx,paths).unwrap());
  let (v,b)=verify_relevance_selected(base,dir,&idx,paths,&r).unwrap();assert_eq!(v,verify_relevance(base,dir,&idx,paths,&r).unwrap());
  assert_eq!(a,b);let f=receipt(paths);close_with_limits(base,dir,paths,&r,&a,&b,&f,&f,limits).unwrap()
 }
 /// Independent fixture generator: enumerate every candidate root and every
 /// parent tuple for the other three nodes, rejecting cyclic chains.
 fn all_trees(path:&PathAlternative)->Vec<Tree>{
  let mut out=Vec::new();
  for root in 0..4{for packed in 0..64usize{
   let mut z=packed;let mut p=vec![None;4];
   for i in 0..4{if i!=root{p[i]=Some(z%4);z/=4;}}
   if (0..4).all(|i|{
    let mut at=i;let mut seen=BTreeSet::new();
    while at!=root{if !seen.insert(at){return false}at=p[at].unwrap();}
    true
   }){out.push(tree(path,root,&p))}
  }}
  assert_eq!(out.len(),64);out
 }
 /// Separate finite oracle: Prüfer sequence constructs every undirected
 /// labeled tree, then BFS roots it at each of four vertices. It neither
 /// follows candidate parent choices nor uses the fragment matcher.
 fn pruefer_oracle(path:&PathAlternative)->BTreeSet<Tree>{
  let mut out=BTreeSet::new();
  for a in 0..4{for b in 0..4{
   let seq=[a,b];let mut deg=[1;4];for x in seq{deg[x]+=1}
   let mut graph=[Vec::<usize>::new(),vec![],vec![],vec![]];
   for x in seq{let leaf=(0..4).find(|j|deg[*j]==1).unwrap();graph[leaf].push(x);graph[x].push(leaf);deg[leaf]-=1;deg[x]-=1;}
   let left=(0..4).filter(|i|deg[*i]==1).collect::<Vec<_>>();graph[left[0]].push(left[1]);graph[left[1]].push(left[0]);
   for root in 0..4{let mut parents=vec![None;4];let mut pending=vec![root];let mut seen=BTreeSet::from([root]);while let Some(v)=pending.pop(){for &child in &graph[v]{if seen.insert(child){parents[child]=Some(v);pending.push(child)}}}out.insert(tree(path,root,&parents));}
  }}
  assert_eq!(out.len(),64);out
 }
 #[test]
 fn a13b_all_64_rooted_trees_exact_against_independent_pruefer_oracle(){
  let (base,mut dir)=empty();let path=repeated_path();let trees=all_trees(&path);
  for (i,t) in trees.iter().enumerate(){insert(&mut dir,fragment(t,&[0,1,2,3],false,i,true));}
  let wrong=insert(&mut dir,fragment(&trees[0],&[0,1,2,3],true,100,false));
  let got=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());
  assert_eq!(got["placement_closure_verified"],true,"{got}");assert_eq!(got["candidate_count"],64);assert_eq!(got["syntax_candidate_admitted"],false);
  let candidates:Vec<Candidate>=serde_json::from_value(got["candidates"].clone()).unwrap();
  let actual=candidates.iter().map(|x|x.tree.clone()).collect::<BTreeSet<_>>();
  assert_eq!(actual,pruefer_oracle(&path));
  assert!(candidates.iter().all(|c|c.reusable_cover&&c.lexical_admitted&&c.instances.len()==1&&!c.instances.iter().any(|i|i.fragment_id==wrong)));
  assert_eq!(got["path_receipts"][0]["compatible_class_mapping_count"],65);
 }
 #[test]
 fn a13b_owner_relation_mismatch_and_open_ports_never_create_edges(){
  let (base,mut dir)=empty();let path=repeated_path();
  let t=tree(&path,0,&[None,Some(0),Some(3),Some(0)]);
  let good=insert(&mut dir,fragment(&t,&[0],false,1,true));
  let wrong=insert(&mut dir,fragment(&t,&[0],true,2,false));
  let empty=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());
  assert_eq!(empty["candidate_count"],0);assert_eq!(empty["placement_closure_verified"],true);
  // Add complete internal edge/root evidence and distinct external star
  // witnesses. Wrong physical identity remains in relevance/placement
  // denominator but must not be in any compatible proof list.
  insert(&mut dir,fragment(&t,&[0,1],false,3,true));
  insert(&mut dir,fragment(&t,&[0,3],false,4,true));
  insert(&mut dir,fragment(&t,&[2,3],false,5,true));
  let got=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());
  assert_eq!(got["candidate_count"],1,"{got}");
  let c:Candidate=serde_json::from_value(got["candidates"][0].clone()).unwrap();
  assert_eq!(c.tree,t);assert!(c.instances.iter().any(|i|i.fragment_id==good));assert!(!c.instances.iter().any(|i|i.fragment_id==wrong));
  assert!(c.proof_instances.iter().any(|i|i.fragment_id==good));
  let (base,mut cross)=self::empty();insert(&mut cross,fragment(&t,&[0,1,2,3],true,6,true));
  let no=closure(&base,&cross,&[path],&ComposeLimits::default());
  assert_eq!(no["candidate_count"],0);assert_eq!(no["placement_closure_verified"],true);
 }
 #[test]
 fn a13b_weak_source_body_preserved_without_admission_and_caps_atomic(){
  let (base,mut dir)=empty();let path=repeated_path();let t=tree(&path,0,&[None,Some(0),Some(3),Some(0)]);
  let weak=insert(&mut dir,fragment(&t,&[0,1,2,3],false,1,false));
  let got=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());
  assert_eq!(got["candidate_count"],1);let c:Candidate=serde_json::from_value(got["candidates"][0].clone()).unwrap();
  assert_eq!(c.instances[0].fragment_id,weak);assert!(!c.reusable_cover&&c.proof_instances.is_empty());
  for lim in [ComposeLimits{max_states:2,..ComposeLimits::default()},ComposeLimits{max_proof_edges:1,..ComposeLimits::default()}]{
   let r=closure(&base,&dir,&[path.clone()],&lim);assert_eq!(r["status"],"abstain_resource_limit","{r}");
   assert_eq!(r["placement_closure_verified"],false);assert_eq!(r["candidates"],json!([]));assert_eq!(r["path_receipts"],json!([]));
  }
  let ix=build_index(&base,&dir).unwrap();let (selection,selected)=diagnose_selected(&base,&dir,&ix,&[path.clone()]).unwrap();let p=receipt(&[path.clone()]);
  assert!(close_selected(&base,&dir,&[path.clone()],&selection,&selected,&[vec![]],&p,&p).is_err());
  assert!(close_selected(&base,&dir,&[path.clone()],&selection,&[vec![]],&[vec![]],&p,&p).is_err(),"joint omission must not match sealed selected-list commitment");
  let mut wrong_union=selection.clone();wrong_union.union_sha256=h(999);
  assert!(close_selected(&base,&dir,&[path.clone()],&wrong_union,&selected,&selected,&p,&p).is_err());
  let mut late=p.clone();late["search_states"]=json!(ComposeLimits::default().max_states);
  let refused=close_selected(&base,&dir,&[path.clone()],&selection,&selected,&selected,&late,&p).unwrap();assert_eq!(refused["status"],"abstain_resource_limit");
  let mut bad=p.clone();bad["paths"]=json!([]);assert!(close_selected(&base,&dir,&[path],&selection,&selected,&selected,&p,&bad).is_err());
 }
 #[test]
 fn a13b_producer_placement_option_trials_consume_old_state_budget(){
  let (base,mut dir)=empty();let path=repeated_path();let t=tree(&path,0,&[None,Some(0),Some(3),Some(0)]);
  let id=insert(&mut dir,fragment(&t,&[0],false,1,true));
  let limits=ComposeLimits{max_states:1,..ComposeLimits::default()};
  let mut m=Meter::start(limits.clone(),Counts::default()).unwrap();let d=Directory{base:&base,context:&dir};
  let error=placements_producer(&d,&[id],&path,&mut m).unwrap_err();
  assert_eq!(error,"resource:search_state_limit");assert_eq!(m.counts.instances,1,"first mapping accepted before second option trial exceeded cap");assert_eq!(m.counts.states,1);
  let r=closure(&base,&dir,&[path],&limits);assert_eq!(r["status"],"abstain_resource_limit");
  assert_eq!(r["reason"],"resource:search_state_limit");assert_eq!(r["producer_counts"]["instances"],1);assert_eq!(r["producer_counts"]["states"],1);
  assert_eq!(r["independent_counts"]["instances"],0);assert_eq!(r["candidates"],json!([]));assert_eq!(r["path_receipts"],json!([]));
 }
 #[test]
 fn a13b_mixed_plain_and_contextual_compatible_proof_inventory(){
  use super::super::a9r_catalog::{CatalogEntry,fragment_body_sha};
  let (mut base,mut dir)=empty();let mut path=repeated_path();
  path.choices.truncate(1);
  for i in 2..4{
   let si=i-1;let start=5+(i-2)*2;
   path.choices.push(ParentChoice{span_index:si,start,end:start+1,variant_id:None,upstream_wrapper_ids:vec![],plain_variant_links:vec![],unresolved_reason:None,alignment:"plain".into(),
    ownership:vec![ComponentOwnership{ordinal:0,raw_start:Some(start),raw_end:Some(start+1),virtual_component:false}]});
   let c=&mut path.components[i][0];c.context=Context::Plain;c.span_index=si;c.lemma_sha256=h(500+i);c.lemma=format!("plain-{i}");c.form=format!("{i}");
  }
  let t=tree(&path,3,&[Some(1),Some(2),Some(3),None]);
  let mut mixed=fragment(&t,&[0,1,2,3],false,1,true);
  for i in 2..4{mixed.contexts[i]=Context::Plain;mixed.body.vertices[i].lexical=Lexical::Literal{lemma_sha256:path.components[i][0].lemma_sha256.clone()};}
  let st=StarEntry{body:mixed.body.clone(),contexts:mixed.contexts.clone(),incoming_contexts:mixed.incoming_contexts.clone(),outbound_contexts:mixed.outbound_contexts.clone(),support:mixed.support.clone(),witness_sha256:vec![]};
  let roles=expected_wrapper_roles(&st).unwrap();
  let observations=roles.iter().enumerate().map(|(i,r)|OwnerObservation{role:r.clone(),owner_id:"first".into(),component_id:i.to_string()}).collect::<Vec<_>>();
  mixed.owner_partition=canonical_partition(&roles,&observations).unwrap();
  let contextual_id=insert(&mut dir,mixed);
  let body=FragmentBody{kind:"authored-root".into(),vertices:vec![Vertex{vertex:0,shape:shape(&path.components[3][0]),lexical:Lexical::Literal{lemma_sha256:path.components[3][0].lemma_sha256.clone()},protected:false,incoming:Incoming::Root{relation:"root".into()},outbound_open:vec![OpenPort{state:"open".into(),relation:"dep".into(),endpoint_shape:shape(&path.components[2][0]),child_before_head:true,adjacent:true}],outbound_state:"open".into()}],
   edges:vec![],order_pairs:vec![],abstraction:"literal".into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true};
  let plain_id=fragment_body_sha(&body).unwrap();base.entries.insert(plain_id.clone(),CatalogEntry{body,support:support(true),witness_sha256:vec![h(30_000),h(30_001)]});
  let got=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());let indexed=indexed_closure(&base,&dir,&[path],&ComposeLimits::default());exact_candidates(&got,&indexed);assert_eq!(got["candidate_count"],1,"{got}");
  let c:Candidate=serde_json::from_value(got["candidates"][0].clone()).unwrap();assert_eq!(c.tree,t);
  assert_eq!(c.instances.iter().map(|i|i.fragment_id.clone()).collect::<BTreeSet<_>>(),BTreeSet::from([plain_id,contextual_id]));
  assert_eq!(c.instances,c.proof_instances);assert!(c.reusable_cover);assert_eq!(got["syntax_candidate_admitted"],false);
 }

 fn indexed_closure(base:&FragmentCatalog,dir:&ContextDirectory,paths:&[PathAlternative],limits:&ComposeLimits)->Value{
  let idx=build_index(base,dir).unwrap();let (r,a)=diagnose_selected(base,dir,&idx,paths).unwrap();
  let (_,b)=verify_relevance_selected(base,dir,&idx,paths,&r).unwrap();let f=receipt(paths);
  close_profiled_with_limits(base,dir,paths,&r,&a,&b,&f,&f,limits,true).unwrap()
 }
 fn exact_candidates(old:&Value,indexed:&Value){
  for k in ["status","placement_closure_verified","complete_candidate_set_verified","candidate_count","candidate_set_sha256","candidates","syntax_candidate_admitted","world_commitment"]{assert_eq!(old[k],indexed[k],"candidate/proof mismatch {k}")}
  assert_eq!(indexed["complete_complement_verified"],true);assert_eq!(indexed["measured_state_accounting_verified"],true);
  assert_eq!(old["path_receipts"].as_array().unwrap().len(),indexed["path_receipts"].as_array().unwrap().len());
  for (a,b) in old["path_receipts"].as_array().unwrap().iter().zip(indexed["path_receipts"].as_array().unwrap()){
   let mut b=b.clone();let obj=b.as_object_mut().unwrap();assert_eq!(obj.remove("complete_necessary_complement_chain_sha256").unwrap().as_str().unwrap().len(),64);let trees=obj.remove("complete_rooted_tree_count").unwrap().as_u64().unwrap();let yes=obj.remove("complete_selected_obligation_pairs").unwrap().as_u64().unwrap();let no=obj.remove("complete_omitted_obligation_pairs").unwrap().as_u64().unwrap();assert_eq!(yes+no,trees*a["compatible_class_mapping_count"].as_u64().unwrap());assert_eq!(a,&b);
  }
  assert_eq!(old["independent_counts"],{let mut b=indexed["independent_counts"].clone();b.as_object_mut().unwrap().remove("stage_counts");b});
  let c=&indexed["producer_counts"];let sc=&c["complement_counts"];assert_eq!(c["stage_counts"]["producer_full_matcher_trials"],sc["selected_obligations"]);
  assert!(c["states"].as_u64().unwrap()<=65536&&c["structural_work"].as_u64().unwrap()<=8_000_000);
 }
 #[test]
 fn a13c_indexed_exact_full_tree_proof_sets_and_weak_owner_alternatives(){
  let (base,mut dir)=empty();let path=repeated_path();let trees=all_trees(&path);
  for (i,t) in trees.iter().enumerate(){insert(&mut dir,fragment(t,&[0,1,2,3],false,i,true));}
  insert(&mut dir,fragment(&trees[0],&[0,1,2,3],true,100,false));
  let weak=insert(&mut dir,fragment(&trees[0],&[0],false,101,false));
  let old=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());let idx=indexed_closure(&base,&dir,&[path.clone()],&ComposeLimits::default());
  exact_candidates(&old,&idx);assert_eq!(idx["candidate_count"],64);
  let candidates:Vec<Candidate>=serde_json::from_value(idx["candidates"].clone()).unwrap();assert_eq!(candidates.iter().map(|c|c.tree.clone()).collect::<BTreeSet<_>>(),pruefer_oracle(&path));
  assert!(candidates.iter().any(|c|c.instances.iter().any(|i|i.fragment_id==weak)));assert!(!candidates.iter().any(|c|c.proof_instances.iter().any(|i|i.fragment_id==weak)));
  let c=&idx["producer_counts"];let cc=&c["complement_counts"];assert!(cc["omitted_obligations"].as_u64().unwrap()>0&&cc["index_work"].as_u64().unwrap()>0&&cc["independent_scan_work"].as_u64().unwrap()>0);
  let legacy=measured_closure(&base,&dir,&[path],&ComposeLimits::default());assert!(c["stage_counts"]["producer_full_matcher_trials"].as_u64().unwrap()<legacy["producer_counts"]["stage_counts"]["producer_full_matcher_trials"].as_u64().unwrap());
  assert_eq!(strip_measurement(legacy),old);
 }
 #[test]
 fn a13c_indexed_open_ports_cannot_make_edges_or_hide_weak_candidates(){
  let (base,mut dir)=empty();let path=repeated_path();let t=tree(&path,0,&[None,Some(0),Some(3),Some(0)]);
  insert(&mut dir,fragment(&t,&[0],false,1,true));insert(&mut dir,fragment(&t,&[0],true,2,false));
  let old=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());let idx=indexed_closure(&base,&dir,&[path.clone()],&ComposeLimits::default());exact_candidates(&old,&idx);assert_eq!(idx["candidate_count"],0);
  insert(&mut dir,fragment(&t,&[0,1],false,3,true));insert(&mut dir,fragment(&t,&[0,3],false,4,true));insert(&mut dir,fragment(&t,&[2,3],false,5,false));
  let old=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());let idx=indexed_closure(&base,&dir,&[path.clone()],&ComposeLimits::default());exact_candidates(&old,&idx);assert_eq!(idx["candidate_count"],1);
  for limits in [ComposeLimits{max_states:2,..ComposeLimits::default()},ComposeLimits{max_proof_edges:1,..ComposeLimits::default()}]{let r=indexed_closure(&base,&dir,&[path.clone()],&limits);assert_eq!(r["status"],"abstain_resource_limit");assert_eq!(r["complete_complement_verified"],false);assert_eq!(r["candidates"],json!([]));assert_eq!(r["path_receipts"],json!([]));}
 }
 #[test]
 fn a13c_indexed_preserves_distinct_unadmitted_lexical_class(){
  let (base,mut dir)=empty();let mut path=repeated_path();let t=tree(&path,0,&[None,Some(0),Some(3),Some(0)]);
  insert(&mut dir,fragment(&t,&[0,1,2,3],false,1,true));
  let mut weak=path.components[0][0].clone();weak.class_id="invented-weak-class".into();weak.xpos="Y".into();weak.admitted=false;weak.member_ids=vec![h(9999)];weak.admitted_member_ids.clear();path.components[0].push(weak);
  let mut other=fragment(&t,&[0,1,2,3],false,2,true);other.body.vertices[0].shape.xpos="Y".into();
  let star=StarEntry{body:other.body.clone(),contexts:other.contexts.clone(),incoming_contexts:other.incoming_contexts.clone(),outbound_contexts:other.outbound_contexts.clone(),support:other.support.clone(),witness_sha256:vec![]};
  let roles=expected_wrapper_roles(&star).unwrap();let obs=roles.iter().map(|r|{let v=match r{OwnerRole::Vertex{center,..}=>*center,_=>panic!("full map has no open roles")};OwnerObservation{role:r.clone(),owner_id:(v/2).to_string(),component_id:v.to_string()}}).collect::<Vec<_>>();
  other.owner_partition=canonical_partition(&roles,&obs).unwrap();insert(&mut dir,other);
  let old=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());let idx=indexed_closure(&base,&dir,&[path],&ComposeLimits::default());exact_candidates(&old,&idx);assert_eq!(idx["candidate_count"],2);
  let cs:Vec<Candidate>=serde_json::from_value(idx["candidates"].clone()).unwrap();assert_eq!(cs.iter().filter(|c|c.lexical_admitted).count(),1);
  let c=cs.iter().find(|c|!c.lexical_admitted).unwrap();assert_eq!(c.tree.class_ids[0],"invented-weak-class");assert_eq!(c.class_evidence[0].member_ids,vec![h(9999)]);assert!(!c.reusable_cover);
 }
 #[test]
 fn a13c_indexed_direct_scan_charges_existing_meter_and_atomic_refuses(){
  let (base,mut dir)=empty();let path=repeated_path();let t=tree(&path,0,&[None,Some(0),Some(3),Some(0)]);
  let id=insert(&mut dir,fragment(&t,&[0,1,2,3],false,1,true));let d=Directory{base:&base,context:&dir};let limits=ComposeLimits::default();
  let mut m=Meter::start(limits,Counts{complement_counts:Some(ComplementCounts::default()),..Counts::default()}).unwrap();
  let a=placements_producer(&d,&[id.clone()],&path,&mut m).unwrap();let b=placements_checker(&d,&[id],&path,&mut m).unwrap();let mut f=IndexedPath::new(&d,&a,&b,path.components.len(),&mut m).unwrap();
  let before=m.counts.structural_work;assert!(!f.filter(&t,&mut m).unwrap().is_empty());let delta=m.counts.structural_work-before;
  assert!(m.counts.complement_counts.as_ref().unwrap().independent_scan_work>0&&delta>0);
  let chain=f.chain.clone();let trees=f.trees;m.counts.structural_work=MAX_WORK-delta+1;
  assert_eq!(f.filter(&t,&mut m).unwrap_err(),"resource:structural_work_limit");assert_eq!(f.chain,chain);assert_eq!(f.trees,trees);assert!(m.counts.structural_work<=MAX_WORK);
 }
 fn measured_closure(base:&FragmentCatalog,dir:&ContextDirectory,paths:&[PathAlternative],limits:&ComposeLimits)->Value{
  let idx=build_index(base,dir).unwrap();let (r,a)=diagnose_selected(base,dir,&idx,paths).unwrap();
  let (_,b)=verify_relevance_selected(base,dir,&idx,paths,&r).unwrap();let f=receipt(paths);
  close_measured_with_limits(base,dir,paths,&r,&a,&b,&f,&f,limits).unwrap()
 }
 fn strip_measurement(mut v:Value)->Value{
  v["schema"]=json!("idea-a13b-owner-closure-v1");
  let obj=v.as_object_mut().unwrap();obj.remove("aggregate_state_cap");obj.remove("measured_state_accounting_verified");obj.remove("search_algorithm_changed");
  for k in ["producer_counts","independent_counts"]{v[k].as_object_mut().unwrap().remove("stage_counts");}
  v
 }
 #[test]
 fn a13c_measured_legacy_full_tree_and_proof_receipt_exact(){
  let (base,mut dir)=empty();let path=repeated_path();let trees=all_trees(&path);
  for (i,t) in trees.iter().enumerate(){insert(&mut dir,fragment(t,&[0,1,2,3],false,i,true));}
  insert(&mut dir,fragment(&trees[0],&[0,1,2,3],true,100,false));
  let old=closure(&base,&dir,&[path.clone()],&ComposeLimits::default());
  let got=measured_closure(&base,&dir,&[path],&ComposeLimits::default());
  assert_eq!(got["candidate_count"],64);assert_eq!(got["measured_state_accounting_verified"],true);assert_eq!(got["search_algorithm_changed"],false);
  assert_eq!(got["aggregate_state_cap"],65536);
  assert!(got["producer_counts"]["stage_counts"]["placement_option_trials"].as_u64().unwrap()>0);
  assert!(got["producer_counts"]["stage_counts"]["producer_full_matcher_trials"].as_u64().unwrap()>0);
  assert!(got["independent_counts"]["stage_counts"]["checker_full_matcher_trials"].as_u64().unwrap()>0);
  assert_eq!(strip_measurement(got),old);
 }
 #[test]
 fn a13c_measured_atomic_refusal_and_path_carry_in_exact(){
  let (base,mut dir)=empty();let path=repeated_path();let t=tree(&path,0,&[None,Some(0),Some(3),Some(0)]);
  insert(&mut dir,fragment(&t,&[0],false,1,true));
  let lim=ComposeLimits{max_states:1,..ComposeLimits::default()};
  let old=closure(&base,&dir,&[path.clone()],&lim);let got=measured_closure(&base,&dir,&[path.clone()],&lim);
  assert_eq!(got["status"],"abstain_resource_limit");assert_eq!(got["producer_counts"]["states"],1);
  assert_eq!(got["producer_counts"]["stage_counts"]["placement_option_trials"],1);
  assert_eq!(got["producer_counts"]["stage_counts"]["producer_full_matcher_trials"],0);
  assert_eq!(got["candidates"],json!([]));assert_eq!(got["path_receipts"],json!([]));
  assert_eq!(strip_measurement(got),old);
  let ix=build_index(&base,&dir).unwrap();let (r,selected)=diagnose_selected(&base,&dir,&ix,&[path.clone()]).unwrap();let mut pr=receipt(&[path.clone()]);pr["search_states"]=json!(1);
  let got=close_measured_with_limits(&base,&dir,&[path],&r,&selected,&selected,&pr,&pr,&lim).unwrap();
  assert_eq!(got["status"],"abstain_resource_limit");assert_eq!(got["producer_counts"]["states"],1);
  assert_eq!(got["producer_counts"]["stage_counts"]["path_inventory_states"],1);assert_eq!(got["producer_counts"]["stage_counts"]["placement_option_trials"],0);
  assert_eq!(got["independent_counts"]["stage_counts"]["path_inventory_states"],1);
  assert_eq!(got["measured_state_accounting_verified"],true);assert_eq!(got["candidates"],json!([]));
 }

}
