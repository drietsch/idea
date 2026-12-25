//! A7i document-local reference inquiry over actual A7f roleset mentions.
//! No spelling, role, pronoun, or class implies identity. Explicit caller
//! attestations are separate from claimed passages, preserved, challengeable,
//! and usable only in this exact document snapshot. All world facts stay unset.
use super::{Book,Record,Res,Store,rec,sha,valid_id};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
const SCHEMA:&str="idea-a7i-document-local-reference-v1";
const MAX_MENTIONS:usize=512;
const MAX_OBSERVATIONS:usize=512;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Feedback{target:String,candidate:String,same:bool,attestation:String,#[serde(default)]supersedes:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Observation{ordinal:usize,document:String,document_digest:String,feedback:Feedback,source_kind:String,world_commitment:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Step{observation:String,from:String,to:String,same:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Witness{schema:String,document:String,document_digest:String,ledger_digest:String,target:String,candidate:String,relation:String,steps:Vec<Step>,world_commitment:bool}
fn root(doc:&str)->String{format!("role-reference:{doc}")}
fn obs_key(doc:&str,i:usize)->String{format!("{}:observation:{i:08}",root(doc))}
fn root_record(doc:&str,digest:&str)->Record{
    rec("IdeaRoleReferenceInquiry",json!({"schema":SCHEMA,"document":doc,"document_digest":digest,"caller_attestations_only":true,"exhaustive_candidate_set":false,"world_commitment":false}),&[("PASSAGE",&format!("role-document:{doc}"))])
}
fn obs_record(o:&Observation)->Res<Record>{
    let r=root(&o.document);let f=&o.feedback;let mut links=vec![("IN_REFERENCE_INQUIRY",r.as_str()),("TARGET_MENTION",f.target.as_str()),("CANDIDATE_MENTION",f.candidate.as_str())];
    if let Some(s)=f.supersedes.as_ref(){links.push(("SUPERSEDES",s));}
    if o.ordinal>0{let prev=obs_key(&o.document,o.ordinal-1);links.push(("PREVIOUS",&prev));return Ok(rec("IdeaRoleReferenceObservation",serde_json::to_value(o)?,&links));}
    Ok(rec("IdeaRoleReferenceObservation",serde_json::to_value(o)?,&links))
}
fn offset(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or("invalid source offset")?.try_into()?)}
fn mention_map(doc:&str,snap:&Value)->Res<BTreeMap<String,Value>>{
    let text=snap["source"]["text"].as_str().ok_or("missing document text")?;
    if snap["document"]!=doc || snap["world_commitment"]!=false{return Err("invalid reference document snapshot".into())}
    let mut m=BTreeMap::new();let prefix=format!("role-document:{doc}:sentence:");
    for value in snap["mentions"].as_array().ok_or("missing role document mentions")?{
        let id=value["id"].as_str().ok_or("mention id")?;
        if !id.starts_with(&prefix)||value["identity_resolved"]!=false||value["world_commitment"]!=false{return Err("not an unresolved exact local mention".into())}
        for k in ["phrase","head"] {let p=&value[k];let a=offset(p,"start_byte")?;let b=offset(p,"end_byte")?;if p["source"]!=doc||a>=b||text.get(a..b)!=p["surface"].as_str(){return Err("mention geometry mismatch".into())}}
        let p=&value["phrase"];let h=&value["head"];
        if offset(h,"start_byte")?<offset(p,"start_byte")?||offset(h,"end_byte")?>offset(p,"end_byte")?{return Err("head outside phrase".into())}
        let mut types=BTreeSet::new();for e in snap["events"].as_array().ok_or("events array")?{
            for a in e["arguments"].as_array().ok_or("arguments array")?{if a["mention"]==id{types.insert(a["nominal_upos"].as_str().ok_or("nominal category")?.to_owned());}}
        }
        if types.is_empty(){return Err("unlinked local mention".into())}
        let mut mention=value.clone();mention["candidate_nominal_categories"]=json!(types);
        if m.insert(id.to_owned(),mention).is_some(){return Err("duplicate local mention".into())}
    }
    if m.len()>MAX_MENTIONS{return Err("reference document mention budget exceeded".into())}
    Ok(m)
}
fn check_feedback(doc:&str,mentions:&BTreeMap<String,Value>,obs:&[Observation],active:&BTreeSet<usize>,f:&Feedback)->Res<()> {
    if f.target==f.candidate||!mentions.contains_key(&f.target)||!mentions.contains_key(&f.candidate){return Err("feedback requires two distinct document-local mention IDs".into())}
    if f.attestation.trim().is_empty()||f.attestation.len()>2048||f.attestation.chars().any(|c|c.is_control()&&!c.is_whitespace()){return Err("nonempty caller-attested reference explanation required".into())}
    if let Some(prior)=f.supersedes.as_ref(){
        let (i,o)=obs.iter().enumerate().find(|(i,_)|obs_key(doc,*i)==*prior).ok_or("unknown superseded reference observation")?;
        if !active.contains(&i)||o.feedback.target!=f.target||o.feedback.candidate!=f.candidate{return Err("only an active observation of the exact same ordered mention pair can be revised".into())}
    }
    Ok(())
}
#[derive(Clone)]
struct Graph{doc:String,digest:String,ledger_digest:String,mentions:BTreeMap<String,Value>,obs:Vec<Observation>,active:BTreeSet<usize>,adj:BTreeMap<String,Vec<(String,usize)>>,components:BTreeMap<String,String>,negative_index:BTreeMap<(String,String),Vec<usize>>,conflicts:BTreeSet<String>}
fn path(adj:&BTreeMap<String,Vec<(String,usize)>>,start:&str,end:&str)->Option<Vec<(String,String,usize)>>{
    if start==end{return Some(vec![])}
    let mut q=VecDeque::from([start.to_owned()]);let mut seen=BTreeSet::from([start.to_owned()]);let mut predecessor=BTreeMap::<String,(String,usize)>::new();
    while let Some(u)=q.pop_front(){for (v,i) in adj.get(&u).into_iter().flatten(){if !seen.insert(v.clone()){continue}predecessor.insert(v.clone(),(u.clone(),*i));if v==end{
        let mut p=vec![];let mut cursor=end.to_owned();while cursor!=start{let (before,n)=predecessor.get(&cursor)?.clone();p.push((before.clone(),cursor,n));cursor=before;}p.reverse();return Some(p)
    }q.push_back(v.clone());}}
    None
}
fn component(adj:&BTreeMap<String,Vec<(String,usize)>>,start:&str)->BTreeSet<String>{
    let mut q=vec![start.to_owned()];let mut set=BTreeSet::new();while let Some(u)=q.pop(){if !set.insert(u.clone()){continue}for (v,_) in adj.get(&u).into_iter().flatten(){q.push(v.clone());}}set
}
impl Graph{
    fn construct(doc:&str,digest:&str,mentions:BTreeMap<String,Value>,obs:Vec<Observation>)->Res<Self>{
        if obs.len()>MAX_OBSERVATIONS{return Err("reference ledger observation budget".into())}
        let mut active=BTreeSet::new();
        for (i,o) in obs.iter().enumerate(){
            if o.ordinal!=i||o.document!=doc||o.document_digest!=digest||o.source_kind!="caller_attested_local_reference"||o.world_commitment{return Err("reference observation not bound to exact document".into())}
            check_feedback(doc,&mentions,&obs[..i],&active,&o.feedback)?;
            if let Some(prior)=o.feedback.supersedes.as_ref(){let prev=(0..i).find(|j|obs_key(doc,*j)==*prior).ok_or("prior observation missing")?;active.remove(&prev);}
            active.insert(i);
        }
        let mut adj:BTreeMap<String,Vec<(String,usize)>>=BTreeMap::new();let mut neg=vec![];
        for i in &active{let f=&obs[*i].feedback;if f.same{adj.entry(f.target.clone()).or_default().push((f.candidate.clone(),*i));adj.entry(f.candidate.clone()).or_default().push((f.target.clone(),*i));}else{neg.push(*i)}}
        for rows in adj.values_mut(){rows.sort();}
        let mut components=BTreeMap::<String,String>::new();
        for k in mentions.keys(){if components.contains_key(k){continue}let closure=component(&adj,k);let representative=closure.iter().next().ok_or("empty reference component")?.clone();for m in closure{components.insert(m,representative.clone());}}
        let mut conflicts=BTreeSet::new();let mut negative_index=BTreeMap::<(String,String),Vec<usize>>::new();
        for n in neg{let f=&obs[n].feedback;let a=&components[&f.target];let b=&components[&f.candidate];
            if a==b{conflicts.extend(component(&adj,&f.target));}
            else{let key=if a<b{(a.clone(),b.clone())}else{(b.clone(),a.clone())};negative_index.entry(key).or_default().push(n);}}
        let ledger_digest=sha(&obs)?;
        Ok(Self{doc:doc.into(),digest:digest.into(),ledger_digest,mentions,obs,active,adj,components,negative_index,conflicts})
    }
    fn witness(&self,target:&str,candidate:&str)->Res<Option<Witness>>{
        if !self.mentions.contains_key(target)||!self.mentions.contains_key(candidate)||target==candidate{return Err("query requires distinct document-local mentions".into())}
        if self.conflicts.contains(target)||self.conflicts.contains(candidate){return Ok(None)}
        let a=&self.components[target];let b=&self.components[candidate];
        let (rel,edges)=if a==b{("same",path(&self.adj,target,candidate).ok_or("identity component path missing")?)}else{
            let key=if a<b{(a.clone(),b.clone())}else{(b.clone(),a.clone())};
            let Some(n)=self.negative_index.get(&key).and_then(|v|v.first()).copied() else{return Ok(None)};
            let f=&self.obs[n].feedback;let (x,y)=if &self.components[&f.target]==a{(&f.target,&f.candidate)}else{(&f.candidate,&f.target)};
            let mut left=path(&self.adj,target,x).ok_or("distinct reference first path missing")?;
            left.push((x.clone(),y.clone(),n));left.extend(path(&self.adj,y,candidate).ok_or("distinct reference second path missing")?);("different",left)
        };
        let steps=edges.into_iter().map(|(from,to,i)|Step{observation:obs_key(&self.doc,i),from,to,same:self.obs[i].feedback.same}).collect();
        Ok(Some(Witness{schema:SCHEMA.into(),document:self.doc.clone(),document_digest:self.digest.clone(),ledger_digest:self.ledger_digest.clone(),target:target.into(),candidate:candidate.into(),relation:rel.into(),steps,world_commitment:false}))
    }
    // Independently validate a supplied witness, not by regenerating the
    // preferred path. It must traverse only current active evidence, connect
    // the exact endpoints, and contain exactly one inequality for a
    // different-identity proof. No latent truth beyond the caller attestation.
    fn verify(&self,w:&Witness)->Res<()> {
        if w.schema!=SCHEMA||w.document!=self.doc||w.document_digest!=self.digest||w.ledger_digest!=self.ledger_digest||w.world_commitment||w.target==w.candidate
            ||!self.mentions.contains_key(&w.target)||!self.mentions.contains_key(&w.candidate)||w.steps.is_empty()||w.steps.len()>MAX_OBSERVATIONS||self.conflicts.contains(&w.target)||self.conflicts.contains(&w.candidate){return Err("stale, invalid or conflicted local reference witness".into())}
        let mut at=w.target.as_str();let mut different=0usize;let mut seen=BTreeSet::from([at]);
        for s in &w.steps{
            let n=self.active.iter().find(|i|obs_key(&self.doc,**i)==s.observation).ok_or("witness uses inactive/missing observation")?;
            let f=&self.obs[*n].feedback;
            if at!=s.from||!seen.insert(&s.to)||self.conflicts.contains(&s.to)||s.same!=f.same||!((s.from==f.target&&s.to==f.candidate)||(s.from==f.candidate&&s.to==f.target)){return Err("invalid witness path/edge".into())}
            if !s.same{different+=1}at=&s.to;
        }
        if at!=w.candidate||!matches!((w.relation.as_str(),different),("same",0)|("different",1)){return Err("witness relation/endpoints mismatch".into())}
        Ok(())
    }
    fn pair(&self,target:&str,candidate:&str)->Res<Value>{
        let witness=self.witness(target,candidate)?;
        if let Some(w)=witness.as_ref(){self.verify(w)?;}
        let conflict=self.conflicts.contains(target)||self.conflicts.contains(candidate);
        let status=if conflict{"conflicting_reference_evidence"}else{match witness.as_ref().map(|w|w.relation.as_str()){Some("same")=>"supported_same_reference",Some("different")=>"supported_distinct_reference",_=>"unresolved_reference"}};
        Ok(json!({"status":status,"document":self.doc,"target":self.mentions[target],"candidate":self.mentions[candidate],"witness":witness,
            "attestation_evidence":witness.as_ref().map(|w|w.steps.iter().filter_map(|s|self.obs.iter().find(|o|obs_key(&self.doc,o.ordinal)==s.observation)).collect::<Vec<_>>()),
            "global_identity_inferred":false,"world_commitment":false}))
    }
    fn status(&self,target:&str)->Res<Value>{
        let t=self.mentions.get(target).ok_or("unknown target mention")?;let start=offset(&t["phrase"],"start_byte")?;
        let mut earlier=self.mentions.iter().filter(|(k,m)|k.as_str()!=target&&offset(&m["phrase"],"end_byte").is_ok_and(|e|e<=start)).collect::<Vec<_>>();
        earlier.sort_by_key(|(_,m)|offset(&m["phrase"],"start_byte").unwrap_or(0));
        let mut candidates=vec![];let target_head=t["head"]["surface"].as_str().ok_or("missing target head")?;
        for (k,v) in earlier{let p=self.pair(target,k)?;let head=v["head"]["surface"].as_str().ok_or("missing earlier mention head")?;
            candidates.push(json!({"mention":k,"span":v["phrase"],"head":v["head"],"candidate_nominal_categories":v["candidate_nominal_categories"],
                "same_surface_hint":head.eq_ignore_ascii_case(target_head),"status":p["status"],"witness":p["witness"]}));
        }
        let local_class=component(&self.adj,target);let state=if self.conflicts.contains(target){"conflicting_reference_evidence"}else if local_class.len()>1{"supported_local_identity"}else{"unresolved_reference"};
        let active_observations=self.active.iter().map(|i|json!({"id":obs_key(&self.doc,*i),"record":self.obs[*i]})).collect::<Vec<_>>();
        Ok(json!({"status":state,"document":self.doc,"document_digest":self.digest,"ledger_digest":self.ledger_digest,"target":t,"prior_mentions":candidates,
            "local_equivalence_class":if state=="supported_local_identity"{json!(local_class)}else{Value::Null},"active_observations":active_observations,"historical_observations":self.obs.len(),
            "conflicted_mentions":self.conflicts,"exhaustive":false,"world_commitment":false,"note":"Attested local identity only. Same spelling, number, grammatical role, candidate recency and a sole remaining candidate never prove identity."}))
    }
    fn next(&self,target:&str)->Res<Value>{
        let s=self.status(target)?;
        if s["status"]!="unresolved_reference"{return Ok(json!({"status":"no_identity_question","reason":s["status"],"world_commitment":false}))}
        // Attention, not learned weights: an answer about a known alias
        // component can distinguish every explicitly linked earlier mention
        // in that component. Surface equality and recency break ties only.
        let mut best:Option<((usize,bool,usize),String,BTreeSet<String>)>=None;
        let unresolved=s["prior_mentions"].as_array().ok_or("prior mentions")?.iter().filter(|x|x["status"]=="unresolved_reference").collect::<Vec<_>>();
        let available=unresolved.iter().filter_map(|v|v["mention"].as_str()).collect::<BTreeSet<_>>();
        for u in unresolved{let k=u["mention"].as_str().ok_or("candidate id")?;let class=component(&self.adj,k);let group: BTreeSet<_>=class.into_iter().filter(|m|available.contains(m.as_str())).collect();
            let rank=(group.len(),u["same_surface_hint"].as_bool().unwrap_or(false),offset(&u["span"],"start_byte")?);
            if best.as_ref().is_none_or(|(r,_,_)|rank>*r){best=Some((rank,k.into(),group));}
        }
        let Some((rank,candidate,group))=best else{return Ok(json!({"status":"no_distinguishing_prior_mention","target":s["target"],"exhaustive":false,"world_commitment":false,"note":"The antecedent may be new, outside the document, or missing from the raw decoder."}))};
        Ok(json!({"status":"ask_reference_confirmation","document":self.doc,"target":self.mentions[target],"candidate":self.mentions[&candidate],"affected_prior_mention_ids":group,
            "distinguishable_prior_mentions":rank.0,"question":format!("Do the exact mentions '{}' at byte {} and '{}' at byte {} refer to the same entity in this passage?",s["target"]["phrase"]["surface"].as_str().unwrap_or(""),offset(&s["target"]["phrase"],"start_byte")?,self.mentions[&candidate]["phrase"]["surface"].as_str().unwrap_or(""),offset(&self.mentions[&candidate]["phrase"],"start_byte")?),
            "attention":"largest already attested alias group; same surface and recency only tie-break","world_commitment":false}))
    }
}
impl Store{
    fn role_ref_graph(&self,doc:&str)->Res<Graph>{
        valid_id(doc)?;let snap=self.role_document_view(doc)?;let digest=sha(&snap)?;let mentions=mention_map(doc,&snap)?;let r=root(doc);let prefix=format!("{r}:observation:");
        let mut obs=vec![];for(k,record)in self.book.iter().filter(|(k,_)|k.starts_with(&prefix)){
            let o:Observation=serde_json::from_value(record.value.clone())?;if k!=&obs_key(doc,obs.len())||record!=&obs_record(&o)?{return Err("reference observation graph mismatch".into())}obs.push(o)
        }
        if self.book.get(&r).is_some_and(|x|x!=&root_record(doc,&digest))||(!obs.is_empty()&&!self.book.contains_key(&r)){return Err("reference inquiry document binding mismatch".into())}
        Graph::construct(doc,&digest,mentions,obs)
    }
    pub fn role_reference_status(&self,doc:&str,target:&str)->Res<Value>{self.role_ref_graph(doc)?.status(target)}
    pub fn role_reference_next(&self,doc:&str,target:&str)->Res<Value>{self.role_ref_graph(doc)?.next(target)}
    pub fn role_reference_pair(&self,doc:&str,target:&str,candidate:&str)->Res<Value>{self.role_ref_graph(doc)?.pair(target,candidate)}
    pub fn role_reference_feedback(&mut self,doc:&str,request:Value)->Res<Value>{
        let g=self.role_ref_graph(doc)?;if g.obs.len()>=MAX_OBSERVATIONS{return Err("reference observation budget exceeded".into())}
        let f:Feedback=serde_json::from_value(request)?;check_feedback(doc,&g.mentions,&g.obs,&g.active,&f)?;
        let target=f.target.clone();let candidate=f.candidate.clone();let n=g.obs.len();
        let o=Observation{ordinal:n,document:doc.into(),document_digest:g.digest.clone(),feedback:f,source_kind:"caller_attested_local_reference".into(),world_commitment:false};
        // Verify the exact immutable extended ledger before committing the
        // new observation and its physical graph edges atomically.
        let mut observations=g.obs;observations.push(o.clone());let after=Graph::construct(doc,&g.digest,g.mentions,observations)?;
        let b=Book::from([(root(doc),root_record(doc,&g.digest)),(obs_key(doc,n),obs_record(&o)?)]);let appended=self.append(b)?;
        Ok(json!({"records_appended":appended,"observation":obs_key(doc,n),"status":after.status(&target)?,"pair":after.pair(&target,&candidate)?,"world_commitment":false}))
    }
    pub fn role_reference_verify(&self,doc:&str,witness:Value)->Res<Value>{
        let g=self.role_ref_graph(doc)?;let w:Witness=serde_json::from_value(witness)?;
        match g.verify(&w){Ok(())=>Ok(json!({"verified":true,"document":doc,"ledger_digest":g.ledger_digest,"relation":w.relation,"world_commitment":false})),Err(e)=>Ok(json!({"verified":false,"reason":e.to_string(),"world_commitment":false}))}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn fixture()->BTreeMap<String,Value>{["a","b","c","d"].iter().map(|x|(x.to_string(),json!({"id":x}))).collect()}
    fn o(i:usize,a:&str,b:&str,same:bool,prev:Option<String>)->Observation{Observation{ordinal:i,document:"dev".into(),document_digest:"fixture".into(),feedback:Feedback{target:a.into(),candidate:b.into(),same,attestation:"Authored explicitly attested test only.".into(),supersedes:prev},source_kind:"caller_attested_local_reference".into(),world_commitment:false}}
    #[test]fn explicit_equality_transitive_and_conflict_revisions_checked(){
        let mut obs=vec![o(0,"a","b",true,None),o(1,"b","c",true,None),o(2,"c","d",false,None)];
        let g=Graph::construct("dev","fixture",fixture(),obs.clone()).unwrap();
        let eq=g.witness("a","c").unwrap().unwrap();assert_eq!(eq.relation,"same");assert_eq!(eq.steps.len(),2);g.verify(&eq).unwrap();
        let ne=g.witness("a","d").unwrap().unwrap();assert_eq!(ne.relation,"different");assert_eq!(ne.steps.len(),3);g.verify(&ne).unwrap();
        let mut forged=ne.clone();forged.steps[0].same=false;assert!(g.verify(&forged).is_err());
        obs.push(o(3,"a","c",false,None));let conflict=Graph::construct("dev","fixture",fixture(),obs.clone()).unwrap();assert!(conflict.witness("a","c").unwrap().is_none());assert!(conflict.verify(&eq).is_err());
        obs.push(o(4,"a","c",true,Some(obs_key("dev",3))));let revised=Graph::construct("dev","fixture",fixture(),obs.clone()).unwrap();assert!(!revised.active.contains(&3));assert_eq!(revised.obs[3].feedback.same,false);let w=revised.witness("a","c").unwrap().unwrap();revised.verify(&w).unwrap();assert!(revised.verify(&eq).is_err());
        obs.push(o(5,"b","c",false,Some(obs_key("dev",3))));assert!(Graph::construct("dev","fixture",fixture(),obs).is_err());
    }
    #[test]fn open_world_no_auto_resolution_from_single_mention_or_negative(){let g=Graph::construct("dev","fixture",fixture(),vec![o(0,"a","b",false,None),o(1,"a","c",false,None)]).unwrap();assert!(g.witness("a","d").unwrap().is_none());assert_eq!(g.witness("a","b").unwrap().unwrap().relation,"different");}
}
