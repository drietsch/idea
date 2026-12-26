//! Independent finite proof checker for A9r syntax composition. The producer
//! joins fragment instances. This checker instead enumerates possible incoming
//! parent/reading assignments, then evaluates all applicable fragment leaves
//! against each *complete* tree. Neither the producer's joins nor its pruning
//! or candidate count is trusted. The Store must first load the verified
//! current catalogue and replay the current raw lexical lattice; hashes here
//! bind those inputs but do not authenticate external corpus bytes.
use super::a9r_catalog::{FragmentCatalog,FragmentBody,Incoming,Lexical,Shape};
use super::a9r_lattice::A9rLattice;
use super::a9r_compose::ComposeResult;
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const MAX_INPUT_BYTES:usize=1024;
const MAX_CATALOG_ENTRIES:usize=50_000;
const MAX_SPANS:usize=256;
const CATALOGUE_EXAMINATION_LIMIT:usize=1_000_000;
// Additional independent work ceiling. Counts catalogue fitting attempts, leaf
// checks and candidate compatibility checks, rather than producer join states.
const CHECK_WORK_LIMIT:usize=8_000_000;

fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn canonical_sha<T:Serialize>(v:&T)->Result<String,String>{
 let j=serde_json::to_value(v).map_err(|e|e.to_string())?;
 Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(&j).map_err(|e|e.to_string())?)))
}
fn serialized_sha<T:Serialize>(v:&T)->Result<String,String>{
 Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(v).map_err(|e|e.to_string())?)))
}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn without_id(v:&Value,key:&str,prefix:&str)->Result<(),String>{
 let mut core=v.clone(); let id=core.as_object_mut().ok_or("receipt not an object")?.remove(key).ok_or("receipt ID absent")?;
 if id!=format!("{prefix}{}",canonical_sha(&core)?){return Err(format!("{key} does not bind canonical receipt"))} Ok(())
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Limits{max_tokens:usize,max_readings_per_span:usize,max_instances:usize,max_states:usize,max_candidates:usize,max_proof_edges:usize}
impl Limits{
 fn valid(&self)->bool{[self.max_tokens,self.max_readings_per_span,self.max_instances,self.max_states,self.max_candidates,self.max_proof_edges].into_iter().zip([16,8,4096,65536,128,4096]).all(|(v,max)|v>0&&v<=max)}
}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Edge{child:usize,head:usize,relation:String}
// Exact producer digest contract: serialization order is part of schema v1.
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Tree{span_indices:Vec<usize>,readings:Vec<String>,root:usize,edges:Vec<Edge>}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Leaf{fragment_id:String,mapping:Vec<usize>,reading_ids:Vec<String>}
#[derive(Debug,Clone,PartialEq,Eq,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Candidate{candidate_id:String,tree:Tree,instances:Vec<Leaf>,proof_instances:Vec<Leaf>,reusable_cover:bool,lexical_admitted:bool,protected:bool}
#[derive(Debug,Clone,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Claim{schema:String,status:String,complete_search:bool,catalog_sha256:String,lattice_receipt_id:String,source_sha256:String,limits:Limits,path_count:usize,catalog_entries_examined:usize,enumerated_instances:usize,search_states:usize,candidates:Vec<Candidate>,diagnostics:Vec<String>}

// The lexical receipt is validated by its registered producer in the Store.
// This independent projection checks raw byte incidence, digest and typed
// reading binding, and keeps weak readings as possible competitors.
#[derive(Clone,Debug)]
struct Reading{id:String,lemma_sha256:String,shape:Shape,admitted:bool}
#[derive(Clone,Debug)]
struct Span{start:usize,end:usize,orthographic:bool,reusable_wrapper:bool,weak_wrapper:bool,readings:Vec<Reading>}
fn u(v:&Value,k:&str)->Result<usize,String>{v[k].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or_else(||format!("invalid {k}"))}
fn s<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().ok_or_else(||format!("invalid {k}"))}
fn b(v:&Value,k:&str)->Result<bool,String>{v[k].as_bool().ok_or_else(||format!("invalid {k}"))}
fn skip_space(text:&str,start:usize)->Option<usize>{let tail=text.get(start..)?;Some(start+tail.char_indices().find(|(_,c)|!c.is_whitespace()).map(|(i,_)|i).unwrap_or(tail.len()))}
// Independent source-evidence binding checks for the actual registered
// catalogue (authored fixtures use in-memory, non-source observations). The
// live Store lexical replay still checks source membership/extraction and the
// morphology procedure itself; this stage checks the exact evidence envelope,
// source support threshold and raw reading fields independently.
fn qualified_documents(support:&Value)->Result<usize,String>{
 let ids=|key:&str|->Result<BTreeSet<String>,String>{let a=support[key].as_array().ok_or_else(||format!("missing {key}"))?;
  let out=a.iter().map(|v|v.as_str().filter(|x|hash_ok(x)).map(str::to_owned).ok_or_else(||format!("invalid {key} digest"))).collect::<Result<BTreeSet<_>,_>>()?;
  if out.len()!=a.len(){return Err(format!("duplicate {key} support"))}Ok(out)};
 let docs=ids("document_ids")?;let sentences=ids("sentence_ids")?;
 if docs.is_empty()||docs.len()>sentences.len()||sentences.len()>u(support,"occurrences")?{return Err("invalid exact lexical support cardinality".into())}Ok(docs.len())
}
fn same_reading(r:&Value,source:&Value)->bool{["lemma","upos","xpos","feats"].iter().all(|k|r[*k]==source[*k])}
fn check_reading_source(r:&Value,token:&Value,artifact:&str)->Result<(),String>{
 let e=&r["evidence"];if e["source_artifact_sha256"]!=artifact{return Err("lexical evidence artifact mismatch".into())}
 let prov=s(r,"provenance")?;
 match prov{
  "ewt_exact_observation"|"ewt_case_variant_observation"=>{
   let record=&e["source_record"];let docs=qualified_documents(&record["support"])?;let exact=prov=="ewt_exact_observation";
   let surface=s(r,"surface")?;let form=s(record,"form")?;
   if e["source_record_sha256"]!=canonical_sha(record)?||e["document_count"]!=docs||!same_reading(r,&record["reading"])||b(r,"admitted")?!=(docs>=2)||b(r,"source_attested_exact_form")?!=exact||
      (exact&&surface!=form)||(!exact&&(surface==form||surface.to_lowercase()!=form.to_lowercase()))||e["split"]!="train"||e["source"]!="UniversalDependencies/UD_English-EWT"||e["source_commit"]!="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c"{
    return Err("observed lexical receipt support/reading inconsistent".into())
   }
  },
  "derived_ewt_train_inflection_procedure"=>{
   let m=&token["morphology"];let receipt=&m["receipt"];let replay=&m["verification"];
   without_id(receipt,"receipt_id","morphq-receipt-")?;
   let cs=receipt["candidates"].as_array().ok_or("derived candidate inventory absent")?;
   if cs.len()!=1||receipt["candidate_count"]!=1||receipt["status"]!="derived_noun_plural_candidate_requires_attestation"||receipt["surface_sha256"]!=raw_sha(s(r,"surface")?)||
      receipt["source_attested_exact_form"]!=false||receipt["world_commitment"]!=false||receipt["human_semantics_acquired"]!=false||m["status"]!="replayed_morphology_attempt"||
      replay["receipt_id"]!=receipt["receipt_id"]||replay["status"]!="verified_exact_derived_morphology_receipt"||replay["deterministic_source_replay_verified"]!=true||replay["source_attested_exact_form"]!=false||
      e["morphology_receipt_id"]!=receipt["receipt_id"]||e["verified_exact_morphology_receipt"]!=true||b(r,"source_attested_exact_form")?||!b(r,"admitted")?{
    return Err("invalid derived morphology evidence binding".into())
   }
   let c=&cs[0];without_id(c,"candidate_id","morphq-")?;
   if c["source_artifact_sha256"]!=artifact||c["candidate_id"]!=e["morphology_candidate_id"]||e["morphology_candidate_sha256"]!=canonical_sha(c)?||!same_reading(r,&c["reading"])||
      c["span"]!=json!({"start_byte":0,"end_byte":s(r,"surface")?.len(),"surface":r["surface"]})||c["source_attested_exact_form"]!=false||c["exact_forward_inverse_replay_verified"]!=true{
    return Err("derived morphology candidate does not bind exact lexical reading".into())
   }
  },_=>return Err("unsupported actual lexical provenance".into()),
 }Ok(())
}
fn check_wrapper_source(w:&Value,artifact:&str)->Result<(),String>{
 let record=&w["source_record"];let docs=qualified_documents(&record["support"])?;
 let components=record["components"].as_array().ok_or("wrapper source components absent")?;
 let mapped=w["components"].as_array().ok_or("wrapper mapped components absent")?;
 if components.len()<2||mapped.len()!=components.len()||w["source_artifact_sha256"]!=artifact||w["source_record_sha256"]!=canonical_sha(record)?||w["support"]!=record["support"]||b(w,"reusable")?!=(docs>=2){return Err("wrapper source lineage/support mismatch".into())}
 let surface=s(w,"surface")?;let form=s(record,"form")?;
 if form.to_lowercase()!=surface.to_lowercase()||b(w,"source_attested_exact_form")?!=(form==surface){return Err("wrapper raw surface mismatch".into())}
 let joined=components.iter().map(|c|s(c,"form")).collect::<Result<Vec<_>,_>>()?.join("");let aligned=joined==surface;
 if b(w,"exact_component_alignment")?!=aligned||b(w,"admitted")?!=(docs>=2&&aligned){return Err("wrapper alignment/admission mismatch".into())}
 let mut at=u(w,"start")?;
 for (a,m) in components.iter().zip(mapped){let f=s(a,"form")?;
  let bounds=if aligned{let start=at;at+=f.len();json!({"start":start,"end":at,"surface":f})}else{Value::Null};
  if m["form"]!=a["form"]||m["reading"]!=a["reading"]||m["lemma_sha256"]!=raw_sha(s(&a["reading"],"lemma")?)||m["span"]!=bounds{return Err("wrapper component source span mismatch".into())}
 }
 if aligned&&at!=u(w,"end")?{return Err("wrapper component lengths differ from exact span".into())}Ok(())
}

