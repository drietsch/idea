//! A9z staged projection over authenticated A8 ledger views.
//! No Grafeo mutation, no sensor authenticity claim, no word-to-procedure map.
//! For canonical integration, use the actual Store evidence_view and artifact
//! lookup, as specified in README. In this isolated crate tests use A8 Ledger.

#[path = "../../../../Rust-Research/src/idea/evidence.rs"]
pub mod a8;
use a8::{Entity, Event, Extent, Observation, Record, Time, Truth, World};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub type Result<T> = std::result::Result<T, String>;
const MAX_RECORDS: usize = 2048;
const MAX_ARTIFACT_BYTES: usize = 1_048_576;
const MAX_WITNESSES_PER_OBJECT: usize = 32;
const MANIFEST: &str = "a9z-interval-manifest";
const MEMBER: &str = "a9z-class-member";
const SAMPLE: &str = "a9z-site-sample";
const TRANSITION: &str = "a9z-directed-transition";
const COVERAGE: &str = "a9z-unlisted-transition";
const MANIFEST_TIME: &str = "a9z-manifest-scope";

fn gid(s: &str) -> bool {
    !s.is_empty() && s.len() <= 160 && !s.contains(':') && !s.chars().any(char::is_control)
}
fn digest(x: &[u8]) -> String { format!("{:x}", Sha256::digest(x)) }
fn sha<T: Serialize + ?Sized>(x: &T) -> Result<String> {
    Ok(digest(&serde_json::to_vec(x).map_err(|e| e.to_string())?))
}
fn unique<T: Ord>(x: &[T]) -> bool { x.iter().collect::<BTreeSet<_>>().len() == x.len() }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all="snake_case")]
pub enum AliasKind { Class, Place, Interval }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct AliasAnchor { pub kind: AliasKind, pub id: String, pub text: String }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct IntervalAnchor { pub id: String, pub start: u8, pub end: u8 }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub ledger: String,
    pub world: String,
    pub objects: Vec<String>,
    pub classes: Vec<String>,
    pub places: [String; 2],
    pub clock: [u8; 2],
    pub intervals: Vec<IntervalAnchor>,
    pub aliases: Vec<AliasAnchor>,
}
impl Manifest {
    pub fn validate(&self) -> Result<()> {
        if !gid(&self.ledger) || !gid(&self.world) || !(1..=4).contains(&self.objects.len())
            || !(1..=8).contains(&self.classes.len()) || !(1..=8).contains(&self.intervals.len())
            || !(1..=64).contains(&self.aliases.len()) || self.clock[0]>=self.clock[1] || self.clock[1]>20
        { return Err("invalid manifest or bounded clock/object/class/interval/alias count".into()); }
        let typed=self.objects.iter().chain(&self.classes).chain(&self.places)
            .chain(self.intervals.iter().map(|i|&i.id)).collect::<Vec<_>>();
        if !unique(&typed)||typed.iter().any(|id|!gid(id)) || typed.iter().any(|id|**id==self.world) {
            return Err("duplicate or ambiguous typed identity".into());
        }
        for i in &self.intervals {
            if i.start<self.clock[0] || i.end>self.clock[1] || i.start>=i.end {
                return Err("invalid interval (a,b]".into());
            }
        }
        if !unique(&self.aliases) {return Err("duplicate alias evidence".into())}
        for a in &self.aliases {
            if a.text.is_empty() || a.text.trim()!=a.text || a.text.len()>160 || a.text.chars().any(char::is_control)
                || match a.kind {
                    AliasKind::Class=>!self.classes.contains(&a.id), AliasKind::Place=>!self.places.contains(&a.id),
                    AliasKind::Interval=>!self.intervals.iter().any(|i|i.id==a.id),
                } {return Err("invalid independently grounded alias".into())}
        }
        Ok(())
    }
    fn interval(&self,id:&str)->Result<&IntervalAnchor> {
        self.intervals.iter().find(|i|i.id==id).ok_or_else(||"unbound interval".into())
    }
    fn site(&self,id:&str)->Result<bool>{
        if id==self.places[0]{Ok(false)}else if id==self.places[1]{Ok(true)}else{Err("outside declared site pair".into())}
    }
    fn has_object(&self,id:&str)->bool{self.objects.iter().any(|x|x==id)}
}

