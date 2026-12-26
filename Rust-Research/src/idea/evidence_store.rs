//! A8 durable typed observation ledger. Passage claims never become observations.
//! Source registration and artifact interpretation are caller-attested; this
//! is a provenance checker, not a sensor authenticity or truth oracle.
use super::{Book,Res,Store,rec,sha,valid_id};
use super::evidence::*;
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};

fn base(id:&str)->Res<String>{valid_id(id)?;Ok(format!("evidence:{id}"))}
fn key(base:&str,i:usize)->String{format!("{base}:r:{i:08}")}
fn artifact_key(base:&str,digest:&str)->String{format!("{base}:artifact:{digest}")}
fn digest(payload:&str)->String{format!("{:x}",Sha256::digest(payload.as_bytes()))}
fn root_record()->super::Record{rec("IdeaEvidenceLedger",json!({"schema":"a8-v1","independent_sources_are_caller_attested":true}),&[])}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Artifact{payload:String,digest:String}
impl Artifact{
    fn validate(&self)->Res<()>{
        if self.payload.is_empty()||self.payload.len()>1_048_576||digest(&self.payload)!=self.digest{return Err("artifact digest mismatch or size limit".into())}Ok(())
    }
}
#[derive(Deserialize)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum Mutation{
    Source{source:ObservationSource},
    Observe{observation:Observation,artifact:Artifact},
    Correct{old:RecordId,replacement:Observation,artifact:Artifact,reason:String},
    Passage{document:String,claim:u64},
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Prediction{event:Event,truth:Truth}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct HypothesisSpec{id:String,predictions:Vec<Prediction>}
fn hypotheses(specs:&[HypothesisSpec])->Res<Vec<Hypothesis>>{
    if specs.is_empty()||specs.len()>4096{return Err("invalid hypothesis count".into())}
    let mut ids=BTreeSet::new();
    specs.iter().map(|h|{
        valid_id(&h.id)?;
        if !ids.insert(&h.id)||h.predictions.len()>4096{return Err("duplicate hypothesis or too many predictions".into())}
        let mut predictions=BTreeMap::new();
        for p in &h.predictions{if predictions.insert(p.event.clone(),p.truth).is_some(){return Err("duplicate prediction event".into())}}
        Ok(Hypothesis{id:h.id.clone(),predictions})
    }).collect()
}
fn artifact_record(base:&str,a:&Artifact)->Res<super::Record>{
    a.validate()?;Ok(rec("IdeaEvidenceArtifact",serde_json::to_value(a)?,&[("LEDGER",base)]))
}
fn record_for(base:&str,i:usize,r:&Record,prior:&[Record])->Res<super::Record>{
    let mut links:Vec<(String,String)>=vec![("LEDGER".into(),base.into())];
    if i>0{links.push(("PREVIOUS".into(),key(base,i-1)))}
    let kind=match r{
        Record::Passage(c)=>{
            links.push(("PASSAGE_CLAIM".into(),format!("discourse:{}:claim:{}",c.document,c.claim)));
            "IdeaEvidencePassageLink"
        }
        Record::Source(_)=>"IdeaEvidenceSource",
        Record::Observed(o)=>{
            let j=prior.iter().position(|r|matches!(r,Record::Source(s) if s.id==o.source)).ok_or("missing source")?;
            links.push(("OBSERVED_BY".into(),key(base,j)));
            links.push(("ARTIFACT".into(),artifact_key(base,&o.artifact_digest)));
            "IdeaEvidenceObservation"
        }
        Record::Supersession{old,replacement,..}=>{
            links.push(("SUPERSEDES".into(),key(base,old.0)));
            links.push(("REPLACEMENT".into(),key(base,replacement.0)));
            "IdeaEvidenceSupersession"
        }
        Record::LexicalPrior{..}=>return Err("lexical prior must remain in separate prior namespace".into())
    };
    let refs:Vec<_>=links.iter().map(|(r,t)|(r.as_str(),t.as_str())).collect();
    Ok(rec(kind,serde_json::to_value(r)?,&refs))
}
impl Store{
    pub fn evidence_init(&mut self,id:&str)->Res<Value>{
        let b=base(id)?;
        self.append(Book::from([(b,root_record())]))?;
        self.evidence_view(id)
    }
    // Link a real, cold-reconstructed A7 passage record; A7 does not yet
    // support grounded event time mapping, therefore no occurrence projection.
    fn evidence_passage(&self,document:&str,claim:u64)->Res<(ClaimLink,String)>{
        valid_id(document)?;
        let snap=self.discourse_view(document)?;
        let c=snap["claims"].as_array().ok_or("missing claims")?.iter().find(|c|c["claim_id"].as_u64()==Some(claim)).ok_or("unknown passage claim")?;
        if c["commitment"]!="passage_claim_only"{return Err("not a passage claim".into())}
        let span=&c["whole_evidence"];
        let span=Span{source:span["source"].as_str().ok_or("span source")?.into(),
            start:span["start_byte"].as_u64().ok_or("span start")?.try_into()?,
            end:span["end_byte"].as_u64().ok_or("span end")?.try_into()?};
        let text=snap["source"]["text"].as_str().ok_or("missing passage source text")?.to_owned();
        let polarity=match c["polarity"].as_str(){Some("positive")=>Truth::Positive,Some("negative")=>Truth::Negative,_=>return Err("invalid passage polarity".into())};
        Ok((ClaimLink{document:document.into(),claim,span,projected:None,projection_basis:None,polarity},text))
    }
    fn evidence_cold(&self,id:&str)->Res<Ledger>{
        let b=base(id)?;
        if self.book.get(&b)!=Some(&root_record()){return Err("missing or invalid evidence ledger".into())}
        let prefix=format!("{b}:r:");
        let rows:Vec<_>=self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).collect();
        let mut decoded=vec![];
        let mut artifacts=BTreeSet::new();
        for (i,(k,r)) in rows.iter().enumerate(){
            if **k!=key(&b,i){return Err("non-contiguous evidence sequence".into())}
            let record:Record=serde_json::from_value(r.value.clone())?;
            if **r!=record_for(&b,i,&record,&decoded)?{return Err("evidence record or provenance mismatch".into())}
            if let Record::Observed(o)=&record{
                let ak=artifact_key(&b,&o.artifact_digest);
                let ar=self.book.get(&ak).ok_or("missing observation artifact")?;
                let a:Artifact=serde_json::from_value(ar.value.clone())?;
                if a.digest!=o.artifact_digest||*ar!=artifact_record(&b,&a)?{return Err("invalid observation artifact".into())}
                artifacts.insert(ak);
            }
            decoded.push(record);
        }
        // Every persisted artifact must be attached to a committed observation.
        if self.book.keys().filter(|k|k.starts_with(&format!("{b}:artifact:"))).any(|k|!artifacts.contains(k)){
            return Err("unreferenced committed evidence artifact".into())
        }
        let mut ledger=Ledger::default();
        let mut i=0;
        while i<decoded.len(){
            match &decoded[i]{
                Record::Source(s)=>{ledger.source(s.clone())?;}
                Record::Passage(c)=>{
                    let (actual,text)=self.evidence_passage(&c.document,c.claim)?;
                    if &actual!=c{return Err("A7 claim correspondence mismatch".into())}
                    ledger.passage(actual,&text)?;
                }
                Record::Observed(o)=>{
                    if let Some(Record::Supersession{old,replacement,reason})=decoded.get(i+1){
                        if *replacement!=RecordId(i){return Err("invalid supersession replacement".into())}
                        ledger.correct(*old,o.clone(),reason.clone())?;i+=1;
                    }else{ledger.observe(o.clone())?;}
                }
                _=>return Err("invalid standalone correction or lexical record".into())
            }
            i+=1;
        }
        if ledger.records()!=decoded{return Err("evidence replay mismatch".into())}
        Ok(ledger)
    }
    pub fn evidence_view(&self,id:&str)->Res<Value>{
        super::a10_work::memo_res("a8-evidence-view-v1",&id,||{let b=base(id)?;let prefix=format!("{b}:");super::a10_work::historical(std::iter::once(b.clone()).chain(self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).map(|(k,_)|k.clone())))?;self.evidence_view_uncached(id)})
    }
    fn evidence_view_uncached(&self,id:&str)->Res<Value>{
        let b=base(id)?;let l=self.evidence_cold(id)?;
        let sets:Vec<_>=self.book.iter().filter(|(k,_)|k.starts_with(&format!("{b}:hypotheses:"))).map(|(k,_)|k.rsplit(':').next().unwrap().to_owned()).collect();
        for s in &sets{self.evidence_hypotheses_cold(id,s)?;}
        Ok(json!({"schema":"a8-v1","revision":l.records().len(),"revision_digest":sha(&l.records())?,"records":l.records(),"hypothesis_sets":sets,"source_attestation":"caller_supplied_not_independently_authenticated"}))
    }
    pub fn evidence_apply(&mut self,id:&str,request:Value)->Res<Value>{
        let b=base(id)?;let mut l=self.evidence_cold(id)?;
        let n=l.records().len();
        let mut extra=Book::new();
        match serde_json::from_value::<Mutation>(request)?{
            Mutation::Source{source}=>{valid_id(&source.id)?;l.source(source)?;}
            Mutation::Observe{observation,artifact}=>{
                if artifact.digest!=observation.artifact_digest{return Err("artifact observation digest mismatch".into())}
                extra.insert(artifact_key(&b,&artifact.digest),artifact_record(&b,&artifact)?);
                l.observe(observation)?;
            }
            Mutation::Correct{old,replacement,artifact,reason}=>{
                if artifact.digest!=replacement.artifact_digest{return Err("artifact correction digest mismatch".into())}
                extra.insert(artifact_key(&b,&artifact.digest),artifact_record(&b,&artifact)?);
                l.correct(old,replacement,reason)?;
            }
            Mutation::Passage{document,claim}=>{
                let (link,text)=self.evidence_passage(&document,claim)?;
                l.passage(link,&text)?;
            }
        }
        for i in n..l.records().len(){
            extra.insert(key(&b,i),record_for(&b,i,&l.records()[i],&l.records()[..i])?);
        }
        self.append(extra)?;
        self.evidence_view(id)
    }
    /// Bounded instrument-only batch through the same actual A8 ledger,
    /// artifact and typed record validators as single-event evidence_apply.
    /// No graph write occurs until every mutation has been validated.
    pub(super) fn evidence_ingest_batch(&mut self,id:&str,requests:Vec<Value>)->Res<Value>{
        if requests.is_empty()||requests.len()>128{return Err("invalid evidence ingestion batch size".into())}
        let b=base(id)?;let mut l=self.evidence_cold(id)?;
        let original=l.records().len();
        let mut extra=Book::new();
        for request in requests{
            match serde_json::from_value::<Mutation>(request)?{
                Mutation::Source{source}=>{valid_id(&source.id)?;l.source(source)?;}
                Mutation::Observe{observation,artifact}=>{
                    if artifact.digest!=observation.artifact_digest{return Err("artifact observation digest mismatch".into())}
                    super::insert(&mut extra,artifact_key(&b,&artifact.digest),artifact_record(&b,&artifact)?)?;
                    l.observe(observation)?;
                }
                _=>return Err("only source and observations permitted in instrument batch".into())
            }
        }
        for i in original..l.records().len(){
            super::insert(&mut extra,key(&b,i),record_for(&b,i,&l.records()[i],&l.records()[..i])?)?;
        }
        self.append(extra)?;self.evidence_view(id)
    }
    pub fn evidence_assess(&self,id:&str,event:Value)->Res<Value>{
        let l=self.evidence_cold(id)?;
        let event:Event=serde_json::from_value(event)?;
        if !event.valid(){return Err("invalid world event".into())}
        Ok(json!({"assessment":l.assess(&event),"world_truth_scope":"independent_observation_evidence_only","revision_digest":sha(&l.records())?}))
    }
    pub fn evidence_hypotheses_register(&mut self,id:&str,set:&str,spec:Value)->Res<Value>{
        let b=base(id)?;valid_id(set)?;let l=self.evidence_cold(id)?;
        let specs:Vec<HypothesisSpec>=serde_json::from_value(spec)?;
        let h=hypotheses(&specs)?;
        next_experiment(&l,&h,&[])?;
        let r=rec("IdeaEvidenceHypotheses",json!({"specs":specs,"origin":"caller_supplied_explicit_predictions_not_learned_truth"}),&[("LEDGER",&b)]);
        self.append(Book::from([(format!("{b}:hypotheses:{set}"),r)]))?;
        self.evidence_next(id,set,json!([]))
    }
    fn evidence_hypotheses_cold(&self,id:&str,set:&str)->Res<Vec<Hypothesis>>{
        let b=base(id)?;valid_id(set)?;
        let r=self.book.get(&format!("{b}:hypotheses:{set}")).ok_or("unknown hypothesis set")?;
        let specs:Vec<HypothesisSpec>=serde_json::from_value(r.value["specs"].clone())?;
        let expected=rec("IdeaEvidenceHypotheses",json!({"specs":specs,"origin":"caller_supplied_explicit_predictions_not_learned_truth"}),&[("LEDGER",&b)]);
        if *r!=expected{return Err("hypothesis provenance mismatch".into())}
        let h=hypotheses(&specs)?;
        next_experiment(&Ledger::default(),&h,&[])?;
        Ok(h)
    }
    pub fn evidence_next(&self,id:&str,set:&str,experiments:Value)->Res<Value>{
        let l=self.evidence_cold(id)?;
        let h=self.evidence_hypotheses_cold(id,set)?;
        let experiments:Vec<Experiment>=serde_json::from_value(experiments)?;
        if experiments.len()>4096{return Err("too many experiments".into())}
        let choice=next_experiment(&l,&h,&experiments)?;
        Ok(json!({"revision":l.records().len(),"revision_digest":sha(&l.records())?,"hypothesis_set":set,"hypotheses":h.iter().map(|x|x.assess(&l)).collect::<Vec<_>>(),"choice":choice,"activation":false}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use grafeo::{GrafeoDB,NodeId};
    use std::path::PathBuf;
    struct Temp(PathBuf);
    impl Temp{
        fn new()->Self{
            let mut r=[0u8;12];getrandom::fill(&mut r).unwrap();
            let p=std::env::temp_dir().join(format!("idea-a8-{:02x?}",r).replace(['[',']',',',' '],""));
            std::fs::create_dir(&p).unwrap();Self(p)
        }
    }
    impl Drop for Temp{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    fn event(a:&str,t:&str)->Event{Event{world:World("fixture".into()),predicate:"inspect".into(),agent:Entity(a.into()),theme:Entity("cabin".into()),time:Time(t.into()),recipient:None}}
    fn source(s:&mut Store,id:&str){s.evidence_apply("l",json!({"op":"source","source":{"id":id,"world":"fixture","attestation":"authored fixture source"}})).unwrap();}
    fn mutation(e:&Event,s:&str,t:Truth,payload:&str,old:Option<usize>)->Value{
        let d=digest(payload);
        let observation=Observation{source:s.into(),artifact:format!("test:{d}"),artifact_digest:d.clone(),evidence_locator:"fixture-record-0".into(),event:e.clone(),truth:t,extent:match t{Truth::Positive=>Extent::WitnessedOccurrence,Truth::Negative=>Extent::FullNegativeCoverage}};
        let artifact=json!({"payload":payload,"digest":d});
        match old{None=>json!({"op":"observe","observation":observation,"artifact":artifact}),
            Some(i)=>json!({"op":"correct","old":i,"replacement":observation,"artifact":artifact,"reason":"documented source correction"})}
    }
    #[test]
    fn instrument_batch_exact_single_record_semantics_and_atomic_refusal(){
        let tmp=Temp::new();let path=tmp.0.join("idea.grafeo");let mut s=Store::open(&path).unwrap();
        s.evidence_init("single").unwrap();s.evidence_init("batch").unwrap();s.evidence_init("bad").unwrap();
        let source=json!({"op":"source","source":{"id":"a","world":"fixture","attestation":"authored instrument"}});
        let t=event("mira","tuesday");let w=event("lena","wednesday");
        let ms=vec![source,mutation(&t,"a",Truth::Positive,"positive",None),mutation(&w,"a",Truth::Negative,"negative",None)];
        for m in &ms{s.evidence_apply("single",m.clone()).unwrap();}
        assert_eq!(s.evidence_ingest_batch("batch",ms.clone()).unwrap(),s.evidence_view("single").unwrap());
        for e in [t,w]{
            assert_eq!(s.evidence_assess("batch",json!(e)).unwrap(),s.evidence_assess("single",json!(e)).unwrap());
        }
        let mut bad=ms;bad[2]["artifact"]["payload"]=json!("tampered");
        let before=s.evidence_view("bad").unwrap();assert!(s.evidence_ingest_batch("bad",bad).is_err());
        assert_eq!(s.evidence_view("bad").unwrap(),before);
        s.close().unwrap();
        let s=Store::open(&path).unwrap();
        assert_eq!(s.evidence_view("batch").unwrap(),s.evidence_view("single").unwrap());
        s.close().unwrap();
    }
    #[test]
    fn actual_grafeo_evidence_conflict_correction_hypotheses_cold_and_bad_edge(){
        let tmp=Temp::new();let path=tmp.0.join("idea.grafeo");
        let mut s=Store::open(&path).unwrap();
        s.evidence_init("l").unwrap();
        source(&mut s,"a");source(&mut s,"b");
        let t=event("mira","tuesday");let w=event("lena","wednesday");
        let assays=json!([{"id":"h1","predictions":[{"event":t,"truth":"Positive"},{"event":w,"truth":"Negative"}]},
            {"id":"h2","predictions":[{"event":t,"truth":"Negative"},{"event":w,"truth":"Positive"}]}]);
        s.evidence_hypotheses_register("l","h",assays).unwrap();
        let ex=json!([{"id":"t","event":t},{"id":"w","event":w}]);
        assert_eq!(s.evidence_next("l","h",ex.clone()).unwrap()["choice"]["experiment"]["id"],"t");
        let mut bad=mutation(&t,"a",Truth::Positive,"test positive",None);
        bad["artifact"]["payload"]=json!("tampered");
        assert!(s.evidence_apply("l",bad).is_err());
        assert_eq!(s.evidence_view("l").unwrap()["revision"],2);
        s.evidence_apply("l",mutation(&t,"a",Truth::Positive,"test positive",None)).unwrap();
        assert_eq!(s.evidence_assess("l",json!(t)).unwrap()["assessment"]["status"],"Supported");
        s.evidence_apply("l",mutation(&t,"b",Truth::Negative,"test negative",None)).unwrap();
        assert_eq!(s.evidence_assess("l",json!(t)).unwrap()["assessment"]["status"],"Conflict");
        let before=s.evidence_view("l").unwrap();
        assert!(s.evidence_apply("l",mutation(&t,"b",Truth::Negative,"bad cross-source correction",Some(2))).is_err());
        assert_eq!(s.evidence_view("l").unwrap(),before);
        s.evidence_apply("l",mutation(&t,"a",Truth::Negative,"test corrected negative",Some(2))).unwrap();
        let after=s.evidence_assess("l",json!(t)).unwrap();
        assert_eq!(after["assessment"]["status"],"Refuted");
        assert_eq!(after["assessment"]["negative"],json!([3,4]));
        assert_eq!(s.evidence_assess("l",json!(event("mira","friday"))).unwrap()["assessment"]["status"],"Unknown");
        let final_view=s.evidence_view("l").unwrap();let next=s.evidence_next("l","h",ex.clone()).unwrap();
        assert_eq!(final_view["records"][2],before["records"][2]);
        assert_eq!(next["hypotheses"][0]["counterexamples"].as_array().unwrap().len(),1);
        assert!(next["activation"]==false);
        s.close().unwrap();
        let reopened=Store::open(&path).unwrap();
        assert_eq!(reopened.evidence_view("l").unwrap(),final_view);
        assert_eq!(reopened.evidence_next("l","h",ex).unwrap(),next);
        assert_eq!(reopened.evidence_assess("l",json!(t)).unwrap(),after);
        reopened.close().unwrap();
        let d=GrafeoDB::open(&path).unwrap();let q=d.session();
        let rows=q.execute("MATCH (n:IdeaEvidenceObservation) RETURN id(n)").unwrap().into_rows();
        let n=NodeId(rows[0][0].as_int64().unwrap() as u64);drop(q);
        d.create_edge(n,n,"UNRECORDED").unwrap();d.close().unwrap();
        assert!(Store::open(&path).is_err());
    }
    #[test]
    fn actual_a7_passage_link_is_never_world_evidence(){
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Phase33-preflight");
        if !root.join("memory-v2").is_dir(){eprintln!("Verified chart unavailable; A7 passage integration not run");return}
        let tmp=Temp::new();let path=tmp.0.join("idea.grafeo");let mut s=Store::open(&path).unwrap();
        s.chart_register(&root).unwrap();
        let p=s.discourse_observe("p",vec!["A boy helped a dog.".into()]).unwrap();
        assert_eq!(p["snapshot"]["accepted_sentences"],1,"{p}");
        let c=p["snapshot"]["claims"][0]["claim_id"].as_u64().unwrap();
        s.evidence_init("l").unwrap();
        let view=s.evidence_apply("l",json!({"op":"passage","document":"p","claim":c})).unwrap();
        assert_eq!(view["records"][0]["Passage"]["projected"],Value::Null);
        let e=Event{world:World("fixture".into()),predicate:"help".into(),agent:Entity("boy".into()),theme:Entity("dog".into()),time:Time("today".into()),recipient:None};
        assert_eq!(s.evidence_assess("l",json!(e)).unwrap()["assessment"]["status"],"Unknown");
        assert!(s.evidence_apply("l",json!({"op":"passage","document":"p","claim":999})).is_err());
        s.close().unwrap();
        let s=Store::open(&path).unwrap();
        assert_eq!(s.evidence_view("l").unwrap(),view);
        assert_eq!(s.evidence_assess("l",json!(e)).unwrap()["assessment"]["status"],"Unknown");
        s.close().unwrap();
    }
    #[test]
    fn logical_replay_rejects_bad_record_even_if_batch_digest_valid(){
        let tmp=Temp::new();let path=tmp.0.join("idea.grafeo");let mut s=Store::open(&path).unwrap();
        s.evidence_init("l").unwrap();
        let r=Record::Source(ObservationSource{id:"source".into(),world:World("".into()),attestation:"forged invalid scope".into()});
        let b=base("l").unwrap();
        // Artificially commit an internally consistent but semantically invalid
        // typed record. Store's hash + graph checks alone are not sufficient.
        s.append(Book::from([(key(&b,0),record_for(&b,0,&r,&[]).unwrap())])).unwrap();
        s.close().unwrap();
        let s=Store::open(&path).unwrap();
        assert!(s.evidence_view("l").is_err());
        s.close().unwrap();
    }
}
