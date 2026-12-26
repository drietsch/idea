//! A9x typed A8 evidence projection. A source attestation is not a sensor
//! authenticity claim. A manifest and every class/place/time cell must have
//! exactly one active, scoped observation whose artifact independently matches.
use super::{Store,Res,sha,valid_id};
use super::evidence::{Event,World,Entity,Time,Truth,Extent,Record,Observation};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};

const MANIFEST_TIME:&str="a9x-manifest";
const MANIFEST_PREDICATE:&str="a9x-manifest";
const CLASS_PREDICATE:&str="a9x-class-member";
const OCCUPANCY_PREDICATE:&str="a9x-occupancy";

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="snake_case")]
pub(super) enum AliasKind{Class,Place}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(super) struct AliasAnchor{pub(super) kind:AliasKind,pub(super) id:String,pub(super) text:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct SceneManifest{
    pub(super) world:String,
    pub(super) objects:Vec<String>,
    pub(super) classes:Vec<String>,
    pub(super) places:[String;2],
    pub(super) times:[String;3],
    pub(super) aliases:Vec<AliasAnchor>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ManifestArtifact{schema:String,manifest:SceneManifest}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct CellObservation{
    pub(super) event:Event,pub(super) truth:Truth,pub(super) extent:Extent,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct CellArtifact{schema:String,event:Event,truth:Truth,extent:Extent}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct SceneEvidence{
    pub(super) record_id:usize,
    pub(super) source:String,
    pub(super) source_record_id:usize,
    pub(super) artifact_digest:String,
    pub(super) locator:String,
    pub(super) event:Event,
    pub(super) truth:Truth,
    pub(super) extent:Extent,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct GroundedScene{
    pub(super) manifest:SceneManifest,
    pub(super) ledger:String,
    pub(super) revision:usize,
    pub(super) revision_digest:String,
    pub(super) classes:BTreeMap<String,Vec<String>>,
    pub(super) occupancy:BTreeMap<String,[Vec<String>;3]>,
    pub(super) evidence:Vec<SceneEvidence>,
    pub(super) scene_digest:String,
    pub(super) world_truth_attested:bool,
    pub(super) external_source_authenticated:bool,
}
impl GroundedScene {
    pub(super) fn grounded_aliases(&self)->Res<Vec<super::a9x_event_core::Alias>>{
        use super::a9x_event_core::{Alias,AnchorKind};
        let manifest_record=self.evidence.first().ok_or("missing manifest evidence witness")?;
        if manifest_record.event!=manifest_event(&self.manifest.world){return Err("manifest evidence witness mismatch".into())}
        self.manifest.aliases.iter().enumerate().map(|(i,a)| Ok(Alias{phrase:a.text.clone(),identity:a.id.clone(),kind:match a.kind{AliasKind::Class=>AnchorKind::Class,AliasKind::Place=>AnchorKind::Place},evidence_id:sha(&(&self.ledger,&self.revision_digest,manifest_record,i,a))?})).collect()
    }
    /// Exact alpha-equivalence of object order only. Aliases/argument identities
    /// are preserved separately by the caller's raw language binding.
    pub(super) fn world_signature(&self,class_id:&str,place_id:&str)->Res<Vec<u8>>{
        let r=self.classes.get(class_id).ok_or("unknown grounded class")?;
        let p=self.occupancy.get(place_id).ok_or("unknown grounded place")?;
        if r.is_empty(){return Err("empty restrictor outside A9x domain".into())}
        let mut v=vec![];
        for object in &self.manifest.objects{
            let mut bits=if r.contains(object){8u8}else{0};
            for i in 0..3{if p[i].contains(object){bits|=1u8<<i}}
            v.push(bits);
        }
        v.sort_unstable();Ok(v)
    }
}
fn digest(p:&str)->String{format!("{:x}",Sha256::digest(p.as_bytes()))}
fn unique(xs:&[String])->bool{xs.iter().collect::<BTreeSet<_>>().len()==xs.len()}
impl SceneManifest{
    fn validate(&self)->Res<()>{
        valid_id(&self.world)?;
        if self.objects.is_empty()||self.objects.len()>4||self.classes.is_empty()||self.classes.len()>8||
            self.aliases.is_empty()||self.aliases.len()>64||!unique(&self.objects)||!unique(&self.classes)||
            !unique(&self.places)||!unique(&self.times)||self.times.iter().any(|t|t==MANIFEST_TIME){
            return Err("invalid or out-of-domain typed A9x scene manifest".into())
        }
        let typed=self.objects.iter().chain(self.classes.iter()).chain(self.places.iter()).collect::<Vec<_>>();
        if typed.iter().copied().collect::<BTreeSet<_>>().len()!=typed.len(){
            return Err("ambiguous physical object/class/place identity".into())
        }
        for id in typed.into_iter().chain(self.times.iter()){valid_id(id)?;}
        let mut aliases=BTreeSet::new();
        for a in &self.aliases{
            if a.text.trim()!=a.text||a.text.is_empty()||a.text.len()>160||a.text.chars().any(|c|c.is_control())||
                !aliases.insert(a)||
                match a.kind{AliasKind::Class=>!self.classes.contains(&a.id),AliasKind::Place=>!self.places.contains(&a.id)}{
                return Err("malformed or unsupported independently grounded alias".into())
            }
        }
        Ok(())
    }
    fn cell_events(&self)->BTreeSet<Event>{
        let mut out=BTreeSet::new();
        for object in &self.objects{
            for class in &self.classes{out.insert(event(&self.world,CLASS_PREDICATE,object,class,MANIFEST_TIME));}
            for place in &self.places{for tick in &self.times{out.insert(event(&self.world,OCCUPANCY_PREDICATE,object,place,tick));}}
        }
        out
    }
}
fn event(w:&str,p:&str,a:&str,t:&str,time:&str)->Event{
    Event{world:World(w.into()),predicate:p.into(),agent:Entity(a.into()),theme:Entity(t.into()),time:Time(time.into()),recipient:None}
}
fn manifest_event(w:&str)->Event{event(w,MANIFEST_PREDICATE,w,w,MANIFEST_TIME)}
fn scoped(c:&CellObservation)->bool{
    matches!((c.truth,&c.extent),(Truth::Positive,Extent::WitnessedOccurrence)|(Truth::Negative,Extent::FullNegativeCoverage))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ingest{source:String,attestation:String,manifest:SceneManifest,cells:Vec<CellObservation>}
impl Store{
    /// Resolve a source artifact directly from the actual committed A8 book,
    /// after evidence_view has cold-replayed all ledger provenance.
    fn a9x_artifact<T:serde::de::DeserializeOwned>(&self,ledger:&str,obs:&Observation)->Res<T>{
        let k=format!("evidence:{ledger}:artifact:{}",obs.artifact_digest);
        let ar=self.book.get(&k).ok_or("missing A9x evidence artifact")?;
        let p=ar.value["payload"].as_str().ok_or("missing artifact payload")?;
        if ar.kind!="IdeaEvidenceArtifact"||ar.value["digest"]!=obs.artifact_digest||digest(p)!=obs.artifact_digest{
            return Err("A9x artifact digest or record kind mismatch".into())
        }
        Ok(serde_json::from_str(p)?)
    }
    pub(super) fn a9x_scene(&self,ledger:&str,world:&str)->Res<GroundedScene>{
        self.a9x_scene_at_revision(ledger,world,None)
    }
    /// Reconstruct the exact scene from the immutable, authenticated A8 prefix,
    /// not from caller-provided historical class/occupancy fields.
    pub(super) fn a9x_scene_at_revision(&self,ledger:&str,world:&str,at:Option<usize>)->Res<GroundedScene>{
        super::a10_work::memo_res("a9x-projection-v1",&(ledger,world,at),||{super::a10_work::projection(ledger,world,at)?;self.a9x_scene_at_revision_uncached(ledger,world,at)})
    }
    fn a9x_scene_at_revision_uncached(&self,ledger:&str,world:&str,at:Option<usize>)->Res<GroundedScene>{
        valid_id(ledger)?;valid_id(world)?;
        let view=self.evidence_view(ledger)?;
        let mut records:Vec<Record>=serde_json::from_value(view["records"].clone())?;
        let current=records.len();
        if view["revision"].as_u64()!=Some(current as u64)||view["revision_digest"].as_str()!=Some(sha(&records)?.as_str()){return Err("A9x evidence revision mismatch".into())}
        let revision=at.unwrap_or(current);
        if revision>current||revision==0||records.get(revision).is_some_and(|r|matches!(r,Record::Supersession{replacement,..} if replacement.0+1==revision)){return Err("A9x invalid or split correction revision".into())}
        records.truncate(revision);
        let revision_digest=sha(&records)?;
        let inactive=records.iter().filter_map(|r|if let Record::Supersession{old,..}=r{Some(old.0)}else{None}).collect::<BTreeSet<_>>();
        let mut actual:BTreeMap<Event,(usize,&Observation)>=BTreeMap::new();
        for (i,r) in records.iter().enumerate(){
            let Record::Observed(o)=r else{continue};
            if inactive.contains(&i)||o.event.world.0!=world||!o.event.predicate.starts_with("a9x-"){continue}
            // Equally positive duplicates still cannot serve as unique bindings.
            if actual.insert(o.event.clone(),(i,o)).is_some(){return Err("conflicting or nonunique active A9x cell evidence".into())}
        }
        let me=manifest_event(world);
        let (mi,mo)=actual.remove(&me).ok_or("missing active grounded A9x manifest observation")?;
        if mo.truth!=Truth::Positive||mo.extent!=Extent::WitnessedOccurrence||mo.artifact!="a9x-manifest-v1"||mo.evidence_locator!="manifest"{
            return Err("invalid A9x manifest observation".into())
        }
        let ma:ManifestArtifact=self.a9x_artifact(ledger,mo)?;
        if ma.schema!="a9x-scene-manifest-v1"||ma.manifest.world!=world{return Err("A9x manifest artifact mismatch".into())}
        let manifest=ma.manifest;manifest.validate()?;
        let expected=manifest.cell_events();
        if actual.keys().cloned().collect::<BTreeSet<_>>()!=expected{return Err("missing or out-of-domain active A9x occupancy/class evidence".into())}
        let bind=|i:usize,o:&Observation|->Res<SceneEvidence>{
            let j=records.iter().position(|r|matches!(r,Record::Source(s) if s.id==o.source && s.world==o.event.world)).ok_or("unregistered source")?;
            Ok(SceneEvidence{record_id:i,source:o.source.clone(),source_record_id:j,
                artifact_digest:o.artifact_digest.clone(),locator:o.evidence_locator.clone(),event:o.event.clone(),
                truth:o.truth,extent:o.extent.clone()})
        };
        let mut classes=manifest.classes.iter().map(|x|(x.clone(),Vec::new())).collect::<BTreeMap<_,_>>();
        let mut occupancy=manifest.places.iter().map(|x|(x.clone(),[vec![],vec![],vec![]])).collect::<BTreeMap<_,_>>();
        let mut evidence=vec![bind(mi,mo)?];
        for (e,(i,o)) in actual{
            if o.artifact!="a9x-cell-v1"||o.evidence_locator!="cell"{return Err("unexpected A9x observation artifact/locator".into())}
            let a:CellArtifact=self.a9x_artifact(ledger,o)?;
            if a.schema!="a9x-cell-v1"||a.event!=e||a.truth!=o.truth||a.extent!=o.extent||
                !scoped(&CellObservation{event:e.clone(),truth:o.truth,extent:o.extent.clone()}){
                return Err("A9x typed cell artifact does not correspond to observation".into())
            }
            evidence.push(bind(i,o)?);
            if o.truth==Truth::Positive{
                if e.predicate==CLASS_PREDICATE{classes.get_mut(&e.theme.0).ok_or("unknown class")?.push(e.agent.0);}
                else{
                    let tick=manifest.times.iter().position(|x|x==&e.time.0).ok_or("unknown tick")?;
                    occupancy.get_mut(&e.theme.0).ok_or("unknown place")?[tick].push(e.agent.0);
                }
            }
        }
        // A physically movable object's two distinct locations cannot overlap.
        for i in 0..3{
            if occupancy[&manifest.places[0]][i].iter().any(|o|occupancy[&manifest.places[1]][i].contains(o)){
                return Err("contradictory physical locations at same tick".into())
            }
        }
        let mut s=GroundedScene{manifest,ledger:ledger.into(),revision,revision_digest,classes,occupancy,evidence,
            scene_digest:String::new(),world_truth_attested:false,external_source_authenticated:false};
        s.scene_digest=sha(&s)?;Ok(s)
    }
    pub fn a9x_scene_view(&self,ledger:&str,world:&str)->Res<Value>{
        Ok(serde_json::to_value(self.a9x_scene(ledger,world)?)?)
    }
    /// Ingest a caller-attested instrument payload via the actual A8 API.
    /// Partial payloads are persisted as observations, but projection refuses
    /// until all expected cells are uniquely evidenced. No inferred negatives.
    pub fn a9x_scene_ingest(&mut self,ledger:&str,request:Value)->Res<Value>{
        valid_id(ledger)?;
        let x:Ingest=serde_json::from_value(request)?;
        valid_id(&x.source)?;x.manifest.validate()?;
        if x.attestation.trim().is_empty(){return Err("missing instrument attestation".into())}
        let expected=x.manifest.cell_events();
        let mut seen=BTreeSet::new();
        for c in &x.cells{if !expected.contains(&c.event)||!scoped(c)||!seen.insert(c.event.clone()){
            return Err("bad or duplicate instrument cell".into())
        }}
        let world=x.manifest.world.clone();
        let k=format!("evidence:{ledger}");
        if !self.book.contains_key(&k){self.evidence_init(ledger)?;}
        let mut batch=vec![json!({"op":"source","source":{"id":x.source,"world":world,"attestation":x.attestation}})];
        let observe=|e:Event,truth:Truth,extent:Extent,name:&str,locator:&str,payload:String|->Value{
            let dig=digest(&payload);
            json!({"op":"observe","observation":{"source":x.source,"artifact":name,"artifact_digest":dig,"evidence_locator":locator,"event":e,"truth":truth,"extent":extent},"artifact":{"payload":payload,"digest":dig}})
        };
        let payload=serde_json::to_string(&ManifestArtifact{schema:"a9x-scene-manifest-v1".into(),manifest:x.manifest})?;
        batch.push(observe(manifest_event(&world),Truth::Positive,Extent::WitnessedOccurrence,"a9x-manifest-v1","manifest",payload));
        for c in x.cells{
            let payload=serde_json::to_string(&CellArtifact{schema:"a9x-cell-v1".into(),event:c.event.clone(),truth:c.truth,extent:c.extent.clone()})?;
            batch.push(observe(c.event,c.truth,c.extent,"a9x-cell-v1","cell",payload));
        }
        self.evidence_ingest_batch(ledger,batch)?;
        if seen.len()!=expected.len(){
            return Ok(json!({"status":"partial_observation_retained","world":world,"ledger":ledger,"missing_cells":expected.len()-seen.len(),"world_truth_attested":false,"external_source_authenticated":false}))
        }
        self.a9x_scene_view(ledger,&world)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn manifest()->SceneManifest{
        SceneManifest{world:"world".into(),objects:vec!["x".into(),"y".into()],classes:vec!["class".into()],
            places:["east".into(),"west".into()],times:["first".into(),"middle".into(),"last".into()],
            aliases:vec![AliasAnchor{kind:AliasKind::Class,id:"class".into(),text:"moss token".into()},
                AliasAnchor{kind:AliasKind::Place,id:"east".into(),text:"yard".into()}]}
    }
    fn payload(m:SceneManifest,partial:bool)->Value{
        let mut cells=m.cell_events().into_iter().map(|e|{
            let yes=e.agent.0=="x"&&((e.predicate==CLASS_PREDICATE)||
                (e.theme.0=="east"&&e.time.0!="middle"));
            CellObservation{event:e,truth:if yes{Truth::Positive}else{Truth::Negative},
                extent:if yes{Extent::WitnessedOccurrence}else{Extent::FullNegativeCoverage}}
        }).collect::<Vec<_>>();
        if partial{cells.pop();}
        json!({"source":"authored-sensor","attestation":"finite authored simulated instrument", "manifest":m,"cells":cells})
    }
    struct Temp(std::path::PathBuf);
    impl Temp{fn new()->Self{let mut b=[0u8;12];getrandom::fill(&mut b).unwrap();let p=std::env::temp_dir().join(format!("idea-a9x-scene-{:02x?}",b).replace(['[',']',' ',','],""));std::fs::create_dir(&p).unwrap();Self(p)}}
    impl Drop for Temp{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    fn cell_mutation(e:&Event,source:&str,t:Truth,old:Option<usize>,bad:bool)->Value{
        let extent=match t{Truth::Positive=>Extent::WitnessedOccurrence,Truth::Negative=>Extent::FullNegativeCoverage};
        let payload=serde_json::to_string(&CellArtifact{schema:if bad{"wrong".into()}else{"a9x-cell-v1".into()},event:e.clone(),truth:t,extent:extent.clone()}).unwrap();
        let d=digest(&payload);
        let observation=json!({"source":source,"artifact":"a9x-cell-v1","artifact_digest":d,"evidence_locator":"cell","event":e,"truth":t,"extent":extent});
        let artifact=json!({"payload":payload,"digest":d});
        if let Some(i)=old{json!({"op":"correct","old":i,"replacement":observation,"artifact":artifact,"reason":"instrument correction"})}
        else{json!({"op":"observe","observation":observation,"artifact":artifact})}
    }
    #[test]fn a9x_complete_grounded_scene_cold_and_explicit_revisions(){
        let t=Temp::new();let path=t.0.join("idea.grafeo");let mut s=Store::open(&path).unwrap();
        let view=s.a9x_scene_ingest("l",payload(manifest(),false)).unwrap();
        let scene=s.a9x_scene("l","world").unwrap();
        assert_eq!(view,serde_json::to_value(&scene).unwrap());
        assert_eq!(scene.world_signature("class","east").unwrap(),vec![0,13]);
        assert_eq!(scene.evidence.len(),15);
        assert_eq!(scene.grounded_aliases().unwrap().len(),2);
        let e=event("world",OCCUPANCY_PREDICATE,"x","east","last");
        let old=scene.evidence.iter().find(|x|x.event==e).unwrap().record_id;
        s.evidence_apply("l",cell_mutation(&e,"authored-sensor",Truth::Negative,Some(old),false)).unwrap();
        let corrected=s.a9x_scene("l","world").unwrap();
        assert_eq!(corrected.world_signature("class","east").unwrap(),vec![0,9]);
        assert_ne!(scene.revision_digest,corrected.revision_digest);
        assert_ne!(scene.scene_digest,corrected.scene_digest);
        s.close().unwrap();
        let s=Store::open(&path).unwrap();
        assert_eq!(s.a9x_scene("l","world").unwrap(),corrected);
        s.close().unwrap();
    }
    #[test]fn a9x_missing_or_conflicting_cells_fail_closed(){
        let t=Temp::new();let path=t.0.join("idea.grafeo");let mut s=Store::open(&path).unwrap();
        assert_eq!(s.a9x_scene_ingest("partial",payload(manifest(),true)).unwrap()["status"],"partial_observation_retained");
        assert!(s.a9x_scene("partial","world").is_err());
        s.a9x_scene_ingest("conflict",payload(manifest(),false)).unwrap();
        let e=event("world",OCCUPANCY_PREDICATE,"x","east","last");
        s.evidence_apply("conflict",json!({"op":"source","source":{"id":"other","world":"world","attestation":"second source"}})).unwrap();
        s.evidence_apply("conflict",cell_mutation(&e,"other",Truth::Negative,None,false)).unwrap();
        assert!(s.a9x_scene("conflict","world").is_err());
        s.close().unwrap();
    }
    #[test]fn a9x_valid_a8_hash_not_valid_cell_artifact_and_out_of_domain_rejected(){
        let t=Temp::new();let path=t.0.join("idea.grafeo");let mut s=Store::open(&path).unwrap();
        s.a9x_scene_ingest("l",payload(manifest(),false)).unwrap();
        let scene=s.a9x_scene("l","world").unwrap();
        let e=event("world",OCCUPANCY_PREDICATE,"x","east","last");
        let old=scene.evidence.iter().find(|x|x.event==e).unwrap().record_id;
        s.evidence_apply("l",cell_mutation(&e,"authored-sensor",Truth::Negative,Some(old),true)).unwrap();
        assert!(s.a9x_scene("l","world").is_err());
        let mut m=manifest();m.times[2]=m.times[0].clone();
        assert!(s.a9x_scene_ingest("bad",payload(m,false)).is_err());
        s.close().unwrap();
    }
}