fn independent_lattice(text:&str,lattice:&Value,production:bool)->Result<Vec<Span>,String>{
 without_id(lattice,"receipt_id","a9r-lattice-")?;
 if s(lattice,"text_sha256")?!=raw_sha(text){return Err("lexical receipt bound to different raw source".into())}
 let tokens=lattice["tokens"].as_array().ok_or("missing lexical span inventory")?;
 let mut seen=BTreeSet::new();let mut reading_ids=BTreeSet::new();let mut spans=Vec::new();
 if tokens.len()>MAX_SPANS{return Err("complete lexical lattice exceeds span limit".into())}
 let artifact=lattice["source_artifact_sha256"].as_str();
 if production&&!artifact.is_some_and(hash_ok){return Err("actual lexical source artifact fingerprint missing".into())}
 for t in tokens{
  let start=u(t,"start")?;let end=u(t,"end")?;let surface=s(t,"text")?;
  if start>=end||text.get(start..end)!=Some(surface)||surface.chars().any(char::is_whitespace)||!seen.insert((start,end)){
   return Err("invalid or duplicate exact lexical span".into())
  }
  let mut readings=Vec::new();
  for r in t["readings"].as_array().ok_or("missing lexical readings")?{
   without_id(r,"id","a9r-read-")?;
   let lemma=s(r,"lemma")?;let lemma_sha256=s(r,"lemma_sha256")?;
   if lemma.is_empty()||lemma_sha256!=raw_sha(lemma)||u(r,"start")?!=start||u(r,"end")?!=end||s(r,"surface")?!=surface{return Err("lexical reading is not bound to exact raw span/lemma".into())}
   let id=s(r,"id")?;if !reading_ids.insert(id.to_owned()){return Err("duplicate lexical reading receipt ID".into())}
   let shape=Shape{upos:s(r,"upos")?.to_owned(),xpos:s(r,"xpos")?.to_owned(),feats:serde_json::from_value(r["feats"].clone()).map_err(|e|e.to_string())?};
   if shape.upos.is_empty()||shape.xpos.is_empty(){return Err("empty typed lexical shape".into())}
   if production{check_reading_source(r,t,artifact.unwrap())?;}
   readings.push(Reading{id:id.into(),lemma_sha256:lemma_sha256.into(),shape,admitted:b(r,"admitted")?});
  }
  let mut reusable_wrapper=false;let mut weak_wrapper=false;let mut wrapper_ids=BTreeSet::new();
  for w in t["wrappers"].as_array().ok_or("missing wrapper alternatives")?{
   without_id(w,"id","a9r-wrapper-")?;
   if !wrapper_ids.insert(s(w,"id")?)||u(w,"start")?!=start||u(w,"end")?!=end||s(w,"surface")?!=surface{return Err("wrapper receipt not bound to exact raw span".into())}
   if production{check_wrapper_source(w,artifact.unwrap())?;}
   let reusable=b(w,"reusable")?;reusable_wrapper|=reusable;weak_wrapper|=!reusable;
  }
  spans.push(Span{start,end,orthographic:b(t,"orthographic")?,reusable_wrapper,weak_wrapper,readings});
 }
 // Verify the exact base partition separately from alternative span edges.
 let mut orth=spans.iter().filter(|v|v.orthographic).collect::<Vec<_>>();orth.sort_by_key(|s|s.start);
 let mut cursor=0;
 for span in &orth{if skip_space(text,cursor)!=Some(span.start){return Err("incomplete/overlapping orthographic partition".into())}cursor=span.end;}
 if skip_space(text,cursor)!=Some(text.len()){return Err("orthographic partition omits source bytes".into())}
 for m in spans.iter().filter(|v|!v.orthographic){
  let mut cursor=m.start;for q in orth.iter().filter(|q|q.start>=m.start&&q.start<m.end){if q.start!=cursor||q.end>m.end{return Err("merged lexical edge crosses base boundary or whitespace gap".into())}cursor=q.end;}
  if cursor!=m.end||m.readings.is_empty()&&!m.reusable_wrapper&&!m.weak_wrapper{return Err("unjustified or misaligned merged lexical edge".into())}
 }
 Ok(spans)
}

