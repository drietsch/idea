//! Complete replayed set operator inventory for a bounded event learner.
//! No operator semantic names are supplied to the learner. Raw equivalent
//! IDs stay separate; nonapplicability is demonstrated with exhaustive
//! counterexamples and included in a whole-inventory evidence commitment.
use super::{Res,Store,Record,sha,a9x_event_core::Operator};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::{Mutex,OnceLock};

// Both existing proof loaders read only these exact graph record namespaces:
// A9j inquiry/observation/policy, and A9l definitions with A9j source pins
// and A9l transitive links. Catalog/grammar is immutable in this process.
// Exact record equality (not just the digest) guards the single cached table.
struct CachedInventory {generation_sha256:String,records:Vec<(String,Record)>,report:Value}
static OPERATOR_TABLE_CACHE:OnceLock<Mutex<Option<CachedInventory>>>=OnceLock::new();


fn collapse(rows:&[(usize,usize,bool)])->Res<(Option<Vec<bool>>,Option<Value>)>{
    if rows.len()!=340{return Err("A9x full finite-domain rows required".into())}
    let mut m=BTreeMap::<(usize,usize), (bool,usize)>::new();let mut conflict=None;
    for (i,&(r,n,b)) in rows.iter().enumerate(){
        if r>4||n>r{return Err("A9x invalid finite world cardinalities".into())}
        if r==0{continue}
        if let Some(&(q,j))=m.get(&(r,n)){
            if q!=b&&conflict.is_none(){conflict=Some(json!({"restrictor_size":r,"intersection_size":n,"first_domain_index":j,"second_domain_index":i,"first_answer":q,"second_answer":b}));}
        }else{m.insert((r,n),(b,i));}
    }
    if m.len()!=14{return Err("A9x complete nonempty-R cardinality inventory required".into())}
    if conflict.is_some(){return Ok((None,conflict))}
    let mut t=Vec::with_capacity(14);for r in 1..=4{for n in 0..=r{t.push(m.get(&(r,n)).ok_or("A9x missing table cell")?.0)}}
    Ok((Some(t),None))
}
impl Store{
    pub fn a9x_procedure_inventory_report(&self)->Res<Value>{
        let records=["procedural-acquisition:","procedure-library:"].into_iter().flat_map(|p|self.book.range(p.to_owned()..).take_while(move |(k,_)|k.starts_with(p))).map(|(k,r)|(k.clone(),r.clone())).collect::<Vec<_>>();
        super::a10_work::historical(records.iter().map(|(k,_)|k.clone()))?;
        let generation=sha(&records)?;
        if super::a10_work::is_active(){return super::a10_work::memo_res("a9x-proof-inventory-v1",&records,||self.a9x_rebuild_operator_inventory(&generation));}
        let cache=OPERATOR_TABLE_CACHE.get_or_init(||Mutex::new(None));
        {
            let guard=cache.lock().map_err(|_|"A9x operator cache unavailable")?;
            if let Some(c)=guard.as_ref(){
                if c.generation_sha256==generation&&c.records==records{
                    let mut r=c.report.clone();r["independent_program_proofs_replayed_this_request"]=json!(false);r["exact_unchanged_record_generation_cache_used"]=json!(true);return Ok(r)
                }
            }
        }
        let report=self.a9x_rebuild_operator_inventory(&generation)?;
        *cache.lock().map_err(|_|"A9x operator cache unavailable")?=Some(CachedInventory{generation_sha256:generation,records,report:report.clone()});
        Ok(report)
    }
    fn a9x_rebuild_operator_inventory(&self,generation:&str)->Res<Value>{
        let inquiries=self.procedure_inquiries()?;let procedures=self.procedure_list()?;
        if inquiries["truncated"]!=false||procedures["truncated"]!=false{return Err("A9x truncated proof-linked operator inventory".into())}
        let is=inquiries["inquiries"].as_array().ok_or("A9x inquiry inventory missing")?;
        let ps=procedures["procedures"].as_array().ok_or("A9x procedure inventory missing")?;
        if inquiries["total_inquiries"].as_u64()!=Some(is.len() as u64)||procedures["total_procedures"].as_u64()!=Some(ps.len() as u64)||is.len()+ps.len()>32{return Err("A9x complete combined inventory bound".into())}
        let mut seen=BTreeSet::new();let mut all=Vec::new();
        for a in is{
            let id=a["inquiry_id"].as_str().ok_or("A9x missing source inquiry id")?;
            let key=format!("a9j:{id}");if !seen.insert(key.clone()){return Err("A9x duplicate operator id".into())}
            if a["current_active"]!=true{
                all.push(json!({"id":key,"source":a,"applicable":false,"reason":"not_current_active"}));continue
            }
            let (proof,rows)=self.a9x_replay_a9j_table(id)?;let (t,c)=collapse(&rows)?;
            all.push(json!({"id":key,"source":a,"applicable":t.is_some(),"table":t,"counterexample":c,"full_domain_sha256":proof,"full_domain_worlds":rows.len(),"reason":if c.is_some(){"depends_on_more_than_restrictor_and_intersection_counts"}else{"finite_count_invariant"}}));
        }
        for a in ps{
            let id=a["procedure_id"].as_str().ok_or("A9x missing procedure id")?;
            let key=format!("a9l:{id}");if !seen.insert(key.clone()){return Err("A9x duplicate operator id".into())}
            if a["signature"]["return_type"]!="bool"||a["current_valid"]!=true{
                all.push(json!({"id":key,"source":a,"applicable":false,"reason":if a["current_valid"]!=true{"not_current_valid"}else{"not_boolean"}}));continue
            }
            let(proof,rows)=self.a9x_replay_a9l_table(id)?;let(t,c)=collapse(&rows)?;
            all.push(json!({"id":key,"source":a,"applicable":t.is_some(),"table":t,"counterexample":c,"full_domain_sha256":proof,"full_domain_worlds":rows.len(),"reason":if c.is_some(){"depends_on_more_than_restrictor_and_intersection_counts"}else{"finite_count_invariant"}}));
        }
        let digest=sha(&(generation,&all))?;
        let mut operators=Vec::new();
        for a in all.iter().filter(|a|a["applicable"]==true){let id=a["id"].as_str().ok_or("A9x missing operator id")?;operators.push(json!({"id":id,"evidence_id":sha(&(digest.as_str(),a))?,"table":a["table"]}));}
        if operators.is_empty(){return Err("A9x empty applicable inventory".into())}
        Ok(json!({"schema":"idea-a9x-current-operator-inventory-v1","inventory_sha256":digest,"dependency_record_generation_sha256":generation,"full_inventory":all,"operators":operators,"complete_inventory_replayed":true,"independent_program_proofs_replayed_this_request":true,"exact_unchanged_record_generation_cache_used":false,"human_semantics_acquired":false,"world_commitment":false}))
    }
    pub(crate) fn a9x_procedure_inventory(&self)->Res<Vec<Operator>>{
        let report=self.a9x_procedure_inventory_report()?;
        report["operators"].as_array().ok_or("A9x operator report malformed")?.iter().map(|o|{
            Ok(Operator{id:o["id"].as_str().ok_or("A9x operator ID")?.into(),evidence_id:o["evidence_id"].as_str().ok_or("A9x operator evidence")?.into(),table:serde_json::from_value(o["table"].clone())?})
        }).collect()
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn full(f:impl Fn(usize,usize,usize)->bool)->Vec<(usize,usize,bool)>{
        let mut v=vec![];for k in 1..=4usize{for code in 0..4usize.pow(k as u32){let mut c=code;let(mut r,mut n,mut ext)=(0,0,0);for _ in 0..k{let b=c%4;c/=4;r+=(b&1!=0)as usize;n+=(b==3)as usize;ext+=(b==2)as usize;}v.push((r,n,f(r,n,ext)))}}v
    }
    #[test]fn exact_count_projection_and_rejection(){
        let(t,c)=collapse(&full(|_,n,_|n==1)).unwrap();assert!(c.is_none());assert_eq!(t.unwrap(),[false,true,false,true,false,false,true,false,false,false,true,false,false,false]);
        let(t,c)=collapse(&full(|_,n,e|n>0&&e>0)).unwrap();assert!(t.is_none());assert!(c.is_some());
        assert!(collapse(&full(|_,_,_|true)[1..]).is_err());
    }
}
