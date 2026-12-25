//! Read-only Grafeo committed-record equality and exact append delta auditor.
//! Use only a verified public parent snapshot and its authored derived copy.
//! Pass baseline DB, derived DB, and a private output file path.
use grafeo::GrafeoDB;
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},error::Error,path::Path};
type Res<T>=Result<T,Box<dyn Error>>;
#[derive(Serialize,Deserialize,PartialEq,Eq,Debug,Clone)]
struct Record{kind:String,value:Value,links:BTreeMap<String,String>}
fn hash(book:&BTreeMap<String,Record>)->Res<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(book)?)))}
fn read(path:&Path)->Res<(BTreeMap<String,Record>,BTreeMap<String,String>,usize)>{
    let db=GrafeoDB::open_read_only(path)?;
    let session=db.session();
    let mut batches:BTreeMap<String,BTreeMap<String,Record>>=BTreeMap::new();
    let mut ids:BTreeMap<String,i64>=BTreeMap::new();
    let mut raw_payloads:BTreeMap<String,String>=BTreeMap::new();
    for row in session.execute("MATCH (c:IdeaCommit)-[:COMMITS]->(b:IdeaBatch)-[:CONTAINS]->(r:IdeaRecord) RETURN b.digest,r.key,r.payload,id(r)")?.into_rows(){
        let d=row[0].as_str().ok_or("missing batch digest")?;
        let key=row[1].as_str().ok_or("missing key")?;
        let raw=row[2].as_str().ok_or("missing payload")?;
        let id=row[3].as_int64().ok_or("missing ID")?;
        if let Some(old)=ids.insert(key.to_owned(),id){if old!=id{return Err("duplicate committed record key".into())}}
        if let Some(old)=raw_payloads.insert(key.to_owned(),raw.to_owned()){if old!=raw{return Err("conflicting raw record payload".into())}}
        let record:Record=serde_json::from_str(raw)?;
        if let Some(old)=batches.entry(d.to_owned()).or_default().insert(key.to_owned(),record.clone()){if old!=record{return Err("conflicting record".into())}}
    }
    let mut book=BTreeMap::new();
    for (digest,b) in batches{
        if hash(&b)?!=digest{return Err("batch digest mismatch".into())}
        for(k,r)in b{if let Some(old)=book.insert(k,r.clone()){if old!=r{return Err("conflicting committed payload".into())}}}
    }
    let physical_rows=session.execute("MATCH (r:IdeaRecord) RETURN r.key,id(r)")?.into_rows();
    let physical:BTreeMap<String,i64>=physical_rows.iter().map(|row|Ok((row[0].as_str().ok_or("physical key")?.to_owned(),row[1].as_int64().ok_or("physical id")?))).collect::<Res<_>>()?;
    if physical.len()!=physical_rows.len()||physical!=ids{return Err("uncommitted/duplicate physical record".into())}
    let mut expected=BTreeSet::new();
    for(k,r)in &book{
        for(t,target)in &r.links{expected.insert((ids[k],t.clone(),*ids.get(target).ok_or("dangling link")?));}
    }
    let mut actual=BTreeSet::new();
    for row in session.execute("MATCH (n:IdeaRecord)-[e]->(r:IdeaRecord) RETURN id(n),type(e),id(r)")?.into_rows(){actual.insert((row[0].as_int64().ok_or("edge origin")?,row[1].as_str().ok_or("edge type")?.to_owned(),row[2].as_int64().ok_or("edge target")?));}
    if expected!=actual{return Err("physical provenance link mismatch".into())}
    Ok((book,raw_payloads,actual.len()))
}
fn main()->Res<()>{
    let args:Vec<_>=std::env::args_os().skip(1).collect();
    if args.len()!=3{return Err("usage: public_snapshot_diff BASE_DB NEW_DB PRIVATE_OUTPUT".into())}
    let out=Path::new(&args[2]);
    if out.exists(){return Err("refusing overwrite".into())}
    let (a,ar,ae)=read(Path::new(&args[0]))?;let (b,br,be)=read(Path::new(&args[1]))?;
    let old_count=a.len();
    let base_hash=hash(&a)?;let new_hash=hash(&b)?;
    if old_count!=2293||base_hash!="1aefcc740211fd7489ae0f8279f6055a538ef0234465ef5efe91fcd9dbba8181"{return Err("not exact reviewed public v7h base".into())}
    if b.len()!=2329{return Err("new committed count mismatch".into())}
    for(k,r)in &a{if b.get(k)!=Some(r)||br.get(k)!=ar.get(k){return Err("public baseline raw/typed payload removed/changed".into())}}
    let added:BTreeMap<_,_>=b.iter().filter(|(k,_)|!a.contains_key(*k)).map(|(k,r)|(k.clone(),r.clone())).collect();
    let mut kinds=BTreeMap::new();
    for r in added.values(){*kinds.entry(r.kind.clone()).or_insert(0usize)+=1;}
    if added.len()!=36||kinds!=BTreeMap::from([("IdeaProceduralAcquisitionInquiry".into(),2),("IdeaProceduralAcquisitionObservation".into(),29),("IdeaProceduralAcquisitionPolicy".into(),2),("IdeaReusableProcedureDefinition".into(),3)]){return Err("unexpected record delta".into())}
    let receipt=json!({"base":{"records":old_count,"logical_sha256":base_hash,"physical_record_count":old_count,"provenance_edges":ae},"final":{"records":b.len(),"logical_sha256":new_hash,"physical_record_count":b.len(),"provenance_edges":be},"all_prior_committed_payloads_equal":true,"all_prior_committed_raw_payload_bytes_equal":true,"all_physical_record_nodes_committed":true,"all_provenance_edges_exact":true,"added_record_count":added.len(),"added_record_kinds":kinds,"added_records":added});
    std::fs::write(out,serde_json::to_vec_pretty(&receipt)?)?;
    println!("Verified exact 2,293 prior committed payloads; 36 new records, no uncommitted nodes; all physical provenance links match");
    Ok(())
}