#[derive(Debug)]
enum Stop{Resource(&'static str),Invalid(String)}
impl From<String> for Stop{fn from(x:String)->Self{Self::Invalid(x)}}
#[derive(Default,Debug)]
struct Counts{paths:usize,catalog_entries_examined:usize,placements:usize,states:usize,leaf_refs:usize,work:usize}
impl Counts{
 fn work(&mut self,n:usize)->Result<(),Stop>{self.work=self.work.saturating_add(n);if self.work>CHECK_WORK_LIMIT{return Err(Stop::Resource("independent_structural_work_limit"))}Ok(())}
 fn state(&mut self,l:&Limits)->Result<(),Stop>{self.states+=1;if self.states>l.max_states{return Err(Stop::Resource("independent_assignment_state_limit"))}Ok(())}
}
#[derive(Default)]
struct Blockers{wrapper:bool,weak_wrapper:bool,unknown:bool}
fn paths(text:&str,spans:&[Span],l:&Limits,c:&mut Counts)->Result<Vec<Vec<usize>>,Stop>{
 fn walk(text:&str,spans:&[Span],l:&Limits,c:&mut Counts,path:&mut Vec<usize>,at:usize,out:&mut Vec<Vec<usize>>)->Result<(),Stop>{
  c.state(l)?;let start=skip_space(text,at).ok_or_else(||Stop::Invalid("invalid raw path UTF8 offset".into()))?;
  if start==text.len(){if !path.is_empty(){c.paths+=1;out.push(path.clone())}return Ok(())}
  for (i,s) in spans.iter().enumerate().filter(|(_,r)|r.start==start){
   if path.len()==l.max_tokens{return Err(Stop::Resource("independent_path_token_limit"))}
   path.push(i);walk(text,spans,l,c,path,s.end,out)?;path.pop();
  }Ok(())
 }
 let mut out=vec![];walk(text,spans,l,c,&mut vec![],0,&mut out)?;Ok(out)
}

// Validate the finite fragment body independently of the parser. Loader
// validates exact witness/support replay; here check body identity and the
// logical shape needed by all complete-star proofs. All pairs are observed
// order/adjacency constraints, not just internal edge pairs.
fn body_valid(id:&str,x:&FragmentBody)->Result<(),String>{
 let n=x.vertices.len();
 if !(1..=4).contains(&n)||x.semantic_claim||!x.complete_basic_stars_only{return Err("unsupported fragment body contract".into())}
 let digest=canonical_sha(x)?;
 if id!=digest{return Err("fragment body ID mismatch".into())}
 let mut incoming=BTreeMap::new();let mut pairs=BTreeSet::new();let mut roots=0;
 for e in &x.edges{if e.child>=n||e.head>=n||e.child==e.head||e.relation.is_empty()||e.relation=="root"||incoming.insert(e.child,(e.head,e.relation.as_str())).is_some(){return Err("invalid internal directed edge".into())}}
 for (i,v) in x.vertices.iter().enumerate(){
  if v.vertex!=i||v.shape.upos.is_empty()||v.shape.xpos.is_empty(){return Err("noncanonical fragment vertex/shape".into())}
  match &v.lexical{Lexical::Literal{lemma_sha256} if hash_ok(lemma_sha256)=>{},Lexical::Slot{slot} if *slot==i&&!v.protected&&matches!(v.shape.upos.as_str(),"NOUN"|"ADJ")=>{},_=>return Err("invalid literal/slot fragment binding".into())}
  match &v.incoming{
   Incoming::Consumed{head_vertex,relation}=>if incoming.get(&i)!=Some(&(*head_vertex,relation.as_str())){return Err("consumed incoming differs from explicit edge".into())},
   Incoming::Root{relation}=>{roots+=1;if relation!="root"||incoming.contains_key(&i){return Err("invalid root fragment vertex".into())}},
   Incoming::Open{relation,endpoint_shape,..}=>if relation.is_empty()||relation=="root"||endpoint_shape.upos.is_empty()||incoming.contains_key(&i){return Err("invalid open incoming port".into())},
  }
  if v.outbound_state!=(if v.outbound_open.is_empty(){"closed_complete_basic_star"}else{"open"})||v.outbound_open.iter().any(|p|p.state!="open"||p.relation.is_empty()||p.relation=="root"||p.endpoint_shape.upos.is_empty()){
   return Err("inconsistent outbound complete-star contract".into())
  }
 }
 if roots>1||x.edges.len()!=n-1{return Err("fragment is not a connected acyclic subtree".into())}
 let max_children=(0..n).map(|i|x.edges.iter().filter(|e|e.head==i).count()).max().unwrap_or(0);
 let kind=match n{1 if roots==1=>"root_singleton",2=>"edge",3 if max_children==2=>"star2",3 if max_children==1=>"chain2",4 if max_children==3=>"star3",_=>return Err("fragment outside bounded projection family".into())};
 if x.kind!=kind{return Err("fragment kind differs from structural family".into())}
 // Connected undirected subtree, and all edges already checked one head.
 let mut seen=BTreeSet::from([0]);for _ in 0..n{for e in &x.edges{if seen.contains(&e.child)||seen.contains(&e.head){seen.insert(e.child);seen.insert(e.head);}}}
 if seen.len()!=n{return Err("fragment is disconnected".into())}
 for p in &x.order_pairs{if p.before>=p.after||p.after>=n||!pairs.insert((p.before,p.after)){return Err("invalid/repeated fragment order pair".into())}}
 if pairs.len()!=n*(n-1)/2{return Err("fragment omits observed pair order constraints".into())}
 Ok(())
}

fn reading_fits(lex:&Lexical,shape:&Shape,r:&Reading)->bool{
 shape==&r.shape&&match lex{Lexical::Literal{lemma_sha256}=>lemma_sha256==&r.lemma_sha256,Lexical::Slot{..}=>true}
}
#[derive(Clone,Debug)]
struct Placement{leaf:Leaf,reading_indices:Vec<usize>}
fn matching_placements(catalog:&FragmentCatalog,spans:&[Span],path:&[usize],l:&Limits,c:&mut Counts)->Result<Vec<Placement>,Stop>{
 fn walk(id:&str,body:&FragmentBody,spans:&[Span],path:&[usize],l:&Limits,c:&mut Counts,mapping:&mut Vec<usize>,reading_indices:&mut Vec<usize>,out:&mut Vec<Placement>)->Result<(),Stop>{
  let i=mapping.len();if i==body.vertices.len(){
   c.placements+=1;if c.placements>l.max_instances{return Err(Stop::Resource("independent_instance_limit"))}
   let ids=mapping.iter().zip(reading_indices.iter()).map(|(p,r)|spans[path[*p]].readings[*r].id.clone()).collect();
   out.push(Placement{leaf:Leaf{fragment_id:id.into(),mapping:mapping.clone(),reading_ids:ids},reading_indices:reading_indices.clone()});return Ok(())
  }
  let v=&body.vertices[i];let first=mapping.last().map(|n|*n+1).unwrap_or(0);
  let remaining=body.vertices.len()-i;
  if remaining>path.len()||first>path.len()-remaining{return Ok(())}
  for p in first..=path.len()-remaining{
   c.work(1)?;
   if body.order_pairs.iter().filter(|o|o.after==i).any(|o|(p==mapping[o.before]+1)!=o.adjacent){continue}
   for (ri,r) in spans[path[p]].readings.iter().enumerate(){
    c.work(1)?;if !reading_fits(&v.lexical,&v.shape,r){continue}
    mapping.push(p);reading_indices.push(ri);walk(id,body,spans,path,l,c,mapping,reading_indices,out)?;reading_indices.pop();mapping.pop();
   }
  }Ok(())
 }
 let mut out=Vec::new();for (id,e) in &catalog.entries{
  c.catalog_entries_examined+=1;if c.catalog_entries_examined>CATALOGUE_EXAMINATION_LIMIT{return Err(Stop::Resource("independent_catalogue_examination_limit"))}
  c.work(1)?;if e.body.vertices.len()>path.len(){continue}
  walk(id,&e.body,spans,path,l,c,&mut vec![],&mut vec![],&mut out)?;
 }Ok(out)
}

// Independent enumeration operates on possible incoming assignments per
// source-span position, not on fragment-join states. Each legal complete tree
// necessarily has explicit body support for every head and root; therefore
// taking all such choices before exact port/cover filtering is exhaustive.
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct ParentChoice{child_reading:usize,head:Option<usize>,head_reading:Option<usize>,relation:String}
fn parent_domains(catalog:&FragmentCatalog,places:&[Placement],n:usize)->Vec<Vec<ParentChoice>>{
 let mut d=vec![BTreeSet::new();n];
 for p in places{let b=&catalog.entries[&p.leaf.fragment_id].body;
  for v in &b.vertices{if let Incoming::Root{relation}=&v.incoming{d[p.leaf.mapping[v.vertex]].insert(ParentChoice{child_reading:p.reading_indices[v.vertex],head:None,head_reading:None,relation:relation.clone()});}}
  for e in &b.edges{d[p.leaf.mapping[e.child]].insert(ParentChoice{child_reading:p.reading_indices[e.child],head:Some(p.leaf.mapping[e.head]),head_reading:Some(p.reading_indices[e.head]),relation:e.relation.clone()});}
 }
 d.into_iter().map(|s|s.into_iter().collect()).collect()
}
fn binds(i:usize,p:&ParentChoice,readings:&[Option<usize>],roots:usize)->bool{
 if readings[i].is_some_and(|r|r!=p.child_reading){return false}
 if let Some(h)=p.head{h!=i&&p.head_reading.is_some()&&readings[h].is_none_or(|r|Some(r)==p.head_reading)}else{roots==0&&p.head_reading.is_none()}
}
fn no_cycle(i:usize,heads:&[Option<ParentChoice>])->bool{
 let mut seen=BTreeSet::new();let mut at=i;
 loop{if !seen.insert(at){return false}match heads[at].as_ref().and_then(|h|h.head){Some(next)=>at=next,None=>return true}}
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
struct PortKey{relation:String,shape:Shape,child_before_head:bool,adjacent:bool}
fn key(child:usize,head:usize,relation:&str,endpoint_shape:&Shape)->PortKey{PortKey{relation:relation.into(),shape:endpoint_shape.clone(),child_before_head:child<head,adjacent:child.abs_diff(head)==1}}
fn full_compatible(place:&Placement,body:&FragmentBody,reads:&[usize],parents:&[ParentChoice],shapes:&[&Shape])->bool{
 // A placement is only a leaf when its chosen lexical readings and its
 // entire surrounding observed dependency star all agree with this tree.
 let m=&place.leaf.mapping;
 if m.iter().zip(&place.reading_indices).any(|(i,r)|reads[*i]!=*r){return false}
 for v in &body.vertices{
  let i=m[v.vertex];let par=&parents[i];
  match &v.incoming{
   Incoming::Root{relation}=>if par.head.is_some()||&par.relation!=relation{return false},
   Incoming::Consumed{head_vertex,relation}=>if par.head!=Some(m[*head_vertex])||&par.relation!=relation{return false},
   Incoming::Open{relation,endpoint_shape,child_before_head,adjacent}=>{
    let Some(h)=par.head else{return false};
    if m.contains(&h)||&par.relation!=relation||shapes[h]!=endpoint_shape||(i<h)!=*child_before_head||(i.abs_diff(h)==1)!=*adjacent{return false}
   }
  }
  let mut actual_open=Vec::new();
  for (child,p) in parents.iter().enumerate().filter(|(_,p)|p.head==Some(i)){
   if let Some(local)=m.iter().position(|g|*g==child){
    if !body.edges.iter().any(|e|e.child==local&&e.head==v.vertex&&e.relation==p.relation){return false}
   }else{actual_open.push(key(child,i,&p.relation,shapes[child]));}
  }
  let mut expected_open=v.outbound_open.iter().map(|p|PortKey{relation:p.relation.clone(),shape:p.endpoint_shape.clone(),child_before_head:p.child_before_head,adjacent:p.adjacent}).collect::<Vec<_>>();
  actual_open.sort();expected_open.sort();if actual_open!=expected_open{return false}
 }true
}
#[derive(Default)]
struct Cover{vertices:BTreeSet<usize>,edges:BTreeSet<usize>,root:bool}
impl Cover{
 fn add(&mut self,p:&Placement,b:&FragmentBody){self.vertices.extend(p.leaf.mapping.iter().copied());for e in &b.edges{self.edges.insert(p.leaf.mapping[e.child]);}self.root|=b.vertices.iter().any(|v|matches!(v.incoming,Incoming::Root{..}));}
 fn complete(&self,n:usize)->bool{self.vertices.len()==n&&self.edges.len()+1==n&&self.root}
}
fn candidate(catalog:&FragmentCatalog,spans:&[Span],path:&[usize],places:&[Placement],reads:&[usize],parents:&[ParentChoice],l:&Limits,c:&mut Counts)->Result<Option<Candidate>,Stop>{
 let n=path.len();let root=parents.iter().position(|p|p.head.is_none()).ok_or_else(||Stop::Invalid("complete assignment missing root".into()))?;
 if parents.iter().filter(|p|p.head.is_none()).count()!=1{return Ok(None)}
 let shapes=reads.iter().enumerate().map(|(i,r)|&spans[path[i]].readings[*r].shape).collect::<Vec<_>>();
 let mut all_cover=Cover::default();let mut reusable=Cover::default();let mut instances=Vec::new();let mut proof_instances=Vec::new();let mut protected=false;
 for p in places{c.work(1)?;let e=&catalog.entries[&p.leaf.fragment_id];
  if !full_compatible(p,&e.body,reads,parents,&shapes){continue}
  all_cover.add(p,&e.body);instances.push(p.leaf.clone());protected|=e.body.vertices.iter().any(|v|v.protected);
  if e.support.reusable&&p.leaf.mapping.iter().all(|i|spans[path[*i]].readings[reads[*i]].admitted){reusable.add(p,&e.body);proof_instances.push(p.leaf.clone());}
 }
 if !all_cover.complete(n){return Ok(None)}
 instances.sort();proof_instances.sort();
 c.leaf_refs+=instances.len()+proof_instances.len();if c.leaf_refs>l.max_proof_edges{return Err(Stop::Resource("independent_proof_leaf_reference_limit"))}
 let tree=Tree{span_indices:path.to_vec(),readings:reads.iter().enumerate().map(|(i,r)|spans[path[i]].readings[*r].id.clone()).collect(),root,edges:parents.iter().enumerate().filter_map(|(child,p)|p.head.map(|head|Edge{child,head,relation:p.relation.clone()})).collect()};
 let candidate_id=format!("a9rc-{}",serialized_sha(&tree)?);
 Ok(Some(Candidate{candidate_id,tree,instances,proof_instances,reusable_cover:reusable.complete(n),lexical_admitted:reads.iter().enumerate().all(|(i,r)|spans[path[i]].readings[*r].admitted),protected}))
}
fn parent_search(catalog:&FragmentCatalog,spans:&[Span],path:&[usize],places:&[Placement],domains:&[Vec<ParentChoice>],l:&Limits,c:&mut Counts,assigned:&mut Vec<Option<ParentChoice>>,reads:&mut Vec<Option<usize>>,root_count:usize,out:&mut BTreeMap<String,Candidate>)->Result<(),Stop>{
 c.state(l)?;let n=path.len();
 // Choose the next unassigned incoming edge by smallest compatible domain.
 let mut next=None;let mut best=usize::MAX;
 for i in 0..n{if assigned[i].is_some(){continue}let count=domains[i].iter().filter(|p|binds(i,p,reads,root_count)).count();
  if count==0{return Ok(())}if count<best{next=Some(i);best=count}
 }
 let Some(i)=next else{
  if root_count!=1{return Ok(())}
  // Every parent chain must reach the unique root, not simply have a
  // matching local edge. This explicit traversal is independent of joins.
  for i in 0..n{let mut p=i;let mut hops=0;while let Some(h)=assigned[p].as_ref().unwrap().head{p=h;hops+=1;if hops>=n{return Ok(())}}}
  let concrete=assigned.iter().map(|x|x.clone().unwrap()).collect::<Vec<_>>();let reading=reads.iter().map(|x|x.unwrap()).collect::<Vec<_>>();
  if let Some(found)=candidate(catalog,spans,path,places,&reading,&concrete,l,c)?{
   if out.insert(found.candidate_id.clone(),found).is_some(){return Err(Stop::Invalid("duplicate independent candidate ID".into()))}
   if out.len()>l.max_candidates{return Err(Stop::Resource("independent_candidate_limit"))}
  }return Ok(())
 };
 for p in &domains[i]{c.work(1)?;if !binds(i,p,reads,root_count){continue}
  let old_i=reads[i];reads[i]=Some(p.child_reading);let mut old_head=None;
  if let Some(h)=p.head{old_head=Some((h,reads[h]));reads[h]=p.head_reading;}
  assigned[i]=Some(p.clone());if no_cycle(i,assigned){parent_search(catalog,spans,path,places,domains,l,c,assigned,reads,root_count+usize::from(p.head.is_none()),out)?}
  assigned[i]=None;reads[i]=old_i;if let Some((h,old))=old_head{reads[h]=old}
 }Ok(())
}

fn complete_status(blockers:&Blockers,candidates:&BTreeMap<String,Candidate>)->&'static str{
 if blockers.wrapper{"abstain_unsupported_wrapper"}else if blockers.weak_wrapper{"abstain_unresolved_weak_wrapper"}else if blockers.unknown{"abstain_unresolved_lexical_path"}else if candidates.is_empty(){"abstain_no_complete_syntax"}else if candidates.len()>1{"abstain_ambiguous_syntax"}else if candidates.values().any(|v|!v.reusable_cover||!v.lexical_admitted){"abstain_unadmitted_syntax"}else{"syntax_candidate_requires_independent_verification"}
}

fn verify_catalogue(catalog:&FragmentCatalog)->Result<(),String>{
 if ![&catalog.catalog_sha256,&catalog.aggregate_sha256,&catalog.receipt_sha256].into_iter().all(|v|hash_ok(v)){return Err("invalid current catalogue fingerprint".into())}
 for (id,e) in &catalog.entries{
  body_valid(id,&e.body)?;
  let support=&e.support;
  let slots=e.body.vertices.iter().filter_map(|v|match v.lexical{Lexical::Slot{slot}=>Some(slot.to_string()),_=>None}).collect::<BTreeSet<_>>();
  let witnesses=e.witness_sha256.iter().collect::<BTreeSet<_>>();
  if !matches!(e.body.abstraction.as_str(),"literal"|"abstract")||e.body.scope!="unresolved"||((e.body.abstraction=="abstract")!=(!slots.is_empty()))||
   support.document_count==0||support.document_count>support.witness_count||support.witness_count!=e.witness_sha256.len()||witnesses.len()!=e.witness_sha256.len()||witnesses.iter().any(|id|!hash_ok(id))||slots!=support.slots.keys().cloned().collect::<BTreeSet<_>>(){return Err("invalid fragment support/witness envelope".into())}
  for v in support.slots.values(){if v.doc_count!=support.document_count||v.lemma_count==0||v.lemma_count>support.witness_count||v.cross_doc_distinct!=(v.doc_count>=2&&v.lemma_count>=2){return Err("invalid typed slot support/diversity".into())}}
  if support.reusable!=(support.document_count>=2&&support.slots.values().all(|v|v.cross_doc_distinct)){return Err("invalid independently recomputed reusable support flag".into())}
 }
 Ok(())
}
fn independent_enumerate(catalog:&FragmentCatalog,spans:&[Span],text:&str,l:&Limits,c:&mut Counts)->Result<(Blockers,BTreeMap<String,Candidate>),Stop>{
 let mut blockers=Blockers::default();let mut out=BTreeMap::new();
 let all=paths(text,spans,l,c)?;
 if all.is_empty(){blockers.unknown=true;}
 for path in all{
  if path.iter().any(|i|spans[*i].readings.len()>l.max_readings_per_span){return Err(Stop::Resource("independent_reading_limit"))}
  blockers.wrapper|=path.iter().any(|i|spans[*i].reusable_wrapper);
  blockers.weak_wrapper|=path.iter().any(|i|spans[*i].weak_wrapper);
  if path.iter().any(|i|spans[*i].readings.is_empty()){blockers.unknown=true;continue}
  let placements=matching_placements(catalog,spans,&path,l,c)?;
  let d=parent_domains(catalog,&placements,path.len());
  parent_search(catalog,spans,&path,&placements,&d,l,c,&mut vec![None;path.len()],&mut vec![None;path.len()],0,&mut out)?;
 }
 Ok((blockers,out))
}
fn normalize_candidate(mut candidate:Candidate)->Result<Candidate,String>{
 let n=candidate.tree.span_indices.len();
 if n==0||candidate.tree.readings.len()!=n||candidate.tree.root>=n||candidate.tree.edges.len()+1!=n||
  candidate.tree.edges.windows(2).any(|p|p[0].child>=p[1].child)||candidate.tree.edges.iter().any(|e|e.child>=n||e.head>=n||e.child==e.head||e.child==candidate.tree.root||e.relation=="root"||e.relation.is_empty()){
  return Err("claimed tree is not canonical complete parent vector".into())
 }
 let parents=candidate.tree.edges.iter().map(|e|(e.child,e.head)).collect::<BTreeMap<_,_>>();
 for i in 0..n{let mut p=i;let mut hops=0;while p!=candidate.tree.root{p=*parents.get(&p).ok_or("claimed tree disconnected from root")?;hops+=1;if hops>=n{return Err("claimed tree has a cycle".into())}}}
 if candidate.candidate_id!=format!("a9rc-{}",serialized_sha(&candidate.tree)?){return Err("claimed candidate ID differs from full typed tree".into())}
 for leaves in [&mut candidate.instances,&mut candidate.proof_instances]{
  leaves.sort();if leaves.windows(2).any(|p|p[0]==p[1]){return Err("duplicate claimed fragment proof leaf".into())}
  if leaves.iter().any(|p|p.mapping.len()!=p.reading_ids.len()||p.mapping.is_empty()||p.mapping.len()>4||p.mapping.iter().any(|i|*i>=n)||p.mapping.windows(2).any(|x|x[0]>=x[1])||p.mapping.iter().zip(&p.reading_ids).any(|(i,r)|candidate.tree.readings[*i]!=*r)){
   return Err("claimed fragment proof leaf not bound to exact tree reading/mapping".into())
  }
 }
 if candidate.proof_instances.iter().any(|p|candidate.instances.binary_search(p).is_err()){return Err("claimed reusable proof leaf absent from diagnostic leaf set".into())}
 Ok(candidate)
}
fn receipt(status:&str,claim:&Claim,c:&Counts,reason:Option<&str>,verified:Option<&BTreeMap<String,Candidate>>)->Result<Value,String>{
 let unique=verified.is_some()&&claim.status=="syntax_candidate_requires_independent_verification";
 let mut v=json!({"schema":"idea-a9r-independent-verification-v1","status":status,"reason":reason,
  "catalog_sha256":claim.catalog_sha256,"lattice_receipt_id":claim.lattice_receipt_id,"source_sha256":claim.source_sha256,
  "parser_result_sha256":canonical_sha(claim)?,"checker_algorithm":"independent_incoming_parent_assignment_and_complete_star_replay_v1",
  "limits":claim.limits,"additional_structural_work_limit":CHECK_WORK_LIMIT,"catalogue_examination_limit":CATALOGUE_EXAMINATION_LIMIT,
  "independent_counts":{"raw_paths":c.paths,"catalog_entries_examined":c.catalog_entries_examined,"fragment_placements":c.placements,"assignment_states_and_path_steps":c.states,"proof_leaf_references":c.leaf_refs,"structural_work_units":c.work},
  "complete_independent_enumeration":verified.is_some(),"candidate_set_sha256":verified.map(canonical_sha).transpose()?,"verified_candidate_count":verified.map(|x|x.len()),
  "candidate_soundness_and_completeness_verified":verified.is_some(),"uniqueness_verified_within_bounded_catalogue":unique,
  "syntax_candidate_requires_attestation":unique,"human_parse_attested":false,"scope_verified":false,"world_commitment":false,"human_semantics_acquired":false});
 v["verification_sha256"]=json!(canonical_sha(&v)?);Ok(v)
}

/// The producer and checker share only the input data/schema, never search
/// code or a producer-generated index. `Store` must supply the actual current
/// registered catalogue and exact live-replayed lexical receipt, not caller
/// authored source attestations. On a bounded resource refusal we *do not*
/// certify candidate soundness, completeness or uniqueness. An invalid claim
/// on a completed independent enumeration is an error, not a smaller parse.
pub(super) fn verify_finite(catalog:&FragmentCatalog,lattice:&A9rLattice,text:&str,claimed:&ComposeResult)->Result<Value,String>{
 let pinned=catalog.catalog_sha256==super::a9r_catalog::CATALOG_SHA&&catalog.aggregate_sha256==super::a9r_catalog::AGGREGATE_SHA&&catalog.receipt_sha256==super::a9r_catalog::RECEIPT_SHA;
 // A synthetic catalogue is permitted only in compiled native tests. The
 // real Store has no caller-provided catalogue/reading injection route.
 if (!cfg!(test)||catalog.catalog_sha256==super::a9r_catalog::CATALOG_SHA)&&!pinned{return Err("independent checker requires exact pinned production catalogue/aggregate/receipt".into())}
 let lv=serde_json::to_value(lattice).map_err(|e|e.to_string())?;
 let claim:Claim=serde_json::from_value(serde_json::to_value(claimed).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 if claim.schema!="idea-a9r-compose-v1"||claim.catalog_sha256!=catalog.catalog_sha256||claim.lattice_receipt_id!=lattice.receipt_id||claim.source_sha256!=raw_sha(text)||!claim.limits.valid(){return Err("A9r claimed result has stale source/catalogue/lattice/limit binding".into())}
 if lattice.schema!="idea-a9r-raw-lexical-lattice-v1"||lattice.classic_weights||lattice.human_semantics_acquired||lattice.world_commitment||lattice.text_sha256!=raw_sha(text){return Err("invalid lexical receipt envelope".into())}
 without_id(&lv,"receipt_id","a9r-lattice-")?;
 let mut counts=Counts::default();
 if !claim.complete_search{
  if !claim.candidates.is_empty()||!matches!(claim.status.as_str(),"abstain_lexical_lattice"|"abstain_resource_limit"){return Err("incomplete parser search claimed a complete candidate".into())}
  return receipt("verified_parser_refusal_no_uniqueness",&claim,&counts,Some("parser_did_not_claim_complete_finite_search"),None)
 }
 if lattice.status!="lexical_lattice_candidates"||text.len()>MAX_INPUT_BYTES||catalog.entries.len()>MAX_CATALOG_ENTRIES||lattice.tokens.len()>MAX_SPANS||lattice.tokens.iter().any(|t|t.readings.len()>claim.limits.max_readings_per_span){return Err("parser claimed completion without a complete bounded lexical lattice".into())}
 if claim.candidates.len()>claim.limits.max_candidates||claim.catalog_entries_examined>CATALOGUE_EXAMINATION_LIMIT||claim.enumerated_instances>claim.limits.max_instances||claim.search_states>claim.limits.max_states||claim.candidates.iter().map(|p|p.instances.len()+p.proof_instances.len()).sum::<usize>()>claim.limits.max_proof_edges{return Err("parser claimed completed output above declared limits".into())}
 // First check all untrusted claimed trees and proof references, even if the
 // independent exhaustive enumeration later reaches a resource bound.
 let mut given=BTreeMap::new();for candidate in claim.candidates.clone(){
  let p=normalize_candidate(candidate)?;
  if p.tree.span_indices.len()>claim.limits.max_tokens{return Err("claimed tree exceeds raw span limit".into())}
  if p.instances.iter().any(|leaf|!catalog.entries.contains_key(&leaf.fragment_id))||p.proof_instances.iter().any(|leaf|!catalog.entries.get(&leaf.fragment_id).is_some_and(|e|e.support.reusable)){
   return Err("claimed leaf refers to missing/nonreusable source fragment".into())
  }
  if given.insert(p.candidate_id.clone(),p).is_some(){return Err("duplicate claimed full candidate".into())}
 }
 verify_catalogue(catalog)?;
 let spans=independent_lattice(text,&lv,pinned)?;
 for p in given.values(){
  let mut cursor=0;
  for (&i,r) in p.tree.span_indices.iter().zip(&p.tree.readings){let span=spans.get(i).ok_or("claimed span index does not exist")?;
   if skip_space(text,cursor)!=Some(span.start)||!span.readings.iter().any(|v|&v.id==r){return Err("claimed tree lexical path does not cover exact source".into())}cursor=span.end;
  }
  if skip_space(text,cursor)!=Some(text.len()){return Err("claimed tree omits source suffix".into())}
 }
 let exact=match independent_enumerate(catalog,&spans,text,&claim.limits,&mut counts){
  Ok(x)=>x,Err(Stop::Resource(reason))=>return receipt("verification_resource_abstention",&claim,&counts,Some(reason),None),Err(Stop::Invalid(e))=>return Err(e),
 };
 let (blockers,expected)=exact;
 if claim.path_count!=counts.paths||claim.catalog_entries_examined!=counts.catalog_entries_examined||claim.enumerated_instances!=counts.placements{return Err("claimed completed raw path/placement count differs from independent enumeration".into())}
 if given!=expected{return Err("claimed full typed candidates or compatible/reusable proof leaf sets differ from independent exhaustive enumeration".into())}
 if claim.status!=complete_status(&blockers,&expected){return Err("claimed composition outcome differs from independent exact blockers/candidate set".into())}
 receipt("verified_complete_candidate_set",&claim,&counts,None,Some(&expected))
}

#[cfg(test)]
mod tests{
 use super::*;
 use super::super::a9r_catalog::{CatalogEntry,Edge as FragmentEdge,OpenPort,OrderPair,Support,Vertex};
 use super::super::a9r_lattice::{A9rReading,A9rToken};
 use super::super::a9r_compose::{compose_finite,ComposeLimits};

 const TEXT:&str="Amber nests settle";
 fn fixtures()->(FragmentCatalog,A9rLattice){
  let fields=[("Amber","amber","ADJ","JJ",0,5),("nests","nest","NOUN","NNS",6,11),("settle","settle","VERB","VBP",12,18)];
  let tokens=fields.into_iter().map(|(surface,lemma,upos,xpos,start,end)|{
   let mut r=A9rReading{id:String::new(),start,end,surface:surface.into(),lemma:lemma.into(),lemma_sha256:raw_sha(lemma),upos:upos.into(),xpos:xpos.into(),feats:BTreeMap::new(),provenance:"authored_checker_fixture".into(),admitted:true,source_attested_exact_form:false,evidence:json!({"authored_only":true})};
   let mut value=serde_json::to_value(&r).unwrap();value.as_object_mut().unwrap().remove("id");r.id=format!("a9r-read-{}",canonical_sha(&value).unwrap());
   A9rToken{start,end,text:surface.into(),kind:"word".into(),orthographic:true,readings:vec![r],wrappers:vec![],morphology:Value::Null}
  }).collect();
  let lattice=seal_lattice(A9rLattice{schema:"idea-a9r-raw-lexical-lattice-v1".into(),status:"lexical_lattice_candidates".into(),text_sha256:raw_sha(TEXT),source_artifact_sha256:None,tokens,diagnostics:vec![],receipt_id:String::new(),classic_weights:false,human_semantics_acquired:false,world_commitment:false});
  let mut catalog=FragmentCatalog{catalog_sha256:raw_sha("authored checker catalogue"),aggregate_sha256:raw_sha("authored aggregate"),receipt_sha256:raw_sha("authored receipt"),entries:BTreeMap::new()};
  add_tree(&mut catalog,&lattice,&[Some((1,"amod")),Some((2,"nsubj")),None],true);
  (catalog,lattice)
 }
 fn seal_lattice(mut lattice:A9rLattice)->A9rLattice{let mut v=serde_json::to_value(&lattice).unwrap();v.as_object_mut().unwrap().remove("receipt_id");lattice.receipt_id=format!("a9r-lattice-{}",canonical_sha(&v).unwrap());lattice}
 fn shape(lattice:&A9rLattice,i:usize)->Shape{let r=&lattice.tokens[i].readings[0];Shape{upos:r.upos.clone(),xpos:r.xpos.clone(),feats:r.feats.clone()}}
 // Author a toy complete-star projection from an explicitly specified tree.
 // No corpus and no producer search are used in this fixture constructor.
 fn add_tree(catalog:&mut FragmentCatalog,lattice:&A9rLattice,parents:&[Option<(usize,&str)>],reusable:bool){
  for (child,par) in parents.iter().enumerate(){let Some((head,_))=*par else{continue};
   let mut map=vec![child,head];map.sort();let mut vertices=vec![];let mut edges=vec![];
   for (local,&i) in map.iter().enumerate(){let incoming=match parents[i]{None=>Incoming::Root{relation:"root".into()},Some((p,r))=>{
     if let Some(h)=map.iter().position(|v|*v==p){edges.push(FragmentEdge{child:local,head:h,relation:r.into()});Incoming::Consumed{head_vertex:h,relation:r.into()}}
     else{Incoming::Open{relation:r.into(),endpoint_shape:shape(lattice,p),child_before_head:i<p,adjacent:i.abs_diff(p)==1}}
    }};
    let outward=parents.iter().enumerate().filter_map(|(c,p)|match p{Some((h,r)) if *h==i&&!map.contains(&c)=>Some(OpenPort{state:"open".into(),relation:(*r).into(),endpoint_shape:shape(lattice,c),child_before_head:c<i,adjacent:c.abs_diff(i)==1}),_=>None}).collect::<Vec<_>>();
    let v=Vertex{vertex:local,shape:shape(lattice,i),lexical:Lexical::Literal{lemma_sha256:lattice.tokens[i].readings[0].lemma_sha256.clone()},protected:!matches!(lattice.tokens[i].readings[0].upos.as_str(),"NOUN"|"ADJ"),incoming,outbound_state:if outward.is_empty(){"closed_complete_basic_star".into()}else{"open".into()},outbound_open:outward};vertices.push(v);
   }
   let body=FragmentBody{kind:"edge".into(),vertices,edges,order_pairs:vec![OrderPair{before:0,after:1,adjacent:map[0].abs_diff(map[1])==1}],abstraction:"literal".into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true};
   let id=canonical_sha(&body).unwrap();let n=if reusable{2}else{1};let e=CatalogEntry{body,support:Support{document_count:n,witness_count:n,slots:BTreeMap::new(),reusable},witness_sha256:(0..n).map(|w|raw_sha(&format!("authored-witness-{id}-{w}"))).collect()};catalog.entries.insert(id,e);
  }
 }
 #[test]
 fn independently_verifies_new_complete_overlapping_tree_and_rejects_tampered_proofs(){
  let (cat,lex)=fixtures();let c=compose_finite(&cat,&lex,TEXT,&ComposeLimits::default()).unwrap();
  assert_eq!(c.status,"syntax_candidate_requires_independent_verification");assert_eq!(c.candidates.len(),1);
  let tree=&c.candidates[0].tree;assert_eq!(tree.root,2);assert_eq!(tree.edges.len(),2);assert_eq!((tree.edges[0].child,tree.edges[0].head,tree.edges[1].child,tree.edges[1].head),(0,1,1,2));
  let v=verify_finite(&cat,&lex,TEXT,&c).unwrap();assert_eq!(v["status"],"verified_complete_candidate_set");assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],true);assert_eq!(v["scope_verified"],false);assert_eq!(v["human_semantics_acquired"],false);
  assert_eq!(v,verify_finite(&cat,&lex,TEXT,&c).unwrap());
  let mut bad=c.clone();bad.candidates[0].proof_instances.pop();assert!(verify_finite(&cat,&lex,TEXT,&bad).is_err());
  let mut bad=c.clone();bad.candidates[0].instances[0].mapping[0]=2;assert!(verify_finite(&cat,&lex,TEXT,&bad).is_err());
  let mut bad=c.clone();bad.candidates[0].tree.edges[0].head=0;assert!(verify_finite(&cat,&lex,TEXT,&bad).is_err());
  let mut bad=c.clone();bad.enumerated_instances+=1;assert!(verify_finite(&cat,&lex,TEXT,&bad).is_err());
  let mut bad=c.clone();bad.source_sha256=raw_sha("different raw source");assert!(verify_finite(&cat,&lex,TEXT,&bad).is_err());
  let mut bad=c.clone();bad.candidates.clear();bad.status="abstain_no_complete_syntax".into();assert!(verify_finite(&cat,&lex,TEXT,&bad).is_err());
 }
 #[test]
 fn retains_weak_complete_competitor_and_refuses_omitted_tree(){
  let (mut cat,lex)=fixtures();add_tree(&mut cat,&lex,&[Some((2,"dep")),Some((2,"nsubj")),None],false);
  let c=compose_finite(&cat,&lex,TEXT,&ComposeLimits::default()).unwrap();assert_eq!(c.status,"abstain_ambiguous_syntax");assert_eq!(c.candidates.len(),2);
  assert_eq!(c.candidates.iter().filter(|x|x.reusable_cover).count(),1);
  let v=verify_finite(&cat,&lex,TEXT,&c).unwrap();assert_eq!(v["status"],"verified_complete_candidate_set");assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],false);
  let mut bad=c.clone();bad.candidates.retain(|p|p.reusable_cover);bad.status="syntax_candidate_requires_independent_verification".into();assert!(verify_finite(&cat,&lex,TEXT,&bad).is_err());
 }
 #[test]
 fn independently_detects_open_port_multiplicity_and_forged_support(){
  let (mut cat,lex)=fixtures();
  let old=cat.entries.iter().find(|(_,e)|e.body.vertices.iter().any(|v|!v.outbound_open.is_empty())).map(|(id,_)|id.clone()).unwrap();
  let mut e=cat.entries.remove(&old).unwrap();let v=e.body.vertices.iter_mut().find(|v|!v.outbound_open.is_empty()).unwrap();v.outbound_open.push(v.outbound_open[0].clone());cat.entries.insert(canonical_sha(&e.body).unwrap(),e);
  let c=compose_finite(&cat,&lex,TEXT,&ComposeLimits::default()).unwrap();assert_eq!(c.status,"abstain_no_complete_syntax");assert!(c.candidates.is_empty());assert_eq!(verify_finite(&cat,&lex,TEXT,&c).unwrap()["status"],"verified_complete_candidate_set");
  cat.entries.values_mut().next().unwrap().support.document_count=1;assert!(verify_finite(&cat,&lex,TEXT,&c).is_err());
 }
 #[test]
 fn independent_and_producer_resource_refusals_never_confirm_uniqueness(){
  let (cat,lex)=fixtures();let mut c=compose_finite(&cat,&lex,TEXT,&ComposeLimits::default()).unwrap();c.limits.max_states=1;c.search_states=1;
  let v=verify_finite(&cat,&lex,TEXT,&c).unwrap();assert_eq!(v["status"],"verification_resource_abstention");assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],false);
  let mut l=ComposeLimits::default();l.max_states=1;let p=compose_finite(&cat,&lex,TEXT,&l).unwrap();assert!(!p.complete_search);assert_eq!(verify_finite(&cat,&lex,TEXT,&p).unwrap()["status"],"verified_parser_refusal_no_uniqueness");
  let mut wrong=p.clone();wrong.candidates=c.candidates;assert!(verify_finite(&cat,&lex,TEXT,&wrong).is_err());
 }
 #[test]
 fn lexical_receipt_tampering_and_weak_wrapper_never_confirms_uniqueness(){
  let (cat,mut lex)=fixtures();let c=compose_finite(&cat,&lex,TEXT,&ComposeLimits::default()).unwrap();
  let mut forged=lex.clone();forged.tokens[0].readings[0].admitted=false;assert!(verify_finite(&cat,&forged,TEXT,&c).is_err());
  let mut wrapper=json!({"start":0,"end":5,"surface":"Amber","reusable":false});wrapper["id"]=json!(format!("a9r-wrapper-{}",canonical_sha(&wrapper).unwrap()));
  lex.tokens[0].wrappers.push(wrapper);lex=seal_lattice(lex);
  let c=compose_finite(&cat,&lex,TEXT,&ComposeLimits::default()).unwrap();assert_eq!(c.status,"abstain_unresolved_weak_wrapper");
  let v=verify_finite(&cat,&lex,TEXT,&c).unwrap();assert_eq!(v["status"],"verified_complete_candidate_set");assert_eq!(v["uniqueness_verified_within_bounded_catalogue"],false);
 }
}
