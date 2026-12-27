//! Prospective exact necessary-commitment complement core; not activated in
//! the measured A13c route. No weights, owner assumptions, open-port parent
//! invention or syntax authority. Original full star/owner matcher remains
//! mandatory for every selected placement. A separate direct scanner verifies
//! complete selected and omitted sets relative to the authenticated inventory.
use serde::{Serialize,Deserialize};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};

const MAX_WORK:usize=8_000_000;
const MAX_PLACEMENTS:usize=4096;
const MAX_COMPONENTS:usize=16;
const MAX_MAPPED:usize=4;
type Res<T>=Result<T,String>;
fn need(ok:bool,reason:&str)->Res<()>{if ok{Ok(())}else{Err(reason.to_owned())}}
fn sha(x:&impl Serialize)->Res<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(x).map_err(|e|e.to_string())?)))}
#[derive(Clone,Debug)]
pub(super) struct Work{used:usize,cap:usize}
impl Work{
 pub(super) fn new(cap:usize)->Res<Self>{need(cap>0&&cap<=MAX_WORK,"invalid_work_cap")?;Ok(Self{used:0,cap})}
 pub(super) fn used(&self)->usize{self.used}
 fn charge(&mut self,n:usize)->Res<()>{let next=self.used.checked_add(n).ok_or("work_overflow")?;need(next<=self.cap,"resource:structural_work_limit")?;self.used=next;Ok(())}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct PlacementObligations{
 pub(super) mapping:Vec<usize>,
 pub(super) classes:Vec<String>,
 /// None means open/uncommitted; Some((None,"root")) is explicit root; Some
 /// ((Some(head),relation)) is explicit consumed internal edge. The head
 /// class is already required by its mapped vertex. No open edge evidence.
 pub(super) explicit:Vec<Option<(Option<usize>,String)>>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct CompleteTree{
 pub(super) classes:Vec<String>,
 pub(super) parents:Vec<Option<usize>>,
 pub(super) relations:Vec<String>,
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
enum Atom{Class(usize,String),Incoming(usize,Option<usize>,String)}
fn valid_id(x:&str)->bool{!x.is_empty()&&x.len()<=256&&!x.chars().any(char::is_control)}
fn shape(p:&PlacementObligations,n:usize)->Res<()>{
 let k=p.mapping.len();
 need((1..=MAX_COMPONENTS).contains(&n)&&(1..=MAX_MAPPED).contains(&k)&&p.classes.len()==k&&p.explicit.len()==k&&p.mapping.iter().all(|i|*i<n)&&p.mapping.windows(2).all(|a|a[0]<a[1])&&p.classes.iter().all(|c|valid_id(c)),"invalid_placement_inventory")?;
 for (i,e) in p.explicit.iter().enumerate(){if let Some((head,r))=e{
  need(valid_id(r)&&match head{None=>r=="root",Some(head)=>*head!=p.mapping[i]&&p.mapping.contains(head)&&r!="root"},"invalid_explicit_parent_contract")?;
 }}
 Ok(())
}
fn tree_shape(t:&CompleteTree)->Res<usize>{
 let n=t.classes.len();need((1..=MAX_COMPONENTS).contains(&n)&&t.parents.len()==n&&t.relations.len()==n&&t.classes.iter().all(|c|valid_id(c)),"invalid_tree_denominator")?;
 let roots=t.parents.iter().enumerate().filter_map(|(i,p)|p.is_none().then_some(i)).collect::<Vec<_>>();need(roots.len()==1,"invalid_root_denominator")?;
 let root=roots[0];
 for (i,e) in t.parents.iter().enumerate(){need(valid_id(&t.relations[i])&&match e{Some(h)=>*h<n&&*h!=i&&t.relations[i]!="root",None=>t.relations[i]=="root"},"invalid_tree_parent")?;
  let mut at=i;let mut seen=BTreeSet::new();while at!=root{
   need(at<n&&seen.insert(at),"disconnected_or_cyclic_tree")?;at=t.parents[at].ok_or("missing_tree_parent")?;
  }
 }
 Ok(n)
}
#[derive(Clone,Debug)]
pub(super) struct ObligationIndex{n:usize,inventory_sha256:String,required:Vec<usize>,postings:BTreeMap<Atom,Vec<usize>>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Complement{
 pub(super) inventory_sha256:String,pub(super) tree_sha256:String,pub(super) placement_count:usize,
 pub(super) selected:Vec<usize>,pub(super) selected_sha256:String,pub(super) omitted_count:usize,pub(super) omitted_sha256:String,
}
impl ObligationIndex{
 /// The caller must pass the complete exact source-expanded placement list.
 /// No frequency/admission/reusability filter is permitted. Empty universe
 /// is a valid unknown case; every listed placement must be structurally
 /// bounded and every explicit consumed parent must be within its mapping.
 pub(super) fn build(n:usize,placements:&[PlacementObligations],work:&mut Work)->Res<Self>{
  need((1..=MAX_COMPONENTS).contains(&n)&&placements.len()<=MAX_PLACEMENTS,"placement_or_component_cap")?;
  let mut postings=BTreeMap::<Atom,Vec<usize>>::new();let mut required=Vec::new();
  for (id,p) in placements.iter().enumerate(){
   work.charge(1+p.mapping.len()*3)?;shape(p,n)?;
   let mut count=0usize;
   for (i,&pos) in p.mapping.iter().enumerate(){
    postings.entry(Atom::Class(pos,p.classes[i].clone())).or_default().push(id);count+=1;
    if let Some((head,r))=&p.explicit[i]{postings.entry(Atom::Incoming(pos,*head,r.clone())).or_default().push(id);count+=1;}
   }
   required.push(count);
  }
  Ok(Self{n,inventory_sha256:sha(&placements)?,required,postings})
 }
 /// Exact posting cardinalities: a placement is selected iff every required
 /// class/root/consumed edge atom is satisfied. Categorical proof work is
 /// charged to structural-work; no full placement matcher is run here.
 pub(super) fn propose(&self,tree:&CompleteTree,work:&mut Work)->Res<Complement>{
  let n=tree_shape(tree)?;need(n==self.n,"tree_inventory_mismatch")?;work.charge(n*n+2*n)?;
  let mut counts=vec![0usize;self.required.len()];
  for i in 0..n{
   for a in [Atom::Class(i,tree.classes[i].clone()),Atom::Incoming(i,tree.parents[i],tree.relations[i].clone())]{
    work.charge(1)?;if let Some(posting)=self.postings.get(&a){work.charge(posting.len())?;for &id in posting{counts[id]+=1;}}
   }
  }
  work.charge(self.required.len())?;
  let(mut selected,mut omitted)=(Vec::new(),Vec::new());
  for (i,(a,b)) in counts.iter().zip(&self.required).enumerate(){need(a<=b,"invalid_posting_multiplicity")?;if a==b{selected.push(i)}else{omitted.push(i)}}
  Ok(Complement{inventory_sha256:self.inventory_sha256.clone(),tree_sha256:sha(tree)?,placement_count:self.required.len(),selected_sha256:sha(&selected)?,selected,omitted_count:omitted.len(),omitted_sha256:sha(&omitted)?})
 }
}
/// Independent complete direct scan: no posting/index calls, no producer count
/// or subset as source of truth. Derive necessary satisfaction directly
/// from every raw mapped class and explicit parent. Independently validate
/// scope, tree/inventory pins, selected membership and full complement. This
/// is a necessary filter only; selected bodies still need full star/owner and
/// explicit-parent covering verification.
pub(super) fn direct_verify(placements:&[PlacementObligations],tree:&CompleteTree,claim:&Complement,work:&mut Work)->Res<()>{
 let n=tree_shape(tree)?;need(placements.len()<=MAX_PLACEMENTS,"placement_cap")?;
 need(claim.inventory_sha256==sha(&placements)?&&claim.tree_sha256==sha(tree)?&&claim.placement_count==placements.len(),"stale_inventory_or_tree")?;
 work.charge(n*n)?;
 let(mut yes,mut no)=(Vec::new(),Vec::new());
 for (id,p) in placements.iter().enumerate(){
  work.charge(1+p.mapping.len()*3)?;shape(p,n)?;
  let all=(0..p.mapping.len()).all(|i|{let pos=p.mapping[i];
   p.classes[i]==tree.classes[pos]&&match &p.explicit[i]{None=>true,Some((parent,relation))=>*parent==tree.parents[pos]&&*relation==tree.relations[pos]}
  });
  if all{yes.push(id)}else{no.push(id)}
 }
 need(yes==claim.selected&&sha(&yes)?==claim.selected_sha256&&no.len()==claim.omitted_count&&sha(&no)?==claim.omitted_sha256&&yes.len()+no.len()==placements.len(),"exact_omission_complement_mismatch")
}

#[cfg(test)]
mod tests{
 use super::*;
 type RawPlacement=(Vec<usize>,Vec<String>,Vec<(Option<i32>,Option<String>)>);
 type RawTree=(Vec<String>,Vec<i32>,Vec<String>);
 fn class_vectors(n:usize)->Vec<Vec<String>>{let mut out=vec![];for k in 0..2usize.pow(n as u32){out.push((0..n).map(|i|format!("c{}",(k>>(n-i-1))&1)).collect())}out}
 fn raw_placements()->Vec<RawPlacement>{
  fn rec(map:&[usize],cls:&[String],inc:&mut Vec<(Option<i32>,Option<String>)>,out:&mut Vec<RawPlacement>){
   let i=inc.len();if i==map.len(){out.push((map.to_vec(),cls.to_vec(),inc.clone()));return}
   let mut opts=vec![(None,None),(Some(-1),Some("root".into()))];
   for &h in map{if h!=map[i]{for r in ["d0","d1"]{opts.push((Some(h as i32),Some(r.into())));}}}
   for x in opts{inc.push(x);rec(map,cls,inc,out);inc.pop();}
  }
  let maps=[vec![0],vec![1],vec![2],vec![0,1],vec![0,2],vec![1,2],vec![0,1,2]];
  let mut out=vec![];for map in maps{for cls in class_vectors(map.len()){rec(&map,&cls,&mut vec![],&mut out)}}
  out
 }
 fn raw_trees()->Vec<RawTree>{
  // Independent of the Python oracle's Prüfer/BFS generation: enumerate
  // parent tuples and exact rooted reachability, then classes and edge labels.
  let mut out=vec![];
  for root in 0..3{for a in 0..3{for b in 0..3{
   let mut p=vec![-1;3];let other=(0..3).filter(|i|*i!=root).collect::<Vec<_>>();p[other[0]]=a;p[other[1]]=b;
   let rooted=(0..3).all(|i|{let mut at=i;let mut seen=BTreeSet::new();while at!=root{if !seen.insert(at){return false}at=p[at] as usize;}true});
   if !rooted{continue}
   for cls in class_vectors(3){for ar in ["d0","d1"]{for br in ["d0","d1"]{let mut rel=vec!["root".into();3];rel[other[0]]=ar.into();rel[other[1]]=br.into();out.push((cls.clone(),p.clone(),rel));}}}
  }}}
  out.sort();out
 }
 fn pconvert(p:&RawPlacement)->PlacementObligations{PlacementObligations{mapping:p.0.clone(),classes:p.1.clone(),explicit:p.2.iter().map(|(h,r)|h.map(|n|((n>=0).then_some(n as usize),r.clone().unwrap()))).collect()}}
 fn tconvert(t:&RawTree)->CompleteTree{CompleteTree{classes:t.0.clone(),parents:t.1.iter().map(|i|(*i>=0).then_some(*i as usize)).collect(),relations:t.2.clone()}}
 #[test]
 fn a13c_full_frozen_python_complement_oracle_matches_rust(){
  let ps=raw_placements();let ts=raw_trees();assert_eq!(ps.len(),1932);assert_eq!(ts.len(),288);
  assert_eq!(sha(&ps).unwrap(),"f152a194a76e57facc6e154c724a45083bd1572715b21567592248e998060599");
  assert_eq!(sha(&ts).unwrap(),"010fa7ce956259737c28e4a51ba84b55365bb3775a526bf8104f498afdc48f95");
  let specs=ps.iter().map(pconvert).collect::<Vec<_>>();
  let mut producer=Work::new(MAX_WORK).unwrap();let mut checker=Work::new(MAX_WORK).unwrap();
  let ix=ObligationIndex::build(3,&specs,&mut producer).unwrap();let mut rows=vec![];let mut selected=0;let mut omitted=0;
  for t in ts{
   let tree=tconvert(&t);let c=ix.propose(&tree,&mut producer).unwrap();direct_verify(&specs,&tree,&c,&mut checker).unwrap();
   selected+=c.selected.len();omitted+=c.omitted_count;rows.push((t,c.selected.len(),c.selected_sha256,c.omitted_count,c.omitted_sha256));
  }
  assert_eq!((selected,omitted),(5856,550560));assert_eq!(sha(&rows).unwrap(),"d2caa8284cb11954af4ad88a5e36815c9ecf156db98d8a1d08c634672ad7f3e6");
  assert!(producer.used()<=MAX_WORK&&checker.used()<=MAX_WORK);
  println!("frozen exact pairs 556416; indexed work {}, direct checker work {}",producer.used(),checker.used());
 }
 #[test]
 fn a13c_omission_tamper_and_resource_refusal_atomic(){
  let ps=raw_placements();let specs=ps.iter().map(pconvert).collect::<Vec<_>>();let tree=tconvert(&raw_trees()[0]);
  let mut m=Work::new(MAX_WORK).unwrap();let ix=ObligationIndex::build(3,&specs,&mut m).unwrap();let c=ix.propose(&tree,&mut m).unwrap();
  let mut bad=c.clone();bad.selected.pop();bad.selected_sha256=sha(&bad.selected).unwrap();bad.omitted_count+=1;
  assert!(direct_verify(&specs,&tree,&bad,&mut Work::new(MAX_WORK).unwrap()).is_err());
  let mut bad=c.clone();bad.omitted_sha256="bad".into();assert!(direct_verify(&specs,&tree,&bad,&mut Work::new(MAX_WORK).unwrap()).is_err());
  let mut bad=c.clone();bad.inventory_sha256="bad".into();assert!(direct_verify(&specs,&tree,&bad,&mut Work::new(MAX_WORK).unwrap()).is_err());
  let mut tiny=Work::new(1).unwrap();assert_eq!(ix.propose(&tree,&mut tiny).unwrap_err(),"resource:structural_work_limit");assert!(tiny.used()<=1);
  let mut tiny=Work::new(1).unwrap();assert!(ObligationIndex::build(3,&specs,&mut tiny).is_err());assert!(tiny.used()<=1);
  let mut tiny=Work::new(1).unwrap();assert!(direct_verify(&specs,&tree,&c,&mut tiny).is_err());assert!(tiny.used()<=1);
 }
}
