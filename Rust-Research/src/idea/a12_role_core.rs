//! Bounded ordered-role acquisition against independently projected evidence.
//! Pure core, no Store, source fetch, lexical scoring or world authentication.
//! Actual adapter must authenticate all scope/registry/teacher pins before calling.
use std::collections::{BTreeMap,BTreeSet};

pub(crate) const MAX_RAW:usize=4096;
pub(crate) const MAX_POOL:usize=256;
pub(crate) const MAX_HISTORY:usize=64;
pub(crate) const MAX_WORK:usize=250_000;
type R<T>=Result<T,String>;
fn need(x:bool,e:&str)->R<()>{if x{Ok(())}else{Err(e.into())}}
fn id(x:&str)->bool{!x.is_empty()&&x.len()<=64&&x.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'||b==b'.')}
fn pin(x:&str)->bool{x.len()==64&&x.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TypedId{pub(crate) sort:String,pub(crate) id:String}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Role{pub(crate) id:String,pub(crate) sort:String}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Kind{Direct,Event}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Concept{pub(crate) id:String,pub(crate) definition_pin:String,pub(crate) roles:Vec<Role>,pub(crate) kind:Kind}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Token{Literal(String),Slot(usize)}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Root{pub(crate) id:String,pub(crate) registry_pin:String,pub(crate) frame_pin:String,pub(crate) frame:Vec<Token>,pub(crate) slot_sorts:Vec<String>,pub(crate) concepts:Vec<Concept>}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Program{Direct,SameEvent,PooledRoles}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Model{pub(crate) concept:String,pub(crate) definition_pin:String,pub(crate) program:Program,pub(crate) ordered_slots:Vec<usize>}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize)]
pub(crate) struct Alternative{pub(crate) concept:String,pub(crate) program:Program,pub(crate) ordered_slots:Vec<usize>,pub(crate) rejection:Option<&'static str>}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize)]
pub(crate) struct Inventory{pub(crate) alternatives:Vec<Alternative>,pub(crate) models:Vec<Model>}
fn permute(a:&mut Vec<usize>,left:&mut Vec<usize>,out:&mut Vec<Vec<usize>>){if left.is_empty(){out.push(a.clone());return}for i in 0..left.len(){let x=left.remove(i);a.push(x);permute(a,left,out);a.pop();left.insert(i,x);}}
fn validate_root(root:&Root)->R<()>{
 need(id(&root.id)&&pin(&root.registry_pin)&&pin(&root.frame_pin),"root/registry/frame pin")?;
 let n=root.slot_sorts.len();need((1..=4).contains(&n)&&root.slot_sorts.iter().all(|x|id(x)),"slot sort/arity")?;
 need(!root.frame.is_empty()&&root.frame.len()<=32,"frame token bound")?;
 let mut seen=BTreeSet::new();let mut literals=0usize;
 for t in &root.frame{match t{Token::Literal(x)=>{need(!x.is_empty()&&x.len()<=64,"invalid literal")?;literals+=1},Token::Slot(i)=>{need(*i<n&&seen.insert(*i),"missing/duplicate raw slot")?;}}}
 need(seen.len()==n&&literals>0,"frame must have all distinct slots and scaffold")?;
 // Slot index is first appearance order, never a semantic role order.
 let seq=root.frame.iter().filter_map(|x|if let Token::Slot(i)=x{Some(*i)}else{None}).collect::<Vec<_>>();need(seq==(0..n).collect::<Vec<_>>(),"raw slot index order")?;
 need(!root.concepts.is_empty()&&root.concepts.len()<=16,"concept registry census")?;
 let mut ids=BTreeSet::new();for c in &root.concepts{need(id(&c.id)&&pin(&c.definition_pin)&&ids.insert(&c.id)&&!c.roles.is_empty()&&c.roles.len()<=4,"concept pin/identity/arity")?;let mut r=BTreeSet::new();for x in &c.roles{need(id(&x.id)&&id(&x.sort)&&r.insert(&x.id),"role identity/sort")?;}}
 Ok(())
}
pub(crate) fn enumerate(root:&Root)->R<Inventory>{
 validate_root(root)?;let mut perms=vec![];permute(&mut vec![],&mut (0..root.slot_sorts.len()).collect(),&mut perms);
 let mut alternatives=vec![];let mut models=vec![];
 // Exact registry order, raw identity never quotient/dedupe by table.
 for c in &root.concepts{let programs=match c.kind{Kind::Direct=>vec![Program::Direct],Kind::Event=>vec![Program::SameEvent,Program::PooledRoles]};
 for p in programs{for ordered in &perms{
  need(alternatives.len()<MAX_RAW,"raw inventory cap")?;
  let reject=if c.roles.len()!=ordered.len(){Some("arity_mismatch")}else if c.roles.iter().zip(ordered).any(|(r,i)|r.sort!=root.slot_sorts[*i]){Some("sort_mismatch")}else{None};
  alternatives.push(Alternative{concept:c.id.clone(),program:p,ordered_slots:ordered.clone(),rejection:reject});
  if reject.is_none(){models.push(Model{concept:c.id.clone(),definition_pin:c.definition_pin.clone(),program:p,ordered_slots:ordered.clone()})}
 }}}
 Ok(Inventory{alternatives,models})
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScopePin{pub(crate) ledger:String,pub(crate) world:String,pub(crate) extent:String,pub(crate) revision:u64,pub(crate) artifact_sha256:String,pub(crate) revision_sha256:String}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Key{Direct{concept:String,args:Vec<TypedId>},EventRole{concept:String,event:String,position:usize,member:TypedId}}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Fact{pub(crate) key:Key,pub(crate) truth:bool,pub(crate) witness_sha256:String,pub(crate) complete_negative:bool}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EventDomain{pub(crate) concept:String,pub(crate) event_ids:Vec<String>,pub(crate) complete:bool,pub(crate) coverage_sha256:String}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Domain{pub(crate) sort:String,pub(crate) members:Vec<String>,pub(crate) complete:bool,pub(crate) coverage_sha256:String}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scene{pub(crate) scope:ScopePin,pub(crate) registry_pin:String,pub(crate) domains:Vec<Domain>,pub(crate) event_domains:Vec<EventDomain>,pub(crate) facts:Vec<Fact>}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Experiment{pub(crate) id:String,pub(crate) scene:Scene,pub(crate) slots:Vec<TypedId>}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,serde::Serialize)]
pub(crate) enum Truth{False,True,Unknown}
impl Truth{fn known(self)->Option<bool>{match self{Self::True=>Some(true),Self::False=>Some(false),_=>None}}}
struct Meter(usize);impl Meter{fn tick(&mut self,n:usize)->R<()>{self.0=self.0.checked_add(n).ok_or("work overflow")?;need(self.0<=MAX_WORK,"aggregate work cap")}}
struct Checked<'a>{scene:&'a Scene,facts:BTreeMap<&'a Key,&'a Fact>,conflict:bool,incomplete:bool}
fn check_scope(p:&ScopePin)->R<()>{need(id(&p.ledger)&&id(&p.world)&&id(&p.extent)&&pin(&p.artifact_sha256)&&pin(&p.revision_sha256),"scope identity/pin")}
fn concept<'a>(root:&'a Root,id:&str)->R<&'a Concept>{root.concepts.iter().find(|c|c.id==id).ok_or("unregistered concept".into())}
fn checked<'a>(root:&Root,ex:&'a Experiment,m:&mut Meter)->R<Checked<'a>>{
 need(id(&ex.id)&&ex.scene.registry_pin==root.registry_pin&&ex.slots.len()==root.slot_sorts.len(),"experiment registry or slot census")?;check_scope(&ex.scene.scope)?;
 let s=&ex.scene;need(!s.domains.is_empty()&&s.domains.len()<=4&&s.event_domains.len()<=16&&s.facts.len()<=4096,"scene domain/fact census")?;
 let mut domains=BTreeMap::new();let mut incomplete=false;
 for d in &s.domains{m.tick(1+d.members.len())?;need(id(&d.sort)&&d.members.len()<=4&&d.members.iter().all(|x|id(x))&&d.members.iter().collect::<BTreeSet<_>>().len()==d.members.len()&&pin(&d.coverage_sha256)&&domains.insert(&d.sort,d).is_none(),"typed domain census")?;incomplete|=!d.complete;}
 let member=|t:&TypedId|domains.get(&t.sort).is_some_and(|d|d.members.contains(&t.id));
 need(root.concepts.iter().all(|c|c.roles.iter().all(|r|domains.contains_key(&r.sort))),"concept sort missing")?;
 for (t,sort) in ex.slots.iter().zip(&root.slot_sorts){need(&t.sort==sort&&member(t),"slot identity/sort not in domain")?;}
 let mut events=BTreeMap::new();
 for e in &s.event_domains{m.tick(1+e.event_ids.len())?;need(concept(root,&e.concept)?.kind==Kind::Event&&e.event_ids.len()<=4&&e.event_ids.iter().all(|x|id(x))&&e.event_ids.iter().collect::<BTreeSet<_>>().len()==e.event_ids.len()&&pin(&e.coverage_sha256)&&events.insert(&e.concept,e).is_none(),"event domain identity/census")?;incomplete|=!e.complete;}
 need(root.concepts.iter().filter(|c|c.kind==Kind::Event).all(|c|events.contains_key(&c.id)),"event inventory absent")?;
 let mut facts=BTreeMap::new();let mut seen=BTreeSet::new();let mut conflict=false;
 for f in &s.facts{m.tick(1)?;need(pin(&f.witness_sha256)&&(!f.truth)==f.complete_negative,"physical polarity/coverage pin")?;
 match &f.key{
  Key::Direct{concept:id,args}=>{let c=concept(root,id)?;need(c.kind==Kind::Direct&&args.len()==c.roles.len()&&args.iter().zip(&c.roles).all(|(t,r)|t.sort==r.sort&&member(t)),"direct tuple signature/order")?;}
  Key::EventRole{concept:id,event,position,member:t}=>{let c=concept(root,id)?;need(c.kind==Kind::Event&&events.get(id).is_some_and(|e|e.event_ids.contains(event))&&c.roles.get(*position).is_some_and(|r|r.sort==t.sort)&&member(t),"event identity/role/sort")?;}
 }
 need(seen.insert((&f.key,f.truth)),"duplicate fact polarity")?;
 if facts.insert(&f.key,f).is_some_and(|p|p.truth!=f.truth){conflict=true;}
 }
 Ok(Checked{scene:s,facts,conflict,incomplete})
}
fn fact(c:&Checked,key:&Key,m:&mut Meter)->R<Truth>{m.tick(1)?;Ok(match c.facts.get(key){Some(f)if f.truth=>Truth::True,Some(_)=>Truth::False,None=>Truth::Unknown})}
fn and(values:impl IntoIterator<Item=Truth>)->Truth{let mut unknown=false;for v in values{match v{Truth::False=>return Truth::False,Truth::Unknown=>unknown=true,_=>()}}if unknown{Truth::Unknown}else{Truth::True}}
fn or(values:impl IntoIterator<Item=Truth>)->Truth{let mut unknown=false;for v in values{match v{Truth::True=>return Truth::True,Truth::Unknown=>unknown=true,_=>()}}if unknown{Truth::Unknown}else{Truth::False}}
fn interpret(c:&Checked,model:&Model,slots:&[TypedId],m:&mut Meter)->R<Truth>{
 m.tick(1)?;if c.conflict||c.incomplete{return Ok(Truth::Unknown)}
 let args=model.ordered_slots.iter().map(|i|slots[*i].clone()).collect::<Vec<_>>();
 if model.program==Program::Direct{return fact(c,&Key::Direct{concept:model.concept.clone(),args},m)}
 let e=c.scene.event_domains.iter().find(|x|x.concept==model.concept).ok_or("event domain absent")?;
 // Materialize all event-role facts before evaluating quantifier ordering;
 // missing role means Unknown, not implicit negative or pooling identity.
 let mut cells=vec![];for event in &e.event_ids{let mut row=vec![];for(i,t)in args.iter().enumerate(){row.push(fact(c,&Key::EventRole{concept:model.concept.clone(),event:event.clone(),position:i,member:t.clone()},m)?)}cells.push(row);}
 Ok(if model.program==Program::SameEvent{or(cells.iter().map(|x|and(x.iter().copied())))}else{and((0..args.len()).map(|i|or(cells.iter().map(|row|row[i]))))})
}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Measurement{pub(crate) id:String,pub(crate) experiment:usize,pub(crate) scope:ScopePin,pub(crate) label:Option<bool>,pub(crate) teacher_sha256:String,pub(crate) supersedes:Option<String>}
#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize)]
pub(crate) enum Status{Learning,ReadyConditional,Unresolved,Contradicted}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize)]
pub(crate) struct Learning{pub(crate) inventory:Inventory,pub(crate) survivors:Vec<usize>,pub(crate) behavior_classes:usize,pub(crate) next:Option<usize>,pub(crate) effective:Vec<(usize,Option<bool>)>,pub(crate) status:Status,pub(crate) work:usize}
fn view(vecs:&[Vec<Truth>],effective:&BTreeMap<usize,Measurement>,m:&mut Meter)->R<(Vec<usize>,usize,Option<usize>,Status)>{
 let mut alive=vec![];for(i,v)in vecs.iter().enumerate(){m.tick(1+effective.len())?;if effective.iter().all(|(j,e)|e.label.is_none()||v[*j].known().is_none()||v[*j].known()==e.label){alive.push(i)}}
 if alive.is_empty(){return Ok((alive,0,None,Status::Contradicted))}
 let n=vecs[0].len();let mut classes=BTreeSet::new();for i in &alive{m.tick(n)?;classes.insert(vecs[*i].as_slice());}
 let mut best=(0,None);for j in 0..n{if effective.contains_key(&j){continue}let(mut yes,mut no)=(0,0);for v in &classes{m.tick(1)?;match v[j]{Truth::True=>yes+=1,Truth::False=>no+=1,_=>()}}let score=yes.min(no);if score>best.0{best=(score,Some(j))}}
 let both=[false,true].iter().all(|b|effective.values().any(|e|e.label==Some(*b)));
 // A one-class version space reached with only one measured polarity
 // still needs an independent confirming counter-polarity observation.
 // No discrimination score here; deterministic first unmeasured agreement
 // witness. Unknown labels never count as a polarity.
 if best.1.is_none()&&!both {
  for wanted in [false,true]{
   if effective.values().any(|e|e.label==Some(wanted)){continue}
   for j in 0..n{if effective.contains_key(&j){continue}m.tick(classes.len())?;
    if classes.iter().all(|v|v[j].known()==Some(wanted)){best.1=Some(j);break}
   }if best.1.is_some(){break}
  }
 }
 // No unknown cells in surviving complete pool, one exact behavior class,
 // measured both polarities. Raw identity alternatives still preserved.
 let complete=classes.iter().all(|v|v.iter().all(|x|*x!=Truth::Unknown));m.tick(classes.len()*n)?;
 let status=if best.1.is_some(){Status::Learning}else if both&&classes.len()==1&&complete{Status::ReadyConditional}else{Status::Unresolved};
 Ok((alive,classes.len(),best.1,status))
}
pub(crate) fn replay(root:&Root,pool:&[Experiment],history:&[Measurement])->R<Learning>{
 let inv=enumerate(root)?;need(!pool.is_empty()&&pool.len()<=MAX_POOL&&history.len()<=MAX_HISTORY,"pool/history bound")?;
 need(!inv.models.is_empty(),"no typed compatible models")?;
 let mut m=Meter(0);let mut ids=BTreeSet::new();let mut locators=BTreeSet::new();let mut cs=vec![];
 for ex in pool{need(ids.insert(&ex.id)&&locators.insert((&ex.scene.scope,&ex.slots)),"duplicate experiment identity/scope tuple")?;cs.push(checked(root,ex,&mut m)?);}
 let mut vecs=vec![];for model in &inv.models{let mut v=vec![];for(c,ex)in cs.iter().zip(pool){v.push(interpret(c,model,&ex.slots,&mut m)?)}vecs.push(v);}
 let mut effective=BTreeMap::<usize,Measurement>::new();let mut teacher_ids=BTreeSet::new();
 for e in history{
  need(id(&e.id)&&pin(&e.teacher_sha256)&&teacher_ids.insert(&e.id)&&e.experiment<pool.len()&&e.scope==pool[e.experiment].scene.scope,"history provenance/scope/identity")?;
  // Conflicted/incomplete scene never valid Boolean teacher evidence.
  need(e.label.is_none()||(!cs[e.experiment].conflict&&!cs[e.experiment].incomplete),"Boolean feedback from invalid evidence scope")?;
  if let Some(old)=effective.get(&e.experiment){need(e.supersedes.as_ref()==Some(&old.id)&&e.teacher_sha256!=old.teacher_sha256,"correction requires exact current predecessor and new teacher pin")?;}
  else{let(_,_,next,_)=view(&vecs,&effective,&mut m)?;need(e.supersedes.is_none()&&next==Some(e.experiment),"measurement not selected")?;}
  effective.insert(e.experiment,e.clone());
 }
 let(survivors,behavior_classes,next,status)=view(&vecs,&effective,&mut m)?;
 Ok(Learning{inventory:inv,survivors,behavior_classes,next,effective:effective.into_iter().map(|(i,e)|(i,e.label)).collect(),status,work:m.0})
}
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize)]
pub(crate) struct Prediction{pub(crate) alternatives:Vec<(usize,Truth)>,pub(crate) answer:Option<bool>,pub(crate) status:&'static str,pub(crate) work:usize}
/// Caller must supply the fresh replay of exact committed root/pool/history,
/// not a caller-chosen survivor list; actual adapter owns current-generation pins.
pub(crate) fn predict(root:&Root,pool:&[Experiment],history:&[Measurement],query:&Experiment)->R<Prediction>{
 let l=replay(root,pool,history)?;
 if l.status!=Status::ReadyConditional{return Ok(Prediction{alternatives:vec![],answer:None,status:"abstain_unactivated",work:l.work})}
 let mut m=Meter(l.work);let c=checked(root,query,&mut m)?;let mut a=vec![];
 for i in l.survivors{a.push((i,interpret(&c,&l.inventory.models[i],&query.slots,&mut m)?));}
 let choices=a.iter().map(|x|x.1).collect::<BTreeSet<_>>();let answer=if choices.len()==1{choices.iter().next().and_then(|x|x.known())}else{None};
 Ok(Prediction{alternatives:a,answer,status:if c.conflict{"abstain_conflicting_evidence"}else if c.incomplete{"abstain_incomplete_scope"}else if answer.is_none(){"abstain_ambiguous_or_unknown"}else{"conditional_consensus"},work:m.0})
}

#[cfg(test)]mod tests{
 use super::*;
 fn h(c:char)->String{c.to_string().repeat(64)}
 fn t(x:&str)->TypedId{TypedId{sort:"entity".into(),id:x.into()}}
 fn c(name:&str,kind:Kind)->Concept{Concept{id:name.into(),definition_pin:h('b'),kind,roles:(0..3).map(|i|Role{id:format!("r{i}"),sort:"entity".into()}).collect()}}
 fn root(concepts:Vec<Concept>)->Root{Root{id:"root".into(),registry_pin:h('c'),frame_pin:h('d'),frame:vec![Token::Slot(0),Token::Literal("vex".into()),Token::Slot(1),Token::Literal("tow".into()),Token::Slot(2)],slot_sorts:vec!["entity".into();3],concepts}}
 fn scope(i:usize)->ScopePin{ScopePin{ledger:format!("ledger{i}"),world:"world".into(),extent:"extent".into(),revision:0,artifact_sha256:h('a'),revision_sha256:h('b')}}
 fn members()->Vec<TypedId>{["a","b","c"].into_iter().map(t).collect()}
 fn domains()->Vec<Domain>{vec![Domain{sort:"entity".into(),members:vec!["a".into(),"b".into(),"c".into()],complete:true,coverage_sha256:h('f')}]}
 fn factrow(key:Key,truth:bool)->Fact{Fact{key,truth,witness_sha256:h('e'),complete_negative:!truth}}
 fn direct(i:usize,reg:&Root,targets:&[Vec<TypedId>])->Experiment{
  let mut facts=vec![];for (ci,c) in reg.concepts.iter().enumerate(){for a in members(){for b in members(){for d in members(){let args=vec![a.clone(),b.clone(),d];let truth=args==targets[ci];facts.push(factrow(Key::Direct{concept:c.id.clone(),args},truth));}}}}
  Experiment{id:format!("e{i}"),scene:Scene{scope:scope(i),registry_pin:reg.registry_pin.clone(),domains:domains(),event_domains:vec![],facts},slots:members()}
 }
 fn event(i:usize,reg:&Root,slots:Vec<TypedId>,events:&[Vec<TypedId>])->Experiment{
  let mut facts=vec![];let c=&reg.concepts[0];let ids=(0..events.len()).map(|i|format!("event{i}")).collect::<Vec<_>>();
  for(e,ev)in ids.iter().zip(events){for role in 0..3{for member in members(){let truth=member==ev[role];facts.push(factrow(Key::EventRole{concept:c.id.clone(),event:e.clone(),position:role,member},truth));}}}
  Experiment{id:format!("e{i}"),scene:Scene{scope:scope(i),registry_pin:reg.registry_pin.clone(),domains:domains(),event_domains:vec![EventDomain{concept:c.id.clone(),event_ids:ids,complete:true,coverage_sha256:h('f')}],facts},slots}
 }
 fn permutation_rows()->Vec<Vec<TypedId>>{vec![vec![t("a"),t("b"),t("c")],vec![t("a"),t("c"),t("b")],vec![t("b"),t("a"),t("c")],vec![t("b"),t("c"),t("a")],vec![t("c"),t("a"),t("b")],vec![t("c"),t("b"),t("a")]]}
 fn teach(root:&Root,pool:&[Experiment],oracle:impl Fn(usize)->bool)->Vec<Measurement>{
  let mut history=vec![];for _ in 0..64{let l=replay(root,pool,&history).unwrap();match l.next{
   None=>return history,Some(j)=>{history.push(Measurement{id:format!("m{}",history.len()),experiment:j,scope:pool[j].scene.scope.clone(),label:Some(oracle(j)),teacher_sha256:h('1'),supersedes:None})}}}
  panic!("active cap")
 }
 #[test]fn direct_order_and_opaque_meaning(){
  let r=root(vec![c("concept0",Kind::Direct),c("concept1",Kind::Direct)]);
  let perms=permutation_rows();let pool=perms.iter().enumerate().map(|(i,a)|direct(i,&r,&[a.clone(),a.clone()])).collect::<Vec<_>>();
  // Independent teacher direct table: choose role tuple C,A,B.
  let history=teach(&r,&pool,|i|i==4);assert_eq!(history.iter().map(|e|(e.experiment,e.label.unwrap())).collect::<Vec<_>>(),vec![(0,false),(1,false),(2,false),(3,false),(4,true)]);let l=replay(&r,&pool,&history).unwrap();assert_eq!(l.survivors,vec![4,10]);
  assert_eq!(l.inventory.alternatives.len(),12);assert_eq!(l.inventory.models.len(),12);
  assert_eq!(l.survivors.len(),2);assert_eq!(l.behavior_classes,1);assert_eq!(l.status,Status::ReadyConditional);
  assert!(l.survivors.iter().all(|i|l.inventory.models[*i].ordered_slots==vec![2,0,1]));
  assert_eq!(predict(&r,&pool,&history,&pool[4]).unwrap().answer,Some(true));
  let held=direct(12,&r,&[perms[4].clone(),perms[5].clone()]);
  let q=predict(&r,&pool,&history,&held).unwrap();assert_eq!(q.answer,None);assert_eq!(q.alternatives.len(),2);assert_eq!(q.status,"abstain_ambiguous_or_unknown");
  // Unknown cell of one otherwise agreeing concept must block authority.
  let mut held=direct(13,&r,&[perms[4].clone(),perms[4].clone()]);
  held.scene.facts.retain(|f|f.key!=Key::Direct{concept:"concept0".into(),args:perms[4].clone()});
  assert_eq!(predict(&r,&pool,&history,&held).unwrap().answer,None);
 }
 #[test]fn event_same_not_pooled(){
  let r=root(vec![c("opaque",Kind::Event)]);let perms=permutation_rows();
  let mut pool=perms.iter().enumerate().map(|(i,a)|event(i,&r,members(),&[a.clone()])).collect::<Vec<_>>();
  // Repeated raw referents; role sets collectively match [A,B,A], no common event.
  pool.push(event(6,&r,vec![t("a"),t("b"),t("a")],&[vec![t("a"),t("a"),t("b")],vec![t("b"),t("b"),t("a")]]));
  let history=teach(&r,&pool,|i|i==0);assert_eq!(history.iter().map(|e|(e.experiment,e.label.unwrap())).collect::<Vec<_>>(),vec![(6,false),(0,true)]);let l=replay(&r,&pool,&history).unwrap();assert_eq!(l.survivors,vec![0]);
  assert_eq!(l.status,Status::ReadyConditional);assert_eq!(l.survivors.len(),1);
  let model=&l.inventory.models[l.survivors[0]];assert_eq!(model.program,Program::SameEvent);assert_eq!(model.ordered_slots,vec![0,1,2]);
  assert_eq!(predict(&r,&pool,&history,&pool[6]).unwrap().answer,Some(false));
  let mut unknown=pool[6].clone();unknown.scene.facts.retain(|f|f.truth);
  assert_eq!(predict(&r,&pool,&history,&unknown).unwrap().answer,None);
  let mut conflict=pool[6].clone();let f=conflict.scene.facts[0].clone();conflict.scene.facts.push(factrow(f.key,!f.truth));
  let q=predict(&r,&pool,&history,&conflict).unwrap();assert_eq!(q.answer,None);assert_eq!(q.status,"abstain_conflicting_evidence");
 }
 #[test]fn correction_and_stale_scope(){
  let r=root(vec![c("direct",Kind::Direct)]);let perms=permutation_rows();
  let pool=perms.iter().enumerate().map(|(i,a)|direct(i,&r,&[a.clone()])).collect::<Vec<_>>();
  let mut hst=teach(&r,&pool,|i|i==0);assert_eq!(replay(&r,&pool,&hst).unwrap().status,Status::ReadyConditional);
  let prior=hst.iter().find(|e|e.label==Some(true)).unwrap().clone();
  let mut ch=prior.clone();ch.id="revision".into();ch.teacher_sha256=h('2');ch.supersedes=Some(prior.id.clone());ch.label=Some(false);
  hst.push(ch);assert_ne!(replay(&r,&pool,&hst).unwrap().status,Status::ReadyConditional);
  assert_eq!(predict(&r,&pool,&hst,&pool[0]).unwrap().answer,None);
  let mut stale=pool.clone();stale[prior.experiment].scene.scope.revision+=1;assert!(replay(&r,&stale,&hst).is_err());
 }
 #[test]fn type_and_arity_rejected_alternatives(){
  let mut wrong=c("wrong",Kind::Direct);wrong.roles[1].sort="place".into();
  let mut arity=c("arity",Kind::Direct);arity.roles.pop();
  let r=root(vec![c("okay",Kind::Direct),wrong,arity]);
  let inv=enumerate(&r).unwrap();assert_eq!(inv.alternatives.len(),18);assert_eq!(inv.models.len(),6);
  assert_eq!(inv.alternatives.iter().filter(|x|x.rejection==Some("sort_mismatch")).count(),6);
  assert_eq!(inv.alternatives.iter().filter(|x|x.rejection==Some("arity_mismatch")).count(),6);
 }
 #[test]fn exhaustive_event_oracle(){
  let r=root(vec![c("opaque",Kind::Event)]);let inv=enumerate(&r).unwrap();
  let same=inv.models.iter().find(|m|m.program==Program::SameEvent&&m.ordered_slots==vec![0,1,2]).unwrap();
  let pooled=inv.models.iter().find(|m|m.program==Program::PooledRoles&&m.ordered_slots==vec![0,1,2]).unwrap();
  let mut triples=vec![];for a in ["a","b"]{for b in ["a","b"]{for d in ["a","b"]{triples.push(vec![t(a),t(b),t(d)]);}}}
  let mut bits=String::new();for e0 in &triples{for e1 in &triples{for args in &triples{
   let ex=event(0,&r,args.clone(),&[e0.clone(),e1.clone()]);let mut meter=Meter(0);let scene=checked(&r,&ex,&mut meter).unwrap();
   for p in [same,pooled]{bits.push(if interpret(&scene,p,&ex.slots,&mut meter).unwrap()==Truth::True{'1'}else{'0'});}
  }}}
  assert_eq!(bits,include_str!("AUTHORED-EVENT-BITS.txt").trim());assert_eq!(bits.len(),1024);assert_eq!(bits.chars().filter(|x|*x=='1').count(),336);
 }
 #[test]fn unknown_label_never_prunes_and_invalid_boolean_scope(){
  let r=root(vec![c("direct",Kind::Direct)]);let perms=permutation_rows();
  let pool=perms.iter().enumerate().map(|(i,a)|direct(i,&r,&[a.clone()])).collect::<Vec<_>>();
  let initial=replay(&r,&pool,&[]).unwrap();let j=initial.next.unwrap();let hst=vec![Measurement{id:"unknown".into(),experiment:j,scope:pool[j].scene.scope.clone(),label:None,teacher_sha256:h('1'),supersedes:None}];
  let state=replay(&r,&pool,&hst).unwrap();assert_eq!(state.survivors,initial.survivors);assert_ne!(state.next,initial.next);
  let mut incomplete=pool.clone();incomplete[j].scene.domains[0].complete=false;
  let mut bad=hst;bad[0].label=Some(true);assert!(replay(&r,&incomplete,&bad).is_err());
 }
}

// Additive adapter-only access to the exact existing interpreter; no new
// semantics or alternative candidate path. Caller applies its own work cap.
pub(crate) fn adapter_truth(root:&Root,model:&Model,ex:&Experiment)->R<(Truth,usize)>{
 let mut m=Meter(0);let c=checked(root,ex,&mut m)?;
 Ok((interpret(&c,model,&ex.slots,&mut m)?,m.0))
}
