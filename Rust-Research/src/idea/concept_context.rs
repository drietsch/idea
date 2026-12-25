//! Explicit context-scoped acquisition over the actual A3 learner.
//! Context/binding identity is caller-attested, not automatically inferred.
//! No global concept is relabeled, and no context equivalence is inferred.
use super::{Book,Res,Store,rec,sha,valid_id};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::collections::BTreeMap;

const PREFIX:&str="concept-context";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Target {predicate:String,theme:String,time:String,#[serde(default)]recipient:Option<String>}
impl Target{
    fn check(&self)->Res<()>{
        for v in [&self.predicate,&self.theme,&self.time]{valid_id(v)?;}
        if let Some(v)=&self.recipient{valid_id(v)?;}Ok(())
    }
    fn event(&self,world:&str,entity:&str)->Value{
        json!({"world":world,"predicate":self.predicate,"agent":entity,"theme":self.theme,"time":self.time,"recipient":self.recipient})
    }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding{world:String,context:String,ledger:String,source_index:usize,attestation:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Lesson {id:String,label:String,context:String,world:String,target:Target,internal:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Feedback {inquiry:String,world:String,entity:String,ledger:String,observation:usize,answer:bool}
fn context_key(id:&str)->String{format!("{PREFIX}:context:{id}")}
fn binding_key(world:&str)->String{format!("{PREFIX}:world:{world}")}
fn lesson_key(id:&str)->String{format!("{PREFIX}:lesson:{id}")}
fn feedback_key(id:&str,world:&str,entity:&str)->String{format!("{PREFIX}:feedback:{id}:{world}:{entity}")}
fn evidence_key(ledger:&str,index:usize)->String{format!("evidence:{ledger}:r:{index:08}")}
fn label(s:&str)->Res<String>{
    let s=s.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>().join(" ");
    valid_id(&s)?;
    if !s.chars().all(|c|c.is_alphanumeric()||matches!(c,' '|'-'|'_')){return Err("invalid context concept label".into())}
    Ok(s)
}
fn scoped(context:&str,label:&str,target:&Target)->Res<String>{
    Ok(format!("ctx-{}",sha(&(context,label,target))?))
}
fn context_record(id:&str,descriptor:&Value)->Res<super::Record>{
    if !descriptor.is_object()||descriptor.as_object().is_none_or(|o|o.is_empty())||serde_json::to_vec(descriptor)?.len()>32768{return Err("invalid context descriptor".into())}
    Ok(rec("IdeaConceptContext",json!({"id":id,"descriptor":descriptor,"descriptor_digest":sha(descriptor)?,"caller_attested":true}),&[]))
}
fn binding_record(b:&Binding)->Res<super::Record>{
    Ok(rec("IdeaConceptContextBinding",serde_json::to_value(b)?,&[("WORLD",&format!("world:{}",b.world)),("CONTEXT",&context_key(&b.context)),("SOURCE",&evidence_key(&b.ledger,b.source_index))]))
}
fn lesson_record(l:&Lesson)->Res<super::Record>{
    Ok(rec("IdeaContextLesson",serde_json::to_value(l)?,&[("CONTEXT",&context_key(&l.context)),("WORLD_BINDING",&binding_key(&l.world)),("INQUIRY",&format!("concept-inquiry:{}",l.id))]))
}
fn feedback_record(f:&Feedback)->Res<super::Record>{
    Ok(rec("IdeaContextFeedback",serde_json::to_value(f)?,&[("LESSON",&lesson_key(&f.inquiry)),
         ("WORLD_BINDING",&binding_key(&f.world)),("OBSERVATION",&evidence_key(&f.ledger,f.observation)),
         ("A3_FEEDBACK",&format!("concept-inquiry:{}:feedback:{}:{}",f.inquiry,f.world,f.entity))]))
}
impl Store{
    pub fn context_register(&mut self,id:&str,descriptor:Value)->Res<Value>{
        valid_id(id)?;let r=context_record(id,&descriptor)?;
        self.append(Book::from([(context_key(id),r)]))?;
        Ok(self.context_cold(id)?)
    }
    fn context_cold(&self,id:&str)->Res<Value>{
        valid_id(id)?;let r=self.book.get(&context_key(id)).ok_or("unknown context")?;
        if *r!=context_record(id,&r.value["descriptor"])?{return Err("context descriptor mismatch".into())}
        Ok(r.value.clone())
    }
    fn binding_validate(&self,b:&Binding)->Res<()>{
        for id in [&b.world,&b.context,&b.ledger]{valid_id(id)?;}
        self.context_cold(&b.context)?;
        if b.attestation.trim().is_empty()||b.attestation.len()>32768{return Err("missing or oversized context attestation".into())}
        if self.book.get(&format!("world:{}",b.world)).is_none_or(|r|r.kind!="IdeaWorld"){return Err("unknown observed world".into())}
        let view=self.evidence_view(&b.ledger)?;
        let src=view["records"].get(b.source_index).and_then(|r|r.get("Source")).ok_or("missing evidence source")?;
        if src["world"]!=b.world||src["attestation"].as_str().is_none_or(str::is_empty){return Err("context source scope mismatch".into())}
        Ok(())
    }
    pub fn context_bind(&mut self,world:&str,context:&str,ledger:&str,source_index:usize,attestation:&str)->Res<Value>{
        let b=Binding{world:world.into(),context:context.into(),ledger:ledger.into(),source_index,attestation:attestation.into()};
        self.binding_validate(&b)?;
        self.append(Book::from([(binding_key(world),binding_record(&b)?)]))?;
        Ok(json!(self.binding_cold(world,context)?))
    }
    fn binding_cold(&self,world:&str,context:&str)->Res<Binding>{
        let r=self.book.get(&binding_key(world)).ok_or("missing explicit world-context binding")?;
        let b:Binding=serde_json::from_value(r.value.clone())?;
        if b.world!=world||b.context!=context||*r!=binding_record(&b)?{return Err("wrong world context or binding mismatch".into())}
        self.binding_validate(&b)?;Ok(b)
    }
    pub fn context_start(&mut self,id:&str,label_:&str,world:&str,context:&str,target:Value)->Res<Value>{
        valid_id(id)?;let label=label(label_)?;let target:Target=serde_json::from_value(target)?;target.check()?;
        self.binding_cold(world,context)?;
        let internal=scoped(context,&label,&target)?;
        let l=Lesson{id:id.into(),label,world:world.into(),context:context.into(),target,internal};
        let step=self.concept_start(id,&l.internal,world)?;
        self.append(Book::from([(lesson_key(id),lesson_record(&l)?)]))?;
        Ok(step)
    }
    fn lesson_cold(&self,id:&str)->Res<Lesson>{
        valid_id(id)?;let r=self.book.get(&lesson_key(id)).ok_or("missing context lesson")?;
        let l:Lesson=serde_json::from_value(r.value.clone())?;l.target.check()?;
        self.binding_cold(&l.world,&l.context)?;
        if l.id!=id||l.label!=label(&l.label)?||l.internal!=scoped(&l.context,&l.label,&l.target)?||*r!=lesson_record(&l)?{
            return Err("invalid context lesson correspondence".into())
        }
        let a3=self.book.get(&format!("concept-inquiry:{id}")).ok_or("missing A3 lesson")?;
        if a3.value["label"]!=l.internal||a3.value["world"]!=l.world{return Err("A3 lesson scope mismatch".into())}
        Ok(l)
    }
    fn feedback_truth(&self,l:&Lesson,world:&str,entity:&str,ledger:&str,observation:usize)->Res<bool>{
        valid_id(entity)?;
        let binding=self.binding_cold(world,&l.context)?;
        if binding.ledger!=ledger{return Err("wrong evidence ledger for world".into())}
        let view=self.evidence_view(ledger)?;
        let observed=view["records"].get(observation).and_then(|r|r.get("Observed")).ok_or("not an independent observation record")?;
        let event=l.target.event(world,entity);
        if observed["event"]!=event{return Err("feedback does not refer to exact context target event".into())}
        let source=view["records"].get(binding.source_index).and_then(|r|r.get("Source")).ok_or("missing binding source")?;
        if observed["source"]!=source["id"]{return Err("observation is not from bound source".into())}
        let a=self.evidence_assess(ledger,event)?;
        let assessment=&a["assessment"];
        let (truth,ids)=match (observed["truth"].as_str(),assessment["status"].as_str()){
            (Some("Positive"),Some("Supported"))=>(true,&assessment["positive"]),
            (Some("Negative"),Some("Refuted"))=>(false,&assessment["negative"]),
            _=>return Err("feedback evidence contradicted, missing or conflicting".into())
        };
        if !ids.as_array().is_some_and(|ids|ids.iter().any(|id|id.as_u64()==Some(observation as u64))){
            return Err("feedback observation no longer active".into())
        }
        Ok(truth)
    }
    pub fn context_feedback(&mut self,id:&str,world:&str,entity:&str,ledger:&str,observation:usize,active:bool)->Res<Value>{
        let l=self.lesson_cold(id)?;let answer=self.feedback_truth(&l,world,entity,ledger,observation)?;
        let f=Feedback{inquiry:id.into(),world:world.into(),entity:entity.into(),ledger:ledger.into(),observation,answer};
        let step=self.concept_feedback(id,world,entity,answer,active)?;
        self.append(Book::from([(feedback_key(id,world,entity),feedback_record(&f)?)]))?;
        Ok(step)
    }
    fn feedback_cold(&self,l:&Lesson)->Res<()>{
        let prefix=format!("concept-inquiry:{}:feedback:",l.id);
        let feedback:Vec<_>=self.book.iter().filter(|(k,_)|k.starts_with(&prefix)).collect();
        let scoped_prefix=format!("{PREFIX}:feedback:{}:",l.id);
        if feedback.len()!=self.book.keys().filter(|k|k.starts_with(&scoped_prefix)).count(){return Err("A3 feedback lacks context observation link".into())}
        for (k,a3) in feedback{
            let world=a3.value["world"].as_str().ok_or("feedback world")?;
            let entity=a3.value["entity"].as_str().ok_or("feedback entity")?;
            if *k!=format!("{prefix}{world}:{entity}"){return Err("feedback identifier mismatch".into())}
            let r=self.book.get(&feedback_key(&l.id,world,entity)).ok_or("missing scoped feedback provenance")?;
            let f:Feedback=serde_json::from_value(r.value.clone())?;
            if f.inquiry!=l.id||f.world!=world||f.entity!=entity||*r!=feedback_record(&f)?||
                a3.value["answer"].as_bool()!=Some(f.answer)||self.feedback_truth(l,world,entity,&f.ledger,f.observation)?!=f.answer{
                return Err("context feedback correspondence no longer valid".into())
            }
        }
        Ok(())
    }
    pub fn context_next(&self,id:&str,active:bool)->Res<Value>{
        let l=self.lesson_cold(id)?;self.feedback_cold(&l)?;
        self.concept_next(id,active)
    }
    pub fn context_activate(&mut self,id:&str)->Res<Value>{
        let l=self.lesson_cold(id)?;self.feedback_cold(&l)?;
        let a=self.concept_activate(id)?;
        let program=a["activated"].as_str().ok_or("missing actual activated program")?;
        let program_record=self.book.get(program).ok_or("missing program record")?;
        let version=program_record.value["version"].as_u64().ok_or("missing program version")?;
        let key=format!("{PREFIX}:activation:{}:{version:08}",l.internal);
        let r=rec("IdeaContextActivation",json!({"lesson":id,"context":l.context,"label":l.label,"target":l.target,"internal":l.internal,"version":version,"program":program}),
            &[("CONTEXT",&context_key(&l.context)),("LESSON",&lesson_key(id)),("PROGRAM",program)]);
        self.append(Book::from([(key,r)]))?;
        Ok(a)
    }
    pub fn context_member(&self,context:&str,world:&str,entity:&str,label_:&str,target:Value)->Res<Value>{
        self.binding_cold(world,context)?;
        let label=label(label_)?;let t:Target=serde_json::from_value(target)?;t.check()?;
        let internal=scoped(context,&label,&t)?;
        let prefix=format!("{PREFIX}:activation:{internal}:");
        let Some((k,r))=self.book.iter().filter(|(k,_)|k.starts_with(&prefix)).next_back() else{
            return Ok(json!({"answer":null,"status":"unknown_context_concept","context":context,"label":label}))
        };
        let v=&r.value;
        let lesson=v["lesson"].as_str().ok_or("activation lesson")?;
        let l=self.lesson_cold(lesson)?;
        let program=v["program"].as_str().ok_or("activation program")?;
        let version=v["version"].as_u64().ok_or("activation version")?;
        let expected=rec("IdeaContextActivation",json!({"lesson":lesson,"context":context,"label":label,"target":t,"internal":internal,"version":version,"program":program}),
            &[("CONTEXT",&context_key(context)),("LESSON",&lesson_key(lesson)),("PROGRAM",program)]);
        let p=self.book.get(program).ok_or("missing context program")?;
        if *k!=format!("{prefix}{version:08}")||*r!=expected||l.context!=context||l.label!=label||l.target!=t||
            program!=format!("concept-program:{internal}:{version:08}")||p.kind!="IdeaConceptProgram"||
            p.value["inquiry"]!=lesson||p.value["label"]!=internal||p.value["version"]!=version{
            return Err("context activation scope mismatch".into())
        }
        if self.feedback_cold(&l).is_err(){return Ok(json!({"answer":null,"status":"context_evidence_challenged","context":context,"label":label}))}
        let a=self.concept_member(world,entity,&internal)?;
        if a["answer"].is_boolean()&&a["provenance"]!=program{
            return Ok(json!({"answer":null,"status":"unscoped_program_mismatch","context":context,"label":label}))
        }
        Ok(json!({"answer":a["answer"],"status":a["status"],"context":context,"label":label,"target":t,"program":program,"conditional":true,"a3":a}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use sha2::{Sha256,Digest};
    use std::path::PathBuf;
    struct Temp(PathBuf);
    impl Temp{fn new()->Self{let mut b=[0u8;12];getrandom::fill(&mut b).unwrap();let p=std::env::temp_dir().join(format!("idea-context-{:02x?}",b).replace(['[',']',',',' '],""));std::fs::create_dir(&p).unwrap();Self(p)}}
    impl Drop for Temp{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    fn target()->Value{json!({"predicate":"lift","theme":"platform","time":"ticks-0-through-2","recipient":null})}
    fn event(w:&str,e:&str)->Value{json!({"world":w,"agent":e,"predicate":"lift","theme":"platform","time":"ticks-0-through-2","recipient":null})}
    fn world(s:&mut Store,w:&str,c:&str,load:i64)->usize{
        let rigs:BTreeMap<_,_>=(0..5).map(|d|(format!("rig-{d}"),json!({"drive":d.to_string()}))).collect();
        s.observe_json(w,json!({"objects":rigs,"complete_objects":true})).unwrap();
        s.context_register(c,json!({"load":load,"horizon":2,"height":3})).unwrap();
        let r=s.evidence_apply("l",json!({"op":"source","source":{"id":w,"world":w,"attestation":"authored simulated rig observation"}})).unwrap();
        let index=r["revision"].as_u64().unwrap() as usize-1;
        s.context_bind(w,c,"l",index,"authored rig configuration binding").unwrap();
        index
    }
    fn observe(s:&mut Store,w:&str,e:&str,truth:bool,payload:String,old:Option<usize>)->usize{
        let hash=format!("{:x}",Sha256::digest(payload.as_bytes()));
        let o=json!({"source":w,"artifact":format!("trace-{hash}"),"artifact_digest":hash,"evidence_locator":"trace","event":event(w,e),
            "truth":if truth{"Positive"}else{"Negative"},"extent":if truth{"WitnessedOccurrence"}else{"FullNegativeCoverage"}});
        let a=json!({"payload":payload,"digest":hash});
        let r=s.evidence_apply("l",match old{None=>json!({"op":"observe","observation":o,"artifact":a}),Some(i)=>json!({"op":"correct","old":i,"replacement":o,"artifact":a,"reason":"authored measurement correction"})}).unwrap();
        r["revision"].as_u64().unwrap() as usize-if old.is_some(){2}else{1}
    }
    fn acquire(s:&mut Store,id:&str,w:&str,c:&str,load:i64)->(Value,String,bool,usize){
        let mut step=s.context_start(id,"can lift",w,c,target()).unwrap();
        let mut last=None;
        while step["status"]=="ask"{
            let e=step["experiment"]["entity"].as_str().unwrap().to_owned();
            let drive:i64=e.strip_prefix("rig-").unwrap().parse().unwrap();
            let mut height=0i64;let mut velocity=0i64;let mut trace=vec![];
            for _ in 0..2{velocity=(velocity+drive-load).max(0);height+=velocity;trace.push(height);}
            let reached=height>=3;
            let index=observe(s,w,&e,reached,json!({"world":w,"rig":e,"load":load,"trace":trace}).to_string(),None);
            step=s.context_feedback(id,w,&e,"l",index,true).unwrap();
            last=Some((e,reached,index));
        }
        assert_eq!(step["status"],"learned");
        let a=s.context_activate(id).unwrap();
        let (e,b,i)=last.unwrap();(a,e,b,i)
    }
    #[test]
    fn actual_grafeo_context_programs_coexist_and_refuse_wrong_scope(){
        let tmp=Temp::new();let path=tmp.0.join("idea.grafeo");let mut s=Store::open(&path).unwrap();s.evidence_init("l").unwrap();
        let source1=world(&mut s,"old","light",1);
        let _source2=world(&mut s,"new","heavy",2);
        let (a,old_entity,old_truth,old_index)=acquire(&mut s,"old-lesson","old","light",1);
        let (b,_,_,_)=acquire(&mut s,"new-lesson","new","heavy",2);
        assert_ne!(a["activated"],b["activated"]);
        let q1=s.context_member("light","old","rig-2","can lift",target()).unwrap();
        let q2=s.context_member("heavy","new","rig-2","can lift",target()).unwrap();
        assert_eq!(q1["answer"],true);assert_eq!(q2["answer"],false);
        assert!(s.context_member("heavy","old","rig-2","can lift",target()).is_err());
        assert!(s.context_member("absent","old","rig-2","can lift",target()).is_err());
        assert!(s.context_bind("old","heavy","l",source1,"wrong scope rebind").is_err());
        assert!(s.context_bind("new","heavy","l",source1,"wrong source").is_err());
        assert!(s.context_register("light",json!({"load":99})).is_err());
        assert_eq!(s.concept_member("old","rig-2","can lift").unwrap()["status"],"unknown_concept");
        s.close().unwrap();let mut s=Store::open(&path).unwrap();
        assert_eq!(s.context_member("light","old","rig-2","can lift",target()).unwrap(),q1);
        assert_eq!(s.context_member("heavy","new","rig-2","can lift",target()).unwrap(),q2);
        // Corrections of an actual linked measurement suspend use only in
        // its corresponding context; another context remains unaffected.
        observe(&mut s,"old",&old_entity,!old_truth,"authored correction".into(),Some(old_index));
        let challenged=s.context_member("light","old","rig-2","can lift",target()).unwrap();
        assert_eq!(challenged["status"],"context_evidence_challenged");assert!(challenged["answer"].is_null());
        assert_eq!(s.context_member("heavy","new","rig-2","can lift",target()).unwrap(),q2);
        s.close().unwrap();let s=Store::open(&path).unwrap();
        assert_eq!(s.context_member("light","old","rig-2","can lift",target()).unwrap(),challenged);
        assert_eq!(s.context_member("heavy","new","rig-2","can lift",target()).unwrap(),q2);
        s.close().unwrap();
    }
}
