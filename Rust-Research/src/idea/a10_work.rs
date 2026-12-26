//! A10 request-local immutable-generation work meter. Only the additive read-only
//! question entry point enables it. Existing A9x/y/z callers use exact original
//! functions; no final answer, receipt or cross-generation result is cached.
use serde::Serialize;
use std::{any::Any,cell::RefCell,collections::{BTreeMap,BTreeSet}};
const TRUTH_CAP:usize=250_000;
const HISTORY_CAP:usize=8192;
const PIN_CAP:usize=32*1024*1024;
const QUERY_PROJECTION_CAP:usize=64;
#[derive(Default,Debug,Clone,Copy)]
pub(super) struct Snapshot{pub truth:usize,pub historical:usize,pub projections:usize,pub pin_bytes:usize,pub hits:usize,pub misses:usize,pub blocked:bool}
struct Work{generation:String,ledger:String,world:String,s:Snapshot,visited:BTreeSet<String>,cache:BTreeMap<(String,Vec<u8>),Box<dyn Any>>}
thread_local!{static ACTIVE:RefCell<Option<Work>>=const{RefCell::new(None)};}
pub(super) struct Guard;
impl Drop for Guard{fn drop(&mut self){ACTIVE.with(|c|{c.borrow_mut().take();});}}
pub(super) fn begin(generation:&str,ledger:&str,world:&str)->Result<Guard,String>{
 ACTIVE.with(|c|{let mut b=c.borrow_mut();if b.is_some(){return Err("nested A10 work generation".into())}*b=Some(Work{generation:generation.into(),ledger:ledger.into(),world:world.into(),s:Snapshot::default(),visited:BTreeSet::new(),cache:BTreeMap::new()});Ok(Guard)})
}
// A10b can borrow only the same active immutable generation and exact
// query locator. Never silently reset or borrow a different request budget.
pub(super) fn require_generation(generation:&str,ledger:&str,world:&str)->Result<(),String>{
 ACTIVE.with(|c|{let c=c.borrow();match c.as_ref(){
  Some(w) if !w.s.blocked&&w.generation==generation&&w.ledger==ledger&&w.world==world=>Ok(()),
  _=>Err("A10b missing exact current shared query meter".into()),
 }})
}
pub(super) fn snapshot()->Snapshot{ACTIVE.with(|c|c.borrow().as_ref().map(|w|w.s).unwrap_or_default())}
pub(super) fn is_active()->bool{ACTIVE.with(|c|c.borrow().is_some())}
fn charge(w:&mut Work,n:usize,cap:usize,which:fn(&mut Snapshot)->&mut usize)->Result<(),String>{
 if w.s.blocked{return Err("A10 work_cap_preflight_refusal".into())}
 let v=which(&mut w.s);let Some(next)=v.checked_add(n)else{w.s.blocked=true;return Err("A10 work_cap_preflight_refusal".into())};
 if next>cap{w.s.blocked=true;return Err("A10 work_cap_preflight_refusal".into())}*v=next;Ok(())
}
pub(super) fn truth(n:usize)->Result<(),String>{ACTIVE.with(|c|{if let Some(w)=c.borrow_mut().as_mut(){charge(w,n,TRUTH_CAP,|s|&mut s.truth)}else{Ok(())}})}
pub(super) fn historical(keys:impl IntoIterator<Item=String>)->Result<(),String>{
 ACTIVE.with(|c|{let mut c=c.borrow_mut();let Some(w)=c.as_mut()else{return Ok(())};for k in keys{if !w.visited.contains(&k){charge(w,1,HISTORY_CAP,|s|&mut s.historical)?;w.visited.insert(k);}}Ok(())})
}
pub(super) fn projection(ledger:&str,world:&str,rev:Option<usize>)->Result<(),String>{
 ACTIVE.with(|c|{if let Some(w)=c.borrow_mut().as_mut(){if ledger==w.ledger&&world==w.world&&rev.is_none(){charge(w,1,QUERY_PROJECTION_CAP,|s|&mut s.projections)}else{Ok(())}}else{Ok(())}})
}
/// Exact key (complete serialized typed input and generation), exact value of a
/// verified deterministic proof/scene/training-vector operation. Hash-only,
/// final query answer and receipt caching are expressly forbidden. Failures are
/// not memoized. Retained serialized byte measure includes both key and value.
/// Outside the request scope, simply use the original computation.
pub(super) fn memo<T:Clone+Serialize+'static,K:Serialize>(name:&str,key:&K,compute:impl FnOnce()->Result<T,String>)->Result<T,String>{
 if !is_active(){return compute()}
 let raw=serde_json::to_vec(key).map_err(|e|e.to_string())?;let k=ACTIVE.with(|c|{let c=c.borrow();let w=c.as_ref().unwrap();(format!("{}:{name}",w.generation),raw)});
 let hit=ACTIVE.with(|c|{let mut c=c.borrow_mut();let w=c.as_mut().unwrap();if w.s.blocked{return Err("A10 work_cap_preflight_refusal".to_string())}if let Some(v)=w.cache.get(&k){let v=v.downcast_ref::<T>().ok_or("A10 immutable memo type mismatch")?.clone();w.s.hits+=1;Ok(Some(v))}else{w.s.misses+=1;Ok(None)}})?;
 if let Some(v)=hit{return Ok(v)}
 // Pre-reserve known key bytes before starting any expensive computation.
 let kb=k.0.len().checked_add(k.1.len()).ok_or("A10 cache bytes overflow")?;
 ACTIVE.with(|c|charge(c.borrow_mut().as_mut().unwrap(),kb,PIN_CAP,|s|&mut s.pin_bytes))?;
 let value=compute()?;
 let bytes=serde_json::to_vec(&value).map_err(|e|e.to_string())?.len();
 ACTIVE.with(|c|{let mut c=c.borrow_mut();let w=c.as_mut().unwrap();charge(w,bytes,PIN_CAP,|s|&mut s.pin_bytes)?;w.cache.insert(k,Box::new(value.clone()));Ok::<_,String>(())})?;
 Ok(value)
}
pub(super) fn memo_res<T:Clone+Serialize+'static,K:Serialize>(name:&str,key:&K,compute:impl FnOnce()->super::Res<T>)->super::Res<T>{
 if !is_active(){return compute()}
 memo(name,key,||compute().map_err(|e|e.to_string())).map_err(Into::into)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn request_scoped_exact_key_cache_and_meter(){
  let _g=begin("generation-a","l","w").unwrap();
  let a=memo("training",&[1,2],||{truth(10)?;Ok(vec![true])}).unwrap();
  let b=memo("training",&[1,2],||->Result<Vec<bool>,String>{panic!("should reuse exact key")}).unwrap();assert_eq!(a,b);
  let c=memo("training",&[2,1],||{truth(5)?;Ok(vec![false])}).unwrap();assert_ne!(a,c);
  historical(["root".into(),"observation".into(),"root".into()]).unwrap();projection("l","w",None).unwrap();projection("l","w",Some(1)).unwrap();
  let s=snapshot();assert_eq!((s.truth,s.historical,s.projections,s.hits,s.misses),(15,2,1,1,2));drop(_g);
  let _g=begin("generation-b","l","w").unwrap();assert_eq!(snapshot().truth,0);assert_eq!(memo("training",&[1,2],||{truth(2)?;Ok(vec![false])}).unwrap(),vec![false]);assert_eq!(snapshot().truth,2);
 }
 #[test]fn cap_refuses_before_new_computation_and_no_partial_authority(){
  let _g=begin("g","a","b").unwrap();truth(TRUTH_CAP).unwrap();assert!(truth(1).is_err());assert!(snapshot().blocked);assert_eq!(snapshot().truth,TRUTH_CAP);assert!(memo("any",&1,||Ok(1)).is_err());
 }
}
