//! Prospective A12.4 closed authored raw grammar and exact compositional acquisition.
//! No Store mutations, learned weights, gold aliases, supplied query family or human/world claims.
//! Store adapter MUST seal registry/scenes, check current dependency closure, and reconstruct
//! this complete inventory and table before invoking replay/query. No authority from serde input.
use super::{a12_role_core as role, chart};
use serde::Serialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use role::{Root,Token,Concept,TypedId,Scene,Model,Experiment,Truth,Program};
type R<T>=Result<T,String>;
const MAX_HYPOTHESES:usize=4096;
const MAX_CELLS:usize=4096;
const MAX_REFERENCES:usize=250_000;
const MAX_SELECTION_WORK:usize=250_000;
const MAX_PROOF_WORK:usize=250_000;
const MAX_HISTORY:usize=64;
const MAX_POOL:usize=256;
fn need(x:bool,e:&str)->R<()>{if x{Ok(())}else{Err(e.into())}}
fn tick(n:&mut usize,x:usize,cap:usize)->R<()>{*n=n.checked_add(x).ok_or("work overflow")?;need(*n<=cap,"raw acquisition budget exhausted")}
fn sha(v:&impl Serialize)->R<String>{super::a12_finite_ir::digest(v)}

#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
pub(super) struct Span{index:usize,surface:String,start_byte:usize,end_byte:usize}
fn spans(text:&str)->R<Vec<Span>>{
 need(text.len()<=512,"raw byte budget")?;
 let v=chart::token_spans(text);let arr=v.as_array().ok_or("chart token envelope")?;
 need((3..=16).contains(&arr.len()),"raw token bound")?;
 let mut out=vec![];for (i,x) in arr.iter().enumerate(){
  let a=x["start_byte"].as_u64().ok_or("span start")? as usize;let b=x["end_byte"].as_u64().ok_or("span end")? as usize;
  let s=x["surface"].as_str().ok_or("span surface")?;
  need(x["index"].as_u64()==Some(i as u64)&&text.get(a..b)==Some(s)&&a<b,"chart UTF8 span mismatch")?;
  out.push(Span{index:i,surface:s.into(),start_byte:a,end_byte:b});
 }
 // Deliberately narrow grammar. No punctuation deletion, implicit negation or question conversion.
 need(out.last().is_some_and(|x|x.surface==".")&&out[..out.len()-1].iter().all(|x|word(&x.surface)),"outside closed positive authored grammar")?;
 Ok(out)
}
fn word(x:&str)->bool{!x.is_empty()&&x.chars().all(char::is_alphabetic)}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Cut{pub positions:[usize;2],pub pattern:Vec<Option<String>>,pub rejection:Vec<String>}
fn match_pattern(p:&[Option<String>],s:&[Span])->Option<Vec<Span>>{
 if s.len()!=p.len()||p.iter().zip(s).any(|(x,t)|x.as_ref().is_some_and(|x|x!=&t.surface)){return None}
 let v=p.iter().zip(s).filter(|(x,_)|x.is_none()).map(|(_,x)|x.clone()).collect::<Vec<_>>();
 (v.len()==2&&v.iter().all(|s|word(&s.surface))).then_some(v)
}
fn discover(raw:&[Vec<Span>])->R<Vec<Cut>>{
 need(!raw.is_empty(),"empty raw family")?; let first=&raw[0];let mut out=vec![];
 for a in 0..first.len(){for b in a+1..first.len(){
  let pattern=first.iter().enumerate().map(|(i,x)|if i==a||i==b{None}else{Some(x.surface.clone())}).collect::<Vec<_>>();
  let mut rejection=vec![];if !word(&first[a].surface)||!word(&first[b].surface){rejection.push("slot_not_word".into())}
  for(j,s)in raw.iter().enumerate(){if s.len()!=pattern.len()||pattern.iter().zip(s).any(|(p,t)|p.as_ref().is_some_and(|p|p!=&t.surface)){rejection.push(format!("not_full_family_cover:{j}"));}else if match_pattern(&pattern,s).is_none(){rejection.push(format!("slot_not_word:{j}"));}}
  out.push(Cut{positions:[a,b],pattern,rejection});
 }}Ok(out)
}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Frame{pub cut_index:usize,pub root:Root,pub roles:role::Inventory}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Family{pub raw:Vec<String>,pub spans:Vec<Vec<Span>>,pub cuts:Vec<Cut>,pub frames:Vec<Frame>}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Hypothesis{pub frame_indices:Vec<usize>,pub aliases:Vec<(String,TypedId)>,pub model_indices:Vec<usize>}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Inventory{pub families:Vec<Family>,pub members:Vec<TypedId>,pub registry_pin:String,pub hypotheses:Vec<Hypothesis>}
fn indices(lengths:&[usize],out:&mut Vec<Vec<usize>>,prefix:&mut Vec<usize>)->R<()>{
 if prefix.len()==lengths.len(){need(out.len()<MAX_HYPOTHESES,"raw Cartesian bound")?;out.push(prefix.clone());return Ok(())}
 for i in 0..lengths[prefix.len()]{prefix.push(i);indices(lengths,out,prefix)?;prefix.pop();}Ok(())
}
fn cart(lengths:&[usize])->R<Vec<Vec<usize>>>{let mut out=vec![];indices(lengths,&mut out,&mut vec![])?;Ok(out)}
/// This first scope has one complete identity sort and exactly two slots. Catalog
/// can contain arity/sort rejections, which survive in role inventory. The caller
/// must seal all definitions and verify a single complete sorted member census.
/// No family, entity binding or roles are supplied at query time.
pub(super) fn inventory(raw:&[Vec<String>],members:&[TypedId],concepts:&[Concept],registry_pin:&str)->R<Inventory>{
 need((1..=3).contains(&raw.len())&&(1..=4).contains(&members.len()),"family/member cap")?;
 need(members.windows(2).all(|p|p[0]<p[1])&&members.iter().all(|t|t.sort==members[0].sort),"identity sort and exact unique sorted member census")?;
 // A12 role seal hashes serialized Value (not Rust struct declaration order).
 let cv=serde_json::to_value(concepts).map_err(|e|e.to_string())?;
 need(sha(&cv)?==registry_pin,"registry pin mismatch")?;
 let mut families=vec![];
 for (fi,ss) in raw.iter().enumerate(){
  need((2..=16).contains(&ss.len())&&ss.iter().collect::<BTreeSet<_>>().len()==ss.len(),"unlabelled lesson census")?;
  let ts=ss.iter().map(|s|spans(s)).collect::<R<Vec<_>>>()?;let cuts=discover(&ts)?;let mut frames=vec![];
  for(ci,c)in cuts.iter().enumerate(){if !c.rejection.is_empty(){continue}
   let mut i=0;let frame=c.pattern.iter().map(|x|if let Some(x)=x{Token::Literal(x.clone())}else{let t=Token::Slot(i);i+=1;t}).collect::<Vec<_>>();
   let slot_sorts=vec![members[0].sort.clone();2];let fp=sha(&json!({"frame":frame,"slot_sorts":slot_sorts}))?;
   let r=Root{id:format!("raw-f{fi}-c{ci}"),registry_pin:registry_pin.into(),frame_pin:fp,frame,slot_sorts,concepts:concepts.to_vec()};
   let roles=role::enumerate(&r)?;frames.push(Frame{cut_index:ci,root:r,roles});
  }
  families.push(Family{raw:ss.clone(),spans:ts,cuts,frames});
 }
 let mut hypotheses=vec![];
 let fc=cart(&families.iter().map(|f|f.frames.len()).collect::<Vec<_>>())?;
 for fidx in fc{
  let mut words=BTreeSet::<String>::new();
  for (f,i) in families.iter().zip(&fidx){for ts in &f.spans{
   let c=&f.cuts[f.frames[*i].cut_index];for s in match_pattern(&c.pattern,ts).ok_or("certified cover changed")?{words.insert(s.surface);}
  }}
  let words=words.into_iter().collect::<Vec<_>>();need(words.len()<=8,"alias surface census cap")?;
  let choices=cart(&vec![members.len();words.len()])?;
  let models=cart(&families.iter().zip(&fidx).map(|(f,i)|f.frames[*i].roles.models.len()).collect::<Vec<_>>())?;
  for c in choices{let aliases=words.iter().cloned().zip(c.iter().map(|i|members[*i].clone())).collect::<Vec<_>>();
   for ms in &models{need(hypotheses.len()<MAX_HYPOTHESES,"joint raw model cap")?;hypotheses.push(Hypothesis{frame_indices:fidx.clone(),aliases:aliases.clone(),model_indices:ms.clone()});}
  }
 }
 Ok(Inventory{families,members:members.to_vec(),registry_pin:registry_pin.into(),hypotheses})
}
/// Exact independently authenticated scene inventory (not query-time caller-chosen
/// facts after actual Store projection); source pool describes raw text and scene.
#[derive(Clone,Debug,Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PoolRow{pub family:usize,pub text:String,pub scene_index:usize}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize)]
pub(super) struct CellKey{pub scene_index:usize,pub concept:String,pub definition_pin:String,pub program:Program,pub ordered_arguments:Vec<TypedId>}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Cell{pub key:CellKey,pub first_family:usize,pub first_frame_index:usize,pub first_model_index:usize,pub first_slots:Vec<TypedId>,pub truth:Truth,pub request:Value,pub finite_receipt:Value}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Table{pub generation:String,pub inventory_sha256:String,pub scene_sha256:String,pub pool_sha256:String,pub cells:Vec<Cell>,pub raw_refs:Vec<Vec<usize>>,pub reference_work:usize,pub proof_work:usize}
/// Callback uses actual role module's unchanged IR projection helper to
/// obtain request (not a supplied truth). Finite producer + verifier invoked here.
fn evaluate_cell<F>(r:&Root,m:&Model,slots:&[TypedId],scene:&Scene,g:&str,project:&F,w:&mut usize)->R<(Truth,Value,Value)>
where F:Fn(&Root,&Model,&Experiment)->R<Value>{
 let ex=Experiment{id:"raw-cell".into(),scene:scene.clone(),slots:slots.to_vec()};
 let(t,role_work)=role::adapter_truth(r,m,&ex)?;tick(w,role_work,MAX_PROOF_WORK)?;
 let q=project(r,m,&ex)?;let a=super::a12_finite_core::evaluate(&q,g)?;
 let eval=a["proof"]["evaluation_work"].as_u64().unwrap_or(0) as usize;
 tick(w,eval.checked_mul(2).ok_or("proof work overflow")?.max(1),MAX_PROOF_WORK)?;
 super::a12_finite_verify::verify(&q,g,&a)?;
 need(a["answer"].as_bool()==known(t)&&a["status"].as_str().is_some_and(|s|matches!(s,"conditional_true"|"conditional_false"|"abstain_unresolved_evidence"|"abstain_conflicting_evidence"|"abstain_incomplete_domain")),"role/finite proof mismatch or cap/refusal")?;
 Ok((t,q,a))
}
fn known(t:Truth)->Option<bool>{match t{Truth::True=>Some(true),Truth::False=>Some(false),_=>None}}
fn binding<'a>(inv:&'a Inventory,h:&Hypothesis,fi:usize,s:&[Span])->R<Option<(&'a Frame,&'a Model,Vec<TypedId>,Vec<Span>)>>{
 let f=inv.families.get(fi).ok_or("family index")?;let frame=f.frames.get(h.frame_indices[fi]).ok_or("frame index")?;
 let Some(raw)=match_pattern(&f.cuts[frame.cut_index].pattern,s)else{return Ok(None)};
 let mut slots=vec![];for v in &raw{let Some((_,t))=h.aliases.iter().find(|(k,_)|k==&v.surface)else{return Ok(None)};slots.push(t.clone());}
 Ok(Some((frame,&frame.roles.models[h.model_indices[fi]],slots,raw)))
}
fn cell_key(scene_index:usize,m:&Model,slots:&[TypedId])->CellKey{CellKey{scene_index,concept:m.concept.clone(),definition_pin:m.definition_pin.clone(),program:m.program,ordered_arguments:m.ordered_slots.iter().map(|i|slots[*i].clone()).collect()}}
// Exact scope/scene identity; never reuse an index with different physical observations.
fn validate_scenes(inv:&Inventory,scenes:&[Scene],require_complete_identity:bool)->R<()>{
 need(!scenes.is_empty()&&scenes.len()<=MAX_POOL,"scene count")?;let mut scopes=BTreeSet::new();
 for s in scenes{need(s.registry_pin==inv.registry_pin&&scopes.insert(&s.scope),"scope duplication or registry mismatch")?;let sort=&inv.members[0].sort;
 let d=s.domains.iter().find(|d|&d.sort==sort).ok_or("alias member sort absent")?;
 let ids=d.members.iter().cloned().map(|id|TypedId{sort:sort.clone(),id}).collect::<BTreeSet<_>>();
 need(ids==inv.members.iter().cloned().collect(),"scoped alias identity census changed")?;
 if require_complete_identity{need(d.complete,"incomplete alias identity scope")?;}
 }Ok(())
}
pub(super) fn table<F>(inv:&Inventory,scenes:&[Scene],pool:&[PoolRow],generation:&str,project:F)->R<Table>
where F:Fn(&Root,&Model,&Experiment)->R<Value>{
 need(!inv.hypotheses.is_empty()&&!pool.is_empty()&&pool.len()<=MAX_POOL,"empty/raw pool census")?;
 validate_scenes(inv,scenes,true)?;
 let mut ts=vec![];let mut loc=BTreeSet::new();for p in pool{need(p.scene_index<scenes.len()&&inv.families.get(p.family).is_some_and(|f|f.raw.contains(&p.text))&&loc.insert((p.family,p.text.clone(),p.scene_index)),"pool locator or unknown unlabelled raw lesson")?;ts.push(spans(&p.text)?);}
 let mut lookup=BTreeMap::<CellKey,usize>::new();let mut cells=vec![];let mut refs=vec![];let(mut rw,mut pw)=(0,0);
 for h in &inv.hypotheses{let mut row=vec![];for(p,s)in pool.iter().zip(&ts){tick(&mut rw,1,MAX_REFERENCES)?;
  let(f,m,slots,_)=binding(inv,h,p.family,s)?.ok_or("certified complete pool binding missing")?;
  let key=cell_key(p.scene_index,m,&slots);
  let idx=if let Some(i)=lookup.get(&key){*i}else{need(cells.len()<MAX_CELLS,"proof cell cap")?;
    let(t,q,a)=evaluate_cell(&f.root,m,&slots,&scenes[p.scene_index],generation,&project,&mut pw)?;
    let i=cells.len();lookup.insert(key.clone(),i);cells.push(Cell{key,first_family:p.family,first_frame_index:h.frame_indices[p.family],first_model_index:h.model_indices[p.family],first_slots:slots,truth:t,request:q,finite_receipt:a});i};
  row.push(idx);
 }refs.push(row);}
 Ok(Table{generation:generation.into(),inventory_sha256:sha(inv)?,scene_sha256:sha(&scenes)?,pool_sha256:sha(&pool)?,cells,raw_refs:refs,reference_work:rw,proof_work:pw})
}
#[derive(Clone,Debug,Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Measurement{pub id:String,pub pool_index:usize,pub label:Option<bool>,pub supersedes:Option<String>,pub teacher_sha256:String,pub pool_sha256:String,pub scene_sha256:String,pub inventory_sha256:String}
#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
pub(super) enum Status{Learning,ReadyConditional,Unresolved,Contradicted}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Learning{pub status:Status,pub raw_survivors:Vec<usize>,pub behavior_classes:usize,pub next:Option<usize>,pub effective:Vec<(usize,Option<bool>)>,pub prefix_counts:Vec<usize>,pub selection_work:usize}
/// Complete behavior quotient only for choosing observations, NEVER raw identity pruning.
fn behavior(table:&Table)->R<BTreeMap<Vec<Truth>,Vec<usize>>>{
 let mut out=BTreeMap::<Vec<Truth>,Vec<usize>>::new();need(table.raw_refs.len()<=MAX_HYPOTHESES,"table model cap")?;
 let n=table.raw_refs.first().ok_or("empty raw reference table")?.len();need((1..=MAX_POOL).contains(&n),"raw pool width")?;
 for(i,row)in table.raw_refs.iter().enumerate(){need(row.len()==n,"ragged raw table")?;let v=row.iter().map(|j|table.cells.get(*j).map(|c|c.truth).ok_or("invalid proof cell reference".into())).collect::<R<Vec<_>>>()?;out.entry(v).or_default().push(i);}
 Ok(out)
}
fn live<'a>(classes:&'a BTreeMap<Vec<Truth>,Vec<usize>>,effective:&BTreeMap<usize,&Measurement>)->Vec<(&'a Vec<Truth>,&'a Vec<usize>)>{
 classes.iter().filter(|(v,_)|effective.iter().all(|(j,m)|m.label.is_none()||known(v[*j]).is_none()||known(v[*j])==m.label)).collect()
}
fn choose(alive:&[(&Vec<Truth>,&Vec<usize>)],effective:&BTreeMap<usize,&Measurement>,w:&mut usize)->R<Option<usize>>{
 if alive.is_empty(){return Ok(None)}
 let mut best=(0,None);for j in 0..alive[0].0.len(){if effective.contains_key(&j){continue}let(mut a,mut b)=(0,0);
  tick(w,alive.len(),MAX_SELECTION_WORK)?;for(v,_)in alive{match v[j]{Truth::True=>a+=1,Truth::False=>b+=1,_=>()}}
  if a.min(b)>best.0{best=(a.min(b),Some(j));}
 }
 if best.1.is_some(){return Ok(best.1)}
 for wanted in [false,true]{if effective.values().any(|m|m.label==Some(wanted)){continue}for j in 0..alive[0].0.len(){if effective.contains_key(&j){continue}
  tick(w,alive.len(),MAX_SELECTION_WORK)?;if alive.iter().all(|(v,_)|known(v[j])==Some(wanted)){return Ok(Some(j))}
 }}Ok(None)
}
fn is_pin(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn gauge(alive:&[(&Vec<Truth>,&Vec<usize>)])->usize{alive.iter().map(|(_,ids)|ids.len()).sum()}
/// Private Table is a freshly built verified object; no deserialization. The
/// adapter binds each teacher to exact experiment/raw bytes and current checked
/// scope. Validator below checks table/scene/inventory digests for every entry.
/// Corrections may revive a previously eliminated model; replay recomputes from
/// all classes, not monotonic pruning. Invalid evidence never becomes a label.
pub(super) fn replay(table:&Table,history:&[Measurement],boolean_scope_ok:&[bool])->R<Learning>{
 need(history.len()<=MAX_HISTORY,"history cap")?;let classes=behavior(table)?;
 let n=table.raw_refs[0].len();need(boolean_scope_ok.len()==n,"Boolean scope proof census")?;
 let mut ids=BTreeSet::new();let mut effective=BTreeMap::<usize,&Measurement>::new();let mut sw=0;
 let mut alive=live(&classes,&effective);let mut prefix_counts=vec![gauge(&alive)];
 for m in history{
  need(!m.id.is_empty()&&m.id.len()<=64&&ids.insert(&m.id)&&is_pin(&m.teacher_sha256)&&m.pool_index<n&&m.pool_sha256==table.pool_sha256&&m.scene_sha256==table.scene_sha256&&m.inventory_sha256==table.inventory_sha256,"teacher history identity/provenance")?;
  need(m.label.is_none()||boolean_scope_ok[m.pool_index],"Boolean label on invalid authored scope")?;
  if let Some(old)=effective.get(&m.pool_index){need(m.supersedes.as_ref()==Some(&old.id)&&m.teacher_sha256!=old.teacher_sha256,"wrong teacher predecessor/pin")?}
  else{need(m.supersedes.is_none()&&choose(&alive,&effective,&mut sw)?==Some(m.pool_index),"measurement not selected")?}
  effective.insert(m.pool_index,m);alive=live(&classes,&effective);prefix_counts.push(gauge(&alive));
 }
 let next=choose(&alive,&effective,&mut sw)?;
 let both=[false,true].iter().all(|b|effective.values().any(|m|m.label==Some(*b)));
 let status=if alive.is_empty(){Status::Contradicted}else if next.is_some(){Status::Learning}else if both&&alive.len()==1&&alive[0].0.iter().all(|v|known(*v).is_some()){Status::ReadyConditional}else{Status::Unresolved};
 let mut raw=alive.iter().flat_map(|(_,ids)|ids.iter().copied()).collect::<Vec<_>>();raw.sort();
 Ok(Learning{status,raw_survivors:raw,behavior_classes:alive.len(),next,effective:effective.into_iter().map(|(i,m)|(i,m.label)).collect(),prefix_counts,selection_work:sw})
}
/// Extension preserves *every* parent survivor's exact alias and frame/program
/// choices. New observed slot surfaces get the full scoped alias domain. No
/// supplied lexical/concept/role equivalence and no parent model id rewritten.
/// Parent Learning MUST freshly replay from verified parent table/history.
#[derive(Clone,Debug,Serialize)]
pub(super) struct Extension{pub inventory:Inventory,pub parent_indices:Vec<usize>,pub parent_inventory_sha256:String,pub parent_learning_sha256:String}
pub(super) fn extend(parent:&Inventory,learning:&Learning,new_raw:&[String])->R<Extension>{
 need(learning.status==Status::ReadyConditional&&!learning.raw_survivors.is_empty()&&parent.families.len()<3,"unready/oversized parent")?;
 let first=parent.families.first().and_then(|f|f.frames.first()).ok_or("parent frame missing")?;
 let source=inventory(&[new_raw.to_vec()],&parent.members,&first.root.concepts,&parent.registry_pin)?;
 let mut fam=parent.families.clone();let last=source.families.into_iter().next().ok_or("new family missing")?;
 // Root ID only, not registry/program identity, must be disjoint across families.
 let mut last=last;for fr in &mut last.frames{fr.root.id=format!("raw-f{}-c{}",fam.len(),fr.cut_index);}
 let mut hs=vec![];let mut links=vec![];
 for i in &learning.raw_survivors{let h=parent.hypotheses.get(*i).ok_or("parent raw index")?;
  for(fi,f)in last.frames.iter().enumerate(){let mut new=BTreeSet::new();for ss in &last.spans{for s in match_pattern(&last.cuts[f.cut_index].pattern,ss).ok_or("new family cover")?{if !h.aliases.iter().any(|(x,_)|x==&s.surface){new.insert(s.surface);}}}
   let ns=new.into_iter().collect::<Vec<_>>();need(ns.len()+h.aliases.len()<=8,"extension alias census")?;
   for c in cart(&vec![parent.members.len();ns.len()])?{let mut aliases=h.aliases.clone();aliases.extend(ns.iter().cloned().zip(c.iter().map(|j|parent.members[*j].clone())));aliases.sort();
    for mi in 0..f.roles.models.len(){need(hs.len()<MAX_HYPOTHESES,"extension raw cap")?;let mut fidx=h.frame_indices.clone();fidx.push(fi);let mut midx=h.model_indices.clone();midx.push(mi);hs.push(Hypothesis{frame_indices:fidx,aliases:aliases.clone(),model_indices:midx});links.push(*i);}
   }
  }
 }
 fam.push(last);
 Ok(Extension{inventory:Inventory{families:fam,members:parent.members.clone(),registry_pin:parent.registry_pin.clone(),hypotheses:hs},parent_indices:links,parent_inventory_sha256:sha(parent)?,parent_learning_sha256:sha(learning)?})
}
#[derive(Clone,Debug,Serialize)]
pub(super) struct QueryRow{pub raw_index:usize,pub family_index:Option<usize>,pub frame_index:Option<usize>,pub model_index:Option<usize>,pub span_bindings:Vec<Span>,pub alias_slots:Vec<TypedId>,pub cell_index:Option<usize>,pub truth:Truth,pub refusal:Option<&'static str>}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Query{pub text:String,pub spans:Vec<Span>,pub rows:Vec<QueryRow>,pub cells:Vec<Cell>,pub status:&'static str,pub answer:Option<bool>,pub proof_work:usize,pub world_commitment:bool}
/// All family matches, no caller-supplied family ID, retain raw model rows.
/// Out-of-grammar spans and absent/ambiguous aliases cannot be hidden behind a
/// ready model with another compatible pattern. Prior parser receipt/census and
/// Book generation validation are separate adapter obligations.
pub(super) fn query<F>(inv:&Inventory,learning:&Learning,text:&str,scene:&Scene,g:&str,project:F)->R<Query>
where F:Fn(&Root,&Model,&Experiment)->R<Value>{
 let mut q=Query{text:text.into(),spans:vec![],rows:vec![],cells:vec![],status:"abstain_unactivated",answer:None,proof_work:0,world_commitment:false};
 if learning.status!=Status::ReadyConditional{return Ok(q)}
 let Ok(s)=spans(text)else{q.status="abstain_outside_closed_grammar";return Ok(q)};q.spans=s;
 validate_scenes(inv,std::slice::from_ref(scene),false)?;
 let mut lookup=BTreeMap::new();
 for i in &learning.raw_survivors{let h=inv.hypotheses.get(*i).ok_or("query raw survivor index")?;let mut any=false;
  for(fi,f)in inv.families.iter().enumerate(){let frame=&f.frames[h.frame_indices[fi]];let Some(raw)=match_pattern(&f.cuts[frame.cut_index].pattern,&q.spans)else{continue};any=true;
   let mut row=QueryRow{raw_index:*i,family_index:Some(fi),frame_index:Some(h.frame_indices[fi]),model_index:Some(h.model_indices[fi]),span_bindings:raw,alias_slots:vec![],cell_index:None,truth:Truth::Unknown,refusal:Some("unresolved_alias")};
   if let Some((frame,m,slots,_))=binding(inv,h,fi,&q.spans)?{
    let key=cell_key(0,m,&slots);let idx=if let Some(j)=lookup.get(&key){*j}else{need(q.cells.len()<MAX_CELLS,"query proof cap")?;let(t,req,a)=evaluate_cell(&frame.root,m,&slots,scene,g,&project,&mut q.proof_work)?;
     let j=q.cells.len();lookup.insert(key.clone(),j);q.cells.push(Cell{key,first_family:fi,first_frame_index:h.frame_indices[fi],first_model_index:h.model_indices[fi],first_slots:slots.clone(),truth:t,request:req,finite_receipt:a});j};
    row.alias_slots=slots;row.cell_index=Some(idx);row.truth=q.cells[idx].truth;row.refusal=None;
   }q.rows.push(row);
  }
  if !any{q.rows.push(QueryRow{raw_index:*i,family_index:None,frame_index:None,model_index:None,span_bindings:vec![],alias_slots:vec![],cell_index:None,truth:Truth::Unknown,refusal:Some("no_compatible_complete_scaffold")});}
 }
 let truth=q.rows.iter().map(|r|r.truth).collect::<BTreeSet<_>>();let picks=q.cells.iter().map(|c|c.finite_receipt["status"].as_str().unwrap_or("unknown")).collect::<BTreeSet<_>>();
 q.status=if picks.contains("abstain_conflicting_evidence"){"abstain_conflicting_evidence"}else if picks.contains("abstain_incomplete_domain"){"abstain_incomplete_scope"}else if q.rows.iter().any(|r|r.refusal.is_some()){ "abstain_unresolved_raw_binding" }else if truth.len()>1{"abstain_model_disagreement_or_unknown"}else if truth.contains(&Truth::Unknown)||truth.is_empty(){"abstain_unresolved_evidence"}else{q.answer=known(*truth.iter().next().unwrap());"conditional_consensus"};
 Ok(q)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn authored_complete_cartesian_and_native_typed_cells(){
  let input:Value=serde_json::from_str(include_str!("A12-RAW-AUTHORED-UNIT-FIXTURE.json")).unwrap();
  let raw:Vec<Vec<String>>=serde_json::from_value(input["raw"].clone()).unwrap();let members:Vec<TypedId>=serde_json::from_value(input["members"].clone()).unwrap();
  let concepts:Vec<Concept>=serde_json::from_value(input["concepts"].clone()).unwrap();let rp=input["registry_pin"].as_str().unwrap();
  let scenes:Vec<Scene>=serde_json::from_value(input["scenes"].clone()).unwrap();let pool:Vec<PoolRow>=serde_json::from_value(input["pool"].clone()).unwrap();
  let inv=inventory(&raw,&members,&concepts,rp).unwrap();assert_eq!(inv.hypotheses.len(),1728);assert_eq!(inv.families.iter().map(|f|f.cuts.len()).sum::<usize>(),21);
  let project=|r:&Root,m:&Model,e:&Experiment|super::super::a12_role_store::ir_request(r,m,e).map_err(|e|e.to_string());
  let t=table(&inv,&scenes,&pool,&"a".repeat(64),project).unwrap();assert_eq!(t.cells.len(),288);assert_eq!(t.reference_work,110592);
  assert_eq!(sha(&t.raw_refs).unwrap(),input["summary"]["ref_table_sha256"].as_str().unwrap());assert_eq!(sha(&t.cells.iter().map(|c|known(c.truth).unwrap()).collect::<Vec<_>>()).unwrap(),input["summary"]["cell_truths_sha256"].as_str().unwrap());
  let mut history=vec![];let ok=vec![true;pool.len()];
  for (i,h) in input["history"].as_array().unwrap().iter().enumerate(){let j=h[0].as_u64().unwrap() as usize;let label=h[1].as_bool();let prior=replay(&t,&history,&ok).unwrap();assert_eq!(prior.next,Some(j));
   history.push(Measurement{id:format!("teacher-{i}"),pool_index:j,label,supersedes:None,teacher_sha256:sha(&h).unwrap(),pool_sha256:t.pool_sha256.clone(),scene_sha256:t.scene_sha256.clone(),inventory_sha256:t.inventory_sha256.clone()});}
  let l=replay(&t,&history,&ok).unwrap();assert_eq!(l.status,Status::ReadyConditional);assert_eq!(l.raw_survivors,vec![1244]);assert_eq!(l.prefix_counts,vec![1728,864,474,210,114,46,23,11,5,3,2,1]);
  let q=query(&inv,&l,"Néva follows Oren.",&scenes[0],&"a".repeat(64),project).unwrap();assert_eq!(q.rows.len(),1);assert_eq!(q.spans[0].end_byte,5);assert!(q.answer.is_some());
  let q=query(&inv,&l,"Zev follows Oren.",&scenes[0],&"a".repeat(64),project).unwrap();assert_eq!(q.answer,None);assert_eq!(q.status,"abstain_unresolved_raw_binding");
  let mut revised=history.clone();let last=history.last().unwrap();let mut correction=last.clone();correction.id="correction".into();correction.supersedes=Some(last.id.clone());correction.teacher_sha256="b".repeat(64);correction.label=last.label.map(|v|!v);revised.push(correction);assert_ne!(replay(&t,&revised,&ok).unwrap().raw_survivors,l.raw_survivors);
  let e=extend(&inv,&l,&["Néva is followed by Oren.".into(),"Oren is followed by Tali.".into(),"Tali is followed by Néva.".into(),"Oren is followed by Oren.".into()]).unwrap();assert_eq!(e.inventory.hypotheses.len(),8);assert_eq!(e.parent_indices,vec![1244;8]);
 }
}