/// The coverage event is a NEGATIVE / FullNegativeCoverage observation:
/// there are no additional unlisted transitions in this exact certificate's
/// scope. Its payload lists the positive transition record IDs separately;
/// it is not a negative claim that the interval contains no transitions.
/// Each endpoint record ID is an explicit positive sample of its named site.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag="schema",deny_unknown_fields)]
pub enum Payload {
    #[serde(rename="a9z-interval-manifest-v1")] Manifest { manifest: Manifest },
    #[serde(rename="a9z-class-cell-v1")] Member { world:String, object:String, class:String, member:bool },
    #[serde(rename="a9z-site-sample-v1")] Sample { world:String, object:String, site:String, time:u8, present:bool },
    #[serde(rename="a9z-directed-transition-v1")] Transition { world:String, object:String, from:String, to:String, time:u8 },
    #[serde(rename="a9z-directed-transition-absence-v1")] TransitionAbsent { world:String, object:String, from:String, to:String, time:u8 },
    #[serde(rename="a9z-complete-transition-log-v1")]
    Coverage { world:String, object:String, places:[String;2], interval:String, start:u8, end:u8,
        start_site:String, end_site:String, start_sample_record:usize, end_sample_record:usize,
        transition_records:Vec<usize>,
    },
}
fn event(w:&str,p:&str,obj:&str,theme:&str,t:String,recipient:Option<&str>)->Event {
    Event{world:World(w.into()),predicate:p.into(),agent:Entity(obj.into()),theme:Entity(theme.into()),time:Time(t),recipient:recipient.map(|s|Entity(s.into()))}
}
fn time(t:u8)->String{format!("tick-{t:02}")}
fn polarity(v:bool)->(Truth,Extent){if v{(Truth::Positive,Extent::WitnessedOccurrence)}else{(Truth::Negative,Extent::FullNegativeCoverage)}}
impl Payload {
    fn expected(&self)->(Event,Truth,Extent,&'static str,&'static str) {
        let (e,b,artifact,loc)=match self {
            Self::Manifest{manifest:m}=>(event(&m.world,MANIFEST,&m.world,&m.world,MANIFEST_TIME.into(),None),true,"a9z-interval-manifest-v1","manifest"),
            Self::Member{world,object,class,member}=>(event(world,MEMBER,object,class,MANIFEST_TIME.into(),None),*member,"a9z-class-cell-v1","class"),
            Self::Sample{world,object,site,time:t,present}=>(event(world,SAMPLE,object,site,time(*t),None),*present,"a9z-site-sample-v1","sample"),
            Self::Transition{world,object,from,to,time:t}=>(event(world,TRANSITION,object,from,time(*t),Some(to)),true,"a9z-directed-transition-v1","transition"),
            Self::TransitionAbsent{world,object,from,to,time:t}=>(event(world,TRANSITION,object,from,time(*t),Some(to)),false,"a9z-directed-transition-absence-v1","transition-absence"),
            Self::Coverage{world,object,places,interval,..}=>(event(world,COVERAGE,object,&places[0],format!("interval-{interval}"),Some(&places[1])),false,"a9z-complete-transition-log-v1","complete-log"),
        };
        let (truth,extent)=polarity(b);(e,truth,extent,artifact,loc)
    }
    /// Constructs the exact A8 `observe` payload components; source registration
    /// is handled separately by the caller. The A8 API validates every append.
    pub fn observation(&self,source:&str)->Result<(Observation,ArtifactData)> {
        if !gid(source){return Err("invalid source ID".into())}
        let payload=serde_json::to_string(self).map_err(|e|e.to_string())?;
        let artifact_digest=digest(payload.as_bytes());
        let(e,truth,extent,name,locator)=self.expected();
        Ok((Observation{event:e,truth,extent,source:source.into(),artifact:name.into(),artifact_digest:artifact_digest.clone(),evidence_locator:locator.into()},
            ArtifactData{payload,digest:artifact_digest}))
    }
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactData { pub payload:String,pub digest:String }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRecord { pub kind:String,pub value:ArtifactData,pub links:BTreeMap<String,String> }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LedgerView {
    schema:String,revision:usize,revision_digest:String,records:Vec<Record>,
    hypothesis_sets:Vec<String>,source_attestation:String,
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
pub struct EvidenceRef {
    pub id:String,pub record_id:usize,pub source:String,pub source_record_id:usize,
    pub source_record_sha256:String,pub artifact_digest:String,pub record_sha256:String,
    pub locator:String,pub event:Event,pub truth:Truth,pub extent:Extent,
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct SampleRecord { record:EvidenceRef,time:u8,site:bool,present:bool }
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct TransitionRecord { record:EvidenceRef,time:u8,from:bool,to:bool }
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct CoverageRecord {
    record:EvidenceRef,interval:String,start:u8,end:u8,start_site:bool,end_site:bool,
    start_sample_record:usize,end_sample_record:usize,transition_records:Vec<usize>,
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,Default)]
struct ObjectRecord {
    samples:Vec<SampleRecord>,witnesses:Vec<TransitionRecord>,negative_transitions:Vec<TransitionRecord>,certificates:Vec<CoverageRecord>,
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
pub struct DirectedWitness {pub id:String,pub record_id:usize,pub time:u8,pub toward:bool}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
pub struct CoveragePin {
    pub id:String,pub record_id:usize,pub start:u8,pub end:u8,pub witness_ids:Vec<String>,
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
pub struct VerifiedIntervalObject {
    pub object_id:String,pub member:bool,pub witnesses:Vec<DirectedWitness>,pub coverage:Option<CoveragePin>,
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
pub struct GroundedAlias { pub kind:AliasKind,pub id:String,pub text:String,pub evidence_id:String }
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
pub struct ProjectedScene {
    manifest:Manifest,ledger:String,revision:usize,revision_digest:String,
    membership:BTreeMap<String,BTreeMap<String,bool>>,objects:BTreeMap<String,ObjectRecord>,
    evidence:Vec<EvidenceRef>,scene_digest:String,
    world_truth_attested:bool,external_source_authenticated:bool,
}
impl ProjectedScene {
    pub fn manifest(&self)->&Manifest {&self.manifest}
    pub fn ledger(&self)->&str {&self.ledger}
    pub fn revision(&self)->usize {self.revision}
    pub fn revision_digest(&self)->&str {&self.revision_digest}
    pub fn scene_digest(&self)->&str {&self.scene_digest}
    pub fn evidence(&self)->&[EvidenceRef]{&self.evidence}
    pub fn grounded_aliases(&self)->Result<Vec<GroundedAlias>>{
        let mf=self.evidence.first().ok_or("missing manifest evidence")?;
        self.manifest.aliases.iter().enumerate().map(|(i,a)|Ok(GroundedAlias{
            kind:a.kind.clone(),id:a.id.clone(),text:a.text.clone(),evidence_id:sha(&(&self.ledger,&self.revision_digest,mf,i,a))?,
        })).collect()
    }
    pub fn object_views(&self,class:&str,place:&str,interval:&str)->Result<Vec<VerifiedIntervalObject>>{
        let group=self.membership.get(class).ok_or("unbound class")?;
        if !group.values().any(|m|*m){return Err("empty restrictor outside pilot".into())}
        let site=self.manifest.site(place)?;let i=self.manifest.interval(interval)?;
        self.manifest.objects.iter().map(|o|{
            let data=&self.objects[o];
            let witnesses=data.witnesses.iter().filter(|w|i.start<w.time&&w.time<=i.end).map(|w|DirectedWitness{
                id:w.record.id.clone(),record_id:w.record.record_id,time:w.time,toward:w.to==site,
            }).collect::<Vec<_>>();
            let coverage=data.certificates.iter().find(|c|c.interval==interval).map(|c|CoveragePin{
                id:c.record.id.clone(),record_id:c.record.record_id,start:c.start,end:c.end,
                witness_ids:witnesses.iter().map(|w|w.id.clone()).collect(),
            });
            Ok(VerifiedIntervalObject{object_id:o.clone(),member:group[o],witnesses,coverage})
        }).collect()
    }
    /// Exact fully observed finite signature used for measurement admission.
    /// It is not constructed from point interpolation or partial evidence.
    pub fn complete_signature(&self,class:&str,place:&str,interval:&str,length:u8)->Result<Vec<u8>>{
        if !matches!(length,4|5)||self.manifest.clock!=[0,length-1]{return Err("complete signature clock outside frozen training/test horizons".into())}
        let i=self.manifest.interval(interval)?;if i.start!=0||i.end!=length-1{return Err("complete signature requires exact whole-clock interval".into())}
        let site=self.manifest.site(place)?;let group=self.membership.get(class).ok_or("unbound class")?;
        if !group.values().any(|m|*m){return Err("empty restrictor outside pilot".into())}
        let mut out=Vec::new();
        for object in &self.manifest.objects{
            let data=&self.objects[object];let cert=data.certificates.iter().find(|c|c.interval==interval).ok_or("complete signature requires all object coverage")?;
            let mut state=cert.start_site;let mut bits=if group[object]{1u8<<length}else{0};
            if state==site{bits|=1;}
            for t in 1..length{if let Some(w)=data.witnesses.iter().find(|w|w.time==t){if w.from!=state{return Err("complete signature continuity mismatch".into())}state=w.to;}
                if state==site{bits|=1u8<<t;}}
            if state!=cert.end_site{return Err("complete signature endpoint mismatch".into())}
            out.push(bits);
        }
        out.sort_unstable();Ok(out)
    }
    /// Generic subsequence program, not English binding. No positive event
    /// inferred from endpoints alone; no negative without exact coverage.
    pub fn evaluate(&self,class:&str,place:&str,interval:&str,program:&[bool])->Result<Vec<ObjectOutcome>>{
        if !(1..=2).contains(&program.len()){return Err("interval program length outside declared grammar".into())}
        self.object_views(class,place,interval)?.into_iter().map(|o|{
            let mut j=0;let mut witness_ids=Vec::new();
            for w in &o.witnesses{if w.toward==program[j]{j+=1;witness_ids.push(w.id.clone());if j==program.len(){break}}}
            let answer=if j==program.len(){Some(true)}else if o.coverage.is_some(){Some(false)}else{None};
            let coverage_id=if answer==Some(false){o.coverage.map(|x|x.id)}else{None};
            if answer!=Some(true){witness_ids.clear();}
            Ok(ObjectOutcome{object_id:o.object_id,member:o.member,answer,witness_ids,coverage_id})
        }).collect()
    }
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
pub struct ObjectOutcome {pub object_id:String,pub member:bool,pub answer:Option<bool>,pub witness_ids:Vec<String>,pub coverage_id:Option<String>}

fn validate_active<T>(ledger:&str,revision_digest:&str,i:usize,o:&Observation,records:&[Record],lookup:&mut T)->Result<(Payload,EvidenceRef)>
where T:FnMut(&str)->Result<ArtifactRecord>{
    let (source_id,source)=records[..i].iter().enumerate().find(|(_,r)|matches!(r,Record::Source(s)if s.id==o.source&&s.world==o.event.world)).ok_or("source not registered before observation")?;
    if !matches!(source,Record::Source(s)if gid(&s.id)&&!s.attestation.trim().is_empty()){return Err("invalid source attestation".into())}
    let ar=lookup(&o.artifact_digest)?;
    if ar.kind!="IdeaEvidenceArtifact"||ar.links!=BTreeMap::from([("LEDGER".into(),format!("evidence:{ledger}"))])
        || ar.value.digest!=o.artifact_digest||ar.value.payload.is_empty()||ar.value.payload.len()>MAX_ARTIFACT_BYTES
        || digest(ar.value.payload.as_bytes())!=o.artifact_digest {return Err("artifact kind/link/hash/bytes mismatch".into())}
    let payload:Payload=serde_json::from_str(&ar.value.payload).map_err(|e|e.to_string())?;
    let (e,truth,extent,name,loc)=payload.expected();
    if o.event!=e||o.truth!=truth||o.extent!=extent||o.artifact!=name||o.evidence_locator!=loc{return Err("typed artifact not bound to exact A8 event, truth, extent and locator".into())}
    let record_sha256=sha(&records[i])?;let source_record_sha256=sha(source)?;
    let id=sha(&(ledger,revision_digest,i,&record_sha256,&source_record_sha256,&o.artifact_digest))?;
    Ok((payload,EvidenceRef{id,record_id:i,source:o.source.clone(),source_record_id:source_id,source_record_sha256,
        artifact_digest:o.artifact_digest.clone(),record_sha256,locator:o.evidence_locator.clone(),event:o.event.clone(),truth:o.truth,extent:o.extent.clone()}))
}

/// `view` MUST originate from actual Store::evidence_view, not caller JSON.
/// `lookup` reads the corresponding real immutable Store graph artifact.
/// The staged crate cannot authenticate that origin; tests exercise the exact
/// A8 record/artifact wire shapes with a real pure A8 Ledger as producer.
pub fn project_verified_view<T>(ledger:&str,world:&str,at:Option<usize>,view:serde_json::Value,mut lookup:T)->Result<ProjectedScene>
where T:FnMut(&str)->Result<ArtifactRecord>{
    if !gid(ledger)||!gid(world){return Err("invalid requested identity".into())}
    let v:LedgerView=serde_json::from_value(view).map_err(|e|e.to_string())?;
    if v.schema!="a8-v1"||v.source_attestation!="caller_supplied_not_independently_authenticated"||v.revision!=v.records.len()
        || v.revision>MAX_RECORDS||sha(&v.records)?!=v.revision_digest||v.hypothesis_sets.iter().any(|x|!gid(x)){
        return Err("A8 ledger schema/revision/hash/bound mismatch".into());
    }
    let revision=at.unwrap_or(v.revision);
    if revision==0||revision>v.revision||v.records.get(revision).is_some_and(|r|matches!(r,Record::Supersession{replacement,..}if replacement.0+1==revision)){
        return Err("invalid or split A8 correction revision".into())
    }
    let records=&v.records[..revision];let revision_digest=sha(records)?;
    let mut inactive=BTreeSet::new();let mut sources=BTreeSet::new();
    for (i,r) in records.iter().enumerate(){match r{
        Record::Source(s)=>{if !gid(&s.id)||!gid(&s.world.0)||s.attestation.trim().is_empty()||!sources.insert(s.id.clone()){return Err("invalid/duplicate source".into())}},
        Record::Supersession{old,replacement,reason}=>{
            if replacement.0+1!=i||old.0>=replacement.0||reason.trim().is_empty()||!inactive.insert(old.0){return Err("invalid correction lineage".into())}
            match (records.get(old.0),records.get(replacement.0)){
                (Some(Record::Observed(a)),Some(Record::Observed(b)))if a.source==b.source&&a.event==b.event&&a.artifact_digest!=b.artifact_digest=>{},
                _=>return Err("correction does not replace same source/event with new evidence".into()),
            }
        }, _=>{},
    }}
    // Distinct immutable A8 Observed records only; projected passage/lexical
    // claims cannot supply interval evidence under any circumstance.
    let mut entries=Vec::new();let mut event_ids=BTreeSet::new();
    for (i,r)in records.iter().enumerate(){
        let Record::Observed(o)=r else{continue};
        if inactive.contains(&i)||o.event.world.0!=world||!o.event.predicate.starts_with("a9z-"){continue}
        if !event_ids.insert(o.event.clone()){return Err("duplicate/conflicting active A9z event".into())}
        entries.push(validate_active(ledger,&revision_digest,i,o,records,&mut lookup)?);
    }
    let manifests=entries.iter().enumerate().filter(|(_,e)|matches!(e.0,Payload::Manifest{..})).map(|(n,_)|n).collect::<Vec<_>>();
    if manifests.len()!=1{return Err("exactly one active interval manifest required".into())}
    let mf=entries.remove(manifests[0]);let Payload::Manifest{manifest}=mf.0 else{unreachable!()};
    manifest.validate()?;
    if manifest.world!=world||manifest.ledger!=ledger{return Err("manifest world/ledger mismatch".into())}
    let mut evidence=vec![mf.1];let mut membership=manifest.classes.iter().map(|c|(c.clone(),BTreeMap::new())).collect::<BTreeMap<_,_>>();
    let mut objects=manifest.objects.iter().map(|o|(o.clone(),ObjectRecord::default())).collect::<BTreeMap<_,_>>();
    for (p,e) in entries {
        evidence.push(e.clone());
        match p {
            Payload::Manifest{..}=>return Err("duplicate manifest".into()),
            Payload::Member{world:w,object,class,member}=>{
                if w!=world||!manifest.has_object(&object){return Err("class cell mismatched identity".into())}
                if membership.get_mut(&class).ok_or("unknown class")?.insert(object,member).is_some(){return Err("duplicate class cell".into())}
            },
            Payload::Sample{world:w,object,site,time,present}=>{
                if w!=world||time<manifest.clock[0]||time>manifest.clock[1]{return Err("sample outside world/time scope".into())}
                let site=manifest.site(&site)?;let s=objects.get_mut(&object).ok_or("sample object absent")?;
                s.samples.push(SampleRecord{record:e,time,site,present});
            },
            Payload::Transition{world:w,object,from,to,time}=>{
                if w!=world||time<=manifest.clock[0]||time>manifest.clock[1]{return Err("transition outside measured clock scope".into())}
                let from=manifest.site(&from)?;let to=manifest.site(&to)?;
                if from==to{return Err("transition must change sites".into())}
                objects.get_mut(&object).ok_or("transition object absent")?.witnesses.push(TransitionRecord{record:e,time,from,to});
            },
            Payload::TransitionAbsent{world:w,object,from,to,time}=>{
                if w!=world||time<=manifest.clock[0]||time>manifest.clock[1]{return Err("negative transition outside measured clock scope".into())}
                let from=manifest.site(&from)?;let to=manifest.site(&to)?;
                if from==to{return Err("negative transition must identify different sites".into())}
                objects.get_mut(&object).ok_or("negative transition object absent")?.negative_transitions.push(TransitionRecord{record:e,time,from,to});
            },
            Payload::Coverage{world:w,object,places,interval,start,end,start_site,end_site,start_sample_record,end_sample_record,transition_records}=>{
                if w!=world||places!=manifest.places{return Err("coverage world/site pair mismatch".into())}
                let i=manifest.interval(&interval)?;if start!=i.start||end!=i.end{return Err("coverage interval identity/bounds mismatch".into())}
                let start_site=manifest.site(&start_site)?;let end_site=manifest.site(&end_site)?;
                if transition_records.len()>MAX_WITNESSES_PER_OBJECT||!unique(&transition_records){return Err("invalid listed transition inventory".into())}
                objects.get_mut(&object).ok_or("coverage object absent")?.certificates.push(CoverageRecord{
                    record:e,interval,start,end,start_site,end_site,start_sample_record,end_sample_record,transition_records,
                });
            },
        }
    }
    for cells in membership.values(){if cells.keys().cloned().collect::<BTreeSet<_>>()!=manifest.objects.iter().cloned().collect(){return Err("missing explicit positive/negative class membership".into())}}
    for object in objects.values_mut(){validate_object(object,&manifest)?}
    let mut result=ProjectedScene{manifest,ledger:ledger.into(),revision,revision_digest,membership,objects,evidence,scene_digest:String::new(),world_truth_attested:false,external_source_authenticated:false};
    result.scene_digest=sha(&result)?;Ok(result)
}

fn validate_object(obj:&mut ObjectRecord,m:&Manifest)->Result<()> {
    if obj.witnesses.len()+obj.negative_transitions.len()>MAX_WITNESSES_PER_OBJECT{return Err("transition witness bound".into())}
    obj.samples.sort_by_key(|s|(s.time,s.site));obj.witnesses.sort_by_key(|w|w.time);obj.negative_transitions.sort_by_key(|w|(w.time,w.from,w.to));obj.certificates.sort_by(|a,b|a.interval.cmp(&b.interval));
    if obj.witnesses.windows(2).any(|x|x[0].time==x[1].time)||obj.samples.windows(2).any(|x|(x[0].time,x[0].site)==(x[1].time,x[1].site))||obj.negative_transitions.windows(2).any(|x|(x[0].time,x[0].from,x[0].to)==(x[1].time,x[1].from,x[1].to))||obj.certificates.windows(2).any(|x|x[0].interval==x[1].interval){return Err("duplicate or competing object evidence".into())}
    for c in &obj.certificates {
        // Endpoint records must be independently witnessed positive facts, not
        // merely an inferred state or caller-provided occupancy bit.
        for (rid,t,site) in [(c.start_sample_record,c.start,c.start_site),(c.end_sample_record,c.end,c.end_site)]{
            if !obj.samples.iter().any(|s|s.record.record_id==rid&&s.record.record_id<c.record.record_id&&s.record.source==c.record.source&&s.time==t&&s.site==site&&s.present){return Err("coverage endpoint does not reference active witnessed sample".into())}
        }
        let inside=obj.witnesses.iter().filter(|w|c.start<w.time&&w.time<=c.end).collect::<Vec<_>>();
        if inside.iter().any(|w|w.record.record_id>=c.record.record_id||w.record.source!=c.record.source)||inside.iter().map(|w|w.record.record_id).collect::<Vec<_>>()!=c.transition_records{return Err("coverage transition inventory/order differs from all active in-scope witnesses".into())}
        let mut state=c.start_site;
        for w in inside {if w.from!=state{return Err("complete transition log continuity mismatch".into())}state=w.to;}
        if state!=c.end_site{return Err("coverage end state mismatch".into())}
    }
    // Dynamic programming over two states. A partial witness list need not be
    // exhaustive, but must be compatible with some trajectory. Covered ticks
    // permit a change only when their witnessed transition is included.
    let valid_sample=|t:u8,site:bool|obj.samples.iter().filter(|s|s.time==t).all(|s|s.present==(s.site==site));
    let mut possible=[valid_sample(m.clock[0],false),valid_sample(m.clock[0],true)];
    for t in (m.clock[0]+1)..=m.clock[1] {
        let witness=obj.witnesses.iter().find(|w|w.time==t);
        let covered=obj.certificates.iter().any(|c|c.start<t&&t<=c.end);
        let mut next=[false;2];
        for before in [false,true] {for after in [false,true] {
            if !possible[before as usize]||!valid_sample(t,after)||obj.negative_transitions.iter().any(|w|w.time==t&&w.from==before&&w.to==after){continue}
            if let Some(w)=witness {if w.from!=before||w.to!=after{continue}} else if covered&&before!=after{continue}
            next[after as usize]=true;
        }}
        if !next[0]&&!next[1]{return Err("samples/witnesses/coverage admit no compatible binary trajectory".into())}
        possible=next;
    }
    if !possible[0]&&!possible[1]{return Err("inconsistent point samples".into())}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a8::{Ledger, ObservationSource, RecordId};
    use serde_json::json;
    #[derive(Default)]
    struct Fixture { ledger:Ledger,artifacts:BTreeMap<String,ArtifactRecord> }
    impl Fixture {
        fn new()->Self{let mut f=Self::default();f.source("instrument");f}
        fn source(&mut self,source:&str){self.ledger.source(ObservationSource{id:source.into(),world:World("world".into()),attestation:"authored simulation instrumentation".into()}).unwrap();}
        fn put(&mut self,a:ArtifactData){self.artifacts.insert(a.digest.clone(),ArtifactRecord{kind:"IdeaEvidenceArtifact".into(),value:a,links:BTreeMap::from([("LEDGER".into(),"evidence:ledger".into())])});}
        fn push_from(&mut self,source:&str,p:Payload)->usize{let(o,a)=p.observation(source).unwrap();self.put(a);self.ledger.observe(o).unwrap().0}
        fn push(&mut self,p:Payload)->usize{self.push_from("instrument",p)}
        fn view(&self)->serde_json::Value {json!({"schema":"a8-v1","revision":self.ledger.records().len(),"revision_digest":sha(self.ledger.records()).unwrap(),"records":self.ledger.records(),"hypothesis_sets":[],"source_attestation":"caller_supplied_not_independently_authenticated"})}
        fn project(&self,at:Option<usize>)->Result<ProjectedScene>{project_verified_view("ledger","world",at,self.view(),|d|self.artifacts.get(d).cloned().ok_or_else(||"artifact not found".into()))}
        fn same_label_correct(&mut self,id:usize,p:Payload)->usize{
            let(mut o,mut a)=p.observation("instrument").unwrap();a.payload.push('\n');a.digest=digest(a.payload.as_bytes());o.artifact_digest=a.digest.clone();self.put(a);
            self.ledger.correct(RecordId(id),o,"instrument remeasured same value".into()).unwrap().0
        }
    }
    fn manifest(objects:&[&str],start:u8,end:u8)->Manifest {Manifest{
        ledger:"ledger".into(),world:"world".into(),objects:objects.iter().map(|x|(*x).into()).collect(),classes:vec!["class".into()],places:["outside".into(),"inside".into()],clock:[0,20],
        intervals:vec![IntervalAnchor{id:"scope".into(),start,end}],aliases:vec![AliasAnchor{kind:AliasKind::Class,id:"class".into(),text:"token".into()},AliasAnchor{kind:AliasKind::Place,id:"inside".into(),text:"yard".into()},AliasAnchor{kind:AliasKind::Interval,id:"scope".into(),text:"window".into()}],
    }}
    fn member(o:&str,v:bool)->Payload {Payload::Member{world:"world".into(),object:o.into(),class:"class".into(),member:v}}
    fn sample(o:&str,t:u8,site:&str,present:bool)->Payload{Payload::Sample{world:"world".into(),object:o.into(),site:site.into(),time:t,present}}
    fn transition(o:&str,t:u8,from:&str,to:&str)->Payload{Payload::Transition{world:"world".into(),object:o.into(),time:t,from:from.into(),to:to.into()}}
    fn coverage(o:&str,start:u8,end:u8,start_site:&str,end_site:&str,sr:usize,er:usize,ts:Vec<usize>)->Payload{
        Payload::Coverage{world:"world".into(),object:o.into(),places:["outside".into(),"inside".into()],interval:"scope".into(),start,end,start_site:start_site.into(),end_site:end_site.into(),start_sample_record:sr,end_sample_record:er,transition_records:ts}
    }
    fn basic(start:u8,end:u8)->Fixture {let mut f=Fixture::new();f.push(Payload::Manifest{manifest:manifest(&["item"],start,end)});f.push(member("item",true));f}
    fn answer(f:&Fixture)->Result<Option<bool>>{Ok(f.project(None)?.evaluate("class","inside","scope",&[false,true])?[0].answer)}
    #[test]
    fn identical_samples_unknown_then_divergent_evidence(){
        let mut a=basic(10,20);let mut b=basic(10,20);
        for f in [&mut a,&mut b]{f.push(sample("item",0,"inside",true));f.push(sample("item",10,"inside",true));f.push(sample("item",20,"inside",true));}
        assert_eq!(answer(&a),Ok(None));assert_eq!(answer(&b),Ok(None));
        let leave=b.push(transition("item",12,"inside","outside"));let enter=b.push(transition("item",17,"outside","inside"));
        assert_eq!(answer(&b),Ok(Some(true)));
        let sc=b.project(None).unwrap();let e=sc.evaluate("class","inside","scope",&[false,true]).unwrap();assert_eq!(e[0].witness_ids.len(),2);assert!(e[0].coverage_id.is_none());
        a.push(coverage("item",10,20,"inside","inside",4,5,vec![]));assert_eq!(answer(&a),Ok(Some(false)));
        let e=a.project(None).unwrap().evaluate("class","inside","scope",&[false,true]).unwrap();assert!(e[0].coverage_id.is_some());assert!(e[0].witness_ids.is_empty());
        b.push(coverage("item",10,20,"inside","inside",4,5,vec![leave,enter]));assert_eq!(answer(&b),Ok(Some(true)));
    }
    #[test]
    fn complete_log_needs_exact_positive_endpoints_and_prior_same_source_witnesses(){
        let mut f=basic(10,20);let sr=f.push(sample("item",10,"inside",true));let er=f.push(sample("item",20,"inside",true));
        f.source("other");let leave=f.push_from("other",transition("item",12,"inside","outside"));let enter=f.push(transition("item",17,"outside","inside"));
        assert_eq!(answer(&f),Ok(Some(true))); // independent compatible witnesses are allowed for a partial positive
        f.push(coverage("item",10,20,"inside","inside",sr,er,vec![leave,enter]));assert!(answer(&f).is_err());
        let mut f=basic(10,20);let sr=f.push(sample("item",10,"outside",false));let er=f.push(sample("item",20,"inside",true));
        f.push(coverage("item",10,20,"inside","inside",sr,er,vec![]));assert!(answer(&f).is_err());
    }
    #[test]
    fn omitted_duplicate_wrong_order_or_out_of_scope_transition_refuses(){
        for k in 0..4 {
            let mut f=basic(10,20);let sr=f.push(sample("item",10,"inside",true));let er=f.push(sample("item",20,"inside",true));
            let out=f.push(transition("item",12,"inside","outside"));let en=f.push(transition("item",17,"outside","inside"));
            let outer=f.push(transition("item",8,"outside","inside"));
            let ids=match k{0=>vec![out],1=>vec![out,out,en],2=>vec![en,out],_=>vec![outer,out,en]};
            f.push(coverage("item",10,20,"inside","inside",sr,er,ids));assert!(answer(&f).is_err());
        }
    }
    #[test]
    fn boundaries_and_coverage_scope_are_half_open(){
        let mut f=basic(10,20);let sr=f.push(sample("item",10,"outside",true));let er=f.push(sample("item",20,"inside",true));
        f.push(transition("item",10,"inside","outside"));let en=f.push(transition("item",20,"outside","inside"));
        f.push(coverage("item",10,20,"outside","inside",sr,er,vec![en]));assert_eq!(answer(&f),Ok(Some(false)));
        let sc=f.project(None).unwrap();let o=sc.object_views("class","inside","scope").unwrap();assert_eq!(o[0].witnesses.len(),1);assert_eq!(o[0].witnesses[0].time,20);
        assert_eq!(sc.evaluate("class","inside","scope",&[true]).unwrap()[0].answer,Some(true));
        let mut f=basic(10,20);let sr=f.push(sample("item",10,"inside",true));let er=f.push(sample("item",20,"inside",true));
        let out=f.push(transition("item",12,"inside","outside"));let en=f.push(transition("item",20,"outside","inside"));
        f.push(coverage("item",10,20,"inside","inside",sr,er,vec![out,en]));assert_eq!(answer(&f),Ok(Some(true)));
    }
    #[test]
    fn points_must_be_consistent_but_do_not_create_transition_witnesses(){
        let mut f=basic(10,20);f.push(sample("item",10,"inside",true));f.push(sample("item",20,"outside",true));
        assert_eq!(answer(&f),Ok(None));assert_eq!(f.project(None).unwrap().evaluate("class","inside","scope",&[false]).unwrap()[0].answer,None);
        f.push(transition("item",12,"inside","outside"));f.push(sample("item",12,"inside",true));assert!(answer(&f).is_err());
        let mut f=basic(10,20);f.push(sample("item",7,"inside",true));f.push(sample("item",7,"outside",true));assert!(answer(&f).is_err());
        let mut f=basic(10,20);f.push(transition("item",12,"inside","outside"));f.push(transition("item",12,"outside","inside"));assert!(answer(&f).is_err());
    }
    #[test]
    fn source_correction_requires_fresh_coverage_and_changes_snapshot(){
        let mut f=basic(10,20);let sr=f.push(sample("item",10,"inside",true));let er=f.push(sample("item",20,"inside",true));
        f.push(coverage("item",10,20,"inside","inside",sr,er,vec![]));let before=f.project(None).unwrap();let old=before.revision();assert_eq!(answer(&f),Ok(Some(false)));
        let replacement=f.same_label_correct(sr,sample("item",10,"inside",true));assert!(answer(&f).is_err());
        assert_eq!(f.project(Some(old)).unwrap(),before);assert!(f.project(Some(replacement+1)).is_err());
        // Correction of the exact old active certificate, not a second duplicate.
        let(proposal,artifact)=coverage("item",10,20,"inside","inside",replacement,er,vec![]).observation("instrument").unwrap();
        f.put(artifact);f.ledger.correct(RecordId(old-1),proposal,"rebind current endpoint".into()).unwrap();let after=f.project(None).unwrap();
        assert_ne!(before.scene_digest(),after.scene_digest());assert_ne!(before.revision_digest(),after.revision_digest());assert_eq!(answer(&f),Ok(Some(false)));
        assert_ne!(before.grounded_aliases().unwrap(),after.grounded_aliases().unwrap());
    }
    #[test]
    fn missing_members_and_extra_class_cells_are_not_negative(){
        let mut f=Fixture::new();f.push(Payload::Manifest{manifest:manifest(&["item","other"],10,20)});f.push(member("item",true));assert!(f.project(None).is_err());
        f.push(member("other",false));let sc=f.project(None).unwrap();let v=sc.object_views("class","inside","scope").unwrap();assert!(v[0].member);assert!(!v[1].member);
        f.push(member("unknown",false));assert!(f.project(None).is_err());
    }
    #[test]
    fn bad_artifact_kind_digest_link_and_typed_binding_refuse(){
        for mode in 0..4{
            let mut f=basic(10,20);let rid=f.push(sample("item",10,"inside",true));let Record::Observed(o)=&f.ledger.records()[rid]else{panic!()};let d=o.artifact_digest.clone();
            match mode{0=>f.artifacts.get_mut(&d).unwrap().kind="Wrong".into(),1=>f.artifacts.get_mut(&d).unwrap().links.clear(),2=>f.artifacts.get_mut(&d).unwrap().value.payload.push('!'),_=>{f.artifacts.remove(&d);}}assert!(f.project(None).is_err());
        }
        // Correctly hash-bound artifact, but it does not describe the actual event.
        let mut f=basic(10,20);let(mut obs,a)=sample("item",10,"inside",true).observation("instrument").unwrap();obs.event.time=Time("tick-11".into());f.put(a);f.ledger.observe(obs).unwrap();assert!(f.project(None).is_err());
        // A negative transition is legal A8 structure but illegal typed transition.
        let mut f=basic(10,20);let(mut obs,a)=transition("item",12,"inside","outside").observation("instrument").unwrap();obs.truth=Truth::Negative;obs.extent=Extent::FullNegativeCoverage;f.put(a);f.ledger.observe(obs).unwrap();assert!(f.project(None).is_err());
    }
    #[test]
    fn malformed_revision_or_passage_cannot_supply_measurement(){
        let mut f=Fixture::new();f.push(Payload::Manifest{manifest:manifest(&["item"],10,20)});
        let(member_obs,_)=member("item",true).observation("instrument").unwrap();
        f.ledger.passage(a8::ClaimLink{document:"doc".into(),claim:0,span:a8::Span{source:"doc".into(),start:0,end:5},projected:Some(member_obs.event),projection_basis:Some("claimed".into()),polarity:Truth::Positive},"claim").unwrap();assert!(f.project(None).is_err());
        let f=basic(10,20);let mut v=f.view();v["revision_digest"]=json!("bad");assert!(project_verified_view("ledger","world",None,v,|d|f.artifacts.get(d).cloned().ok_or_else(||"missing".into())).is_err());
        let mut v=f.view();v["revision"]=json!(0);assert!(project_verified_view("ledger","world",None,v,|d|f.artifacts.get(d).cloned().ok_or_else(||"missing".into())).is_err());
    }
    #[test]
    fn overlapping_certificates_use_all_constraints_but_do_not_expand_scope(){
        let mut m=manifest(&["item"],10,20);m.intervals.push(IntervalAnchor{id:"other-window".into(),start:10,end:15});
        let mut f=Fixture::new();f.push(Payload::Manifest{manifest:m});f.push(member("item",true));
        let sr=f.push(sample("item",10,"inside",true));let er=f.push(sample("item",15,"inside",true));f.push(sample("item",20,"inside",true));
        let mut cert=coverage("item",10,15,"inside","inside",sr,er,vec![]);if let Payload::Coverage{interval,..}=&mut cert{*interval="other-window".into()};f.push(cert);
        let sc=f.project(None).unwrap();assert_eq!(sc.evaluate("class","inside","other-window",&[false,true]).unwrap()[0].answer,Some(false));assert_eq!(sc.evaluate("class","inside","scope",&[false,true]).unwrap()[0].answer,None);
        // A later in-range witness omitted by the old certificate blocks the whole projection.
        f.push(transition("item",11,"inside","outside"));assert!(f.project(None).is_err());
    }
    #[test]
    fn all_five_tick_partial_fixtures_match_brute_force_reachability(){
        // Independently enumerate every 0..4 state trajectory against arbitrary
        // subsets of samples and transition witness assignments from a reference trace.
        for base in 0u8..32 {for sample_mask in 0u8..32 {for witness_mask in 0u8..16 {
            let s=|t:u8|base&(1<<t)!=0;
            let mut m=manifest(&["item"],0,4);m.clock=[0,4];
            let mut f=Fixture::new();f.push(Payload::Manifest{manifest:m});f.push(member("item",true));
            let mut sample_checks=Vec::new();let mut witness_checks=Vec::new();
            let name=|v:bool|if v{"inside"}else{"outside"};
            for t in 0..=4 {if sample_mask&(1<<t)!=0{let v=s(t);f.push(sample("item",t,name(v),true));sample_checks.push((t,v));}}
            for t in 1..=4 {if witness_mask&(1<<(t-1))!=0&&s(t-1)!=s(t){f.push(transition("item",t,name(s(t-1)),name(s(t))));witness_checks.push((t,s(t-1),s(t)));}}
            // Every deliberately compatible subset must project successfully.
            let want=(0u8..32).any(|x|sample_checks.iter().all(|(t,v)|(x&(1<<t)!=0)==*v)&&witness_checks.iter().all(|(t,a,b)|(x&(1<<(t-1))!=0)==*a&&(x&(1<<t)!=0)==*b));
            assert!(want);assert!(f.project(None).is_ok());
        }}}
    }
    #[test]
    fn complete_signature_is_not_an_interpolation() {
        let mut m=manifest(&["item","other"],0,3);m.clock=[0,3];let mut f=Fixture::new();f.push(Payload::Manifest{manifest:m});f.push(member("item",true));f.push(member("other",false));
        let s=f.push(sample("item",0,"inside",true));let e=f.push(sample("item",3,"inside",true));let a=f.push(transition("item",1,"inside","outside"));let b=f.push(transition("item",2,"outside","inside"));
        let o=f.push(sample("other",0,"outside",true));let p=f.push(sample("other",3,"outside",true));
        assert!(f.project(None).unwrap().complete_signature("class","inside","scope",4).is_err());
        f.push(coverage("item",0,3,"inside","inside",s,e,vec![a,b]));assert!(f.project(None).unwrap().complete_signature("class","inside","scope",4).is_err());
        f.push(coverage("other",0,3,"outside","outside",o,p,vec![]));let sc=f.project(None).unwrap();assert_eq!(sc.complete_signature("class","inside","scope",4).unwrap(),vec![0,29]);assert!(sc.complete_signature("class","inside","scope",5).is_err());
    }
    #[test]
    fn exhaustive_small_dp_accepts_exactly_compatible_partial_evidence() {
        fn pin()->EvidenceRef{EvidenceRef{id:"typed-fixture".into(),record_id:1,source:"instrument".into(),source_record_id:0,source_record_sha256:"fixture".into(),artifact_digest:"fixture".into(),record_sha256:"fixture".into(),locator:"fixture".into(),event:event("world",SAMPLE,"item","inside",time(0),None),truth:Truth::Positive,extent:Extent::WitnessedOccurrence}}
        let mut m=manifest(&["item"],0,4);m.clock=[0,4];let(mut yes,mut no)=(0,0);
        for a in 0u32..3u32.pow(5) {for b in 0u32..3u32.pow(4) {
            let mut obj=ObjectRecord::default();let mut samples=Vec::new();let mut witnesses=Vec::new();
            for t in 0..=4 {let v=(a/3u32.pow(t))%3;if v!=0{let site=v==2;samples.push((t,site));obj.samples.push(SampleRecord{record:pin(),time:t as u8,site,present:true})}}
            for t in 1..=4 {let v=(b/3u32.pow(t-1))%3;if v!=0{let to=v==2;witnesses.push((t,!to,to));obj.witnesses.push(TransitionRecord{record:pin(),time:t as u8,from:!to,to})}}
            let want=(0u8..32).any(|x|samples.iter().all(|(t,v)|(x&(1<<t)!=0)==*v)&&witnesses.iter().all(|(t,f,to)|(x&(1<<(t-1))!=0)==*f&&(x&(1<<t)!=0)==*to));
            assert_eq!(validate_object(&mut obj,&m).is_ok(),want);if want{yes+=1}else{no+=1}
        }}assert!(yes>0&&no>0);assert_eq!(yes+no,19683);
    }

    #[test]
    fn revoking_a_positive_witness_does_not_invent_complete_coverage(){
        let mut f=basic(10,20);f.push(sample("item",10,"inside",true));f.push(sample("item",20,"inside",true));
        let leave=f.push(transition("item",12,"inside","outside"));f.push(transition("item",17,"outside","inside"));
        let before=f.project(None).unwrap();assert_eq!(answer(&f),Ok(Some(true)));
        let (o,a)=Payload::TransitionAbsent{world:"world".into(),object:"item".into(),time:12,from:"inside".into(),to:"outside".into()}.observation("instrument").unwrap();
        f.put(a);f.ledger.correct(RecordId(leave),o,"incorrect timestamp".into()).unwrap();assert_eq!(answer(&f),Ok(None));
        let after=f.project(None).unwrap();assert_ne!(before.scene_digest(),after.scene_digest());assert_eq!(after.object_views("class","inside","scope").unwrap()[0].witnesses.len(),1);
        assert_eq!(f.project(Some(before.revision())).unwrap(),before);
    }

    #[test]
    fn complete_logs_all_five_tick_intervals_match_independent_subsequence_oracle(){
        let programs=vec![vec![false],vec![true],vec![false,false],vec![false,true],vec![true,false],vec![true,true]];let mut outcomes=0;
        let name=|v:bool|if v{"inside"}else{"outside"};
        for bits in 0u8..32 {for a in 0u8..4 {for b in (a+1)..=4 {
            let state=|t:u8|bits&(1<<t)!=0;
            let mut m=manifest(&["item"],a,b);m.clock=[0,4];let mut f=Fixture::new();f.push(Payload::Manifest{manifest:m});f.push(member("item",true));
            let sr=f.push(sample("item",a,name(state(a)),true));let er=f.push(sample("item",b,name(state(b)),true));let mut ids=Vec::new();
            for t in 1..=4 {if state(t-1)!=state(t){let id=f.push(transition("item",t,name(state(t-1)),name(state(t))));if a<t&&t<=b{ids.push(id)}}}
            f.push(coverage("item",a,b,name(state(a)),name(state(b)),sr,er,ids));let sc=f.project(None).unwrap();
            let directions=(a+1..=b).filter(|&t|state(t-1)!=state(t)).map(state).collect::<Vec<_>>();
            for p in &programs {
                let expected=if p.len()==1{directions.contains(&p[0])}else{(0..directions.len()).any(|i|directions[i]==p[0]&&(i+1..directions.len()).any(|j|directions[j]==p[1]))};
                let actual=&sc.evaluate("class","inside","scope",p).unwrap()[0];assert_eq!(actual.answer,Some(expected));
                if expected{assert_eq!(actual.witness_ids.len(),p.len());assert!(actual.coverage_id.is_none())}else{assert!(actual.witness_ids.is_empty());assert!(actual.coverage_id.is_some())}outcomes+=1;
            }
            if a==0&&b==4{assert_eq!(sc.complete_signature("class","inside","scope",5).unwrap(),vec![bits|32]);}
        }}}assert_eq!(outcomes,1920);
    }

}
