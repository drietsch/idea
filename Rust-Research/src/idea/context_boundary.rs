//! Evidence-backed finite context-boundary programs.
//! The typed feature domains, reference programs and permitted experiment
//! pool are supplied; the boundary predicate is induced from measured outcomes.
//! Derived bindings are independent of caller-attested context_bind records.
use super::{Book,Res,Store,rec,valid_id};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};

const NS:&str="context-boundary";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(untagged)]
enum Feature { Integer(i64), Category(String) }
type Features=BTreeMap<String,Feature>;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Domain { Integer{values:Vec<i64>}, Category{values:Vec<String>} }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="op",rename_all="snake_case",deny_unknown_fields)]
enum Boundary { Greater{feature:String,cut:i64,second_when_true:bool}, Equals{feature:String,value:String,second_when_true:bool} }
impl Boundary{
    fn second(&self,x:&Features)->Res<bool>{
        match self {
            Self::Greater{feature,cut,second_when_true}=>match x.get(feature){Some(Feature::Integer(v))=>Ok((v>cut)==*second_when_true),_=>Err("missing or non-integer feature".into())},
            Self::Equals{feature,value,second_when_true}=>match x.get(feature){Some(Feature::Category(v))=>Ok((v==value)==*second_when_true),_=>Err("missing or non-categorical feature".into())},
        }
    }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Target {predicate:String,theme:String,time:String,#[serde(default)]recipient:Option<String>}
impl Target{
    fn validate(&self)->Res<()>{for v in [&self.predicate,&self.theme,&self.time]{valid_id(v)?}if let Some(v)=&self.recipient{valid_id(v)?}Ok(())}
    fn event(&self,w:&str,e:&str)->Value{json!({"world":w,"agent":e,"predicate":self.predicate,"theme":self.theme,"time":self.time,"recipient":self.recipient})}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Reference {context:String,world:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Probe {id:String,entities:[String;2]}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Spec {
    label:String,target:Target,domains:BTreeMap<String,Domain>,references:[Reference;2],probes:Vec<Probe>,
    #[serde(default)]supersedes:Option<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
struct Pin {program:String,internal:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
struct Prediction {probe:String,attrs:BTreeMap<String,Value>,answers:[bool;2]}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
struct Root {spec:Spec,pins:[Pin;2],predictions:Vec<Prediction>,candidates:Vec<Boundary>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct FeaturePacket {schema:String,features:Features}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct WorldReceipt {world:String,ledger:String,source_index:usize,features:Features}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Experiment {id:String,features:Features,probe:String}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Purpose{Boundary,Applicability}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct CaseSpec {id:String,world:String,entity:String,probe:String,observation:usize,purpose:Purpose,#[serde(default)]experiment:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Case {spec:CaseSpec,truth:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Activation {boundary:Boundary,cases:Vec<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct DerivedBinding {world:String,second:bool,cases:Vec<String>}
fn base(id:&str)->Res<String>{valid_id(id)?;Ok(format!("{NS}:{id}"))}
fn wkey(b:&str,w:&str)->String{format!("{b}:world:{w}")}
fn ekey(b:&str,id:&str)->String{format!("{b}:experiment:{id}")}
fn ckey(b:&str,id:&str)->String{format!("{b}:case:{id}")}
fn pkey(b:&str)->String{format!("{b}:program")}
fn bkey(b:&str,w:&str)->String{format!("{b}:binding:{w}")}
fn evkey(l:&str,i:usize)->String{format!("evidence:{l}:r:{i:08}")}
fn record(kind:&str,v:Value,links:Vec<(String,String)>)->super::Record{
    let l:Vec<_>=links.iter().map(|(r,t)|(r.as_str(),t.as_str())).collect();rec(kind,v,&l)
}
fn link(role:&str,target:String)->(String,String){(role.into(),target)}
fn validated_domains(domains:&BTreeMap<String,Domain>)->Res<Vec<Boundary>>{
    if domains.is_empty()||domains.len()>16{return Err("boundary requires 1..16 supplied feature domains".into())}
    let mut candidates=vec![];
    for (name,domain) in domains{
        valid_id(name)?;
        match domain{
            Domain::Integer{values}=>{
                if values.len()<2||values.len()>32||values.windows(2).any(|w|w[0]>=w[1]){return Err("integer domain must be sorted distinct 2..32 values".into())}
                for cut in &values[..values.len()-1]{for second_when_true in [false,true]{
                    candidates.push(Boundary::Greater{feature:name.clone(),cut:*cut,second_when_true})
                }}
            }
            Domain::Category{values}=>{
                if values.len()<2||values.len()>32||values.windows(2).any(|w|w[0]>=w[1]){return Err("category domain must be sorted distinct 2..32 values".into())}
                for value in values{valid_id(value)?;}
                // Complementary expressions encode the same binary split.
                let n=if values.len()==2{1}else{values.len()};
                for value in &values[..n]{for second_when_true in [false,true]{
                    candidates.push(Boundary::Equals{feature:name.clone(),value:value.clone(),second_when_true})
                }}
            }
        }
    }candidates.sort();Ok(candidates)
}
fn domain_contains(domains:&BTreeMap<String,Domain>,x:&Features)->bool{
    x.len()==domains.len()&&domains.iter().all(|(name,d)|match(d,x.get(name)){
        (Domain::Integer{values},Some(Feature::Integer(v)))=>values.contains(v),
        (Domain::Category{values},Some(Feature::Category(v)))=>values.contains(v),_=>false})
}
fn probe<'a>(r:&'a Root,id:&str)->Res<&'a Prediction>{r.predictions.iter().find(|p|p.probe==id).ok_or_else(||"unknown registered probe".into())}
fn root_record(id:&str,r:&Root)->Res<super::Record>{
    let mut links=vec![link("FIRST_PROGRAM",r.pins[0].program.clone()),link("SECOND_PROGRAM",r.pins[1].program.clone()),
        link("FIRST_CONTEXT",format!("concept-context:context:{}",r.spec.references[0].context)),
        link("SECOND_CONTEXT",format!("concept-context:context:{}",r.spec.references[1].context)),
        link("FIRST_WORLD",format!("world:{}",r.spec.references[0].world)),link("SECOND_WORLD",format!("world:{}",r.spec.references[1].world))];
    for (i,p) in r.spec.probes.iter().enumerate(){for n in 0..2{
        links.push(link(&format!("REFERENCE_PROBE_{i}_{n}"),format!("world:{}:entity:{}",r.spec.references[n].world,p.entities[n])));
    }}
    if let Some(previous)=&r.spec.supersedes{if previous==id{return Err("boundary cannot supersede itself".into())}links.push(link("SUPERSEDES",pkey(&base(previous)?)))}
    Ok(record("IdeaContextBoundaryInquiry",serde_json::to_value(r)?,links))
}
fn receipt_record(b:&str,w:&WorldReceipt)->Res<super::Record>{
    Ok(record("IdeaBoundaryWorld",serde_json::to_value(w)?,vec![link("INQUIRY",b.into()),link("WORLD",format!("world:{}",w.world)),link("FEATURE_SOURCE",evkey(&w.ledger,w.source_index))]))
}
fn experiment_record(b:&str,e:&Experiment)->Res<super::Record>{
    Ok(record("IdeaBoundaryExperiment",serde_json::to_value(e)?,vec![link("INQUIRY",b.into())]))
}
fn case_record(b:&str,c:&Case,w:&WorldReceipt)->Res<super::Record>{
    let mut links=vec![link("INQUIRY",b.into()),link("FEATURE_WORLD",wkey(b,&w.world)),link("MEASUREMENT",evkey(&w.ledger,c.spec.observation)),
        link("PROBE_ENTITY",format!("world:{}:entity:{}",w.world,c.spec.entity))];
    if let Some(e)=&c.spec.experiment{links.push(link("EXPERIMENT",ekey(b,e)))}
    Ok(record("IdeaBoundaryCase",serde_json::to_value(c)?,links))
}
fn activation_record(b:&str,a:&Activation,r:&Root)->Res<super::Record>{
    let mut links=vec![link("INQUIRY",b.into()),link("FIRST_PROGRAM",r.pins[0].program.clone()),link("SECOND_PROGRAM",r.pins[1].program.clone())];
    for (i,c) in a.cases.iter().enumerate(){links.push(link(&format!("EVIDENCE_{i:04}"),ckey(b,c)))}
    Ok(record("IdeaContextBoundaryProgram",serde_json::to_value(a)?,links))
}
fn derived_record(b:&str,d:&DerivedBinding,r:&Root)->Res<super::Record>{
    let mut links=vec![link("BOUNDARY_PROGRAM",pkey(b)),link("WORLD_RECEIPT",wkey(b,&d.world)),
        link("SELECTED_PROGRAM",r.pins[usize::from(d.second)].program.clone())];
    for (i,c) in d.cases.iter().enumerate(){links.push(link(&format!("APPLICABILITY_{i:04}"),ckey(b,c)))}
    Ok(record("IdeaDerivedContextBinding",serde_json::to_value(d)?,links))
}
impl Store{
    fn boundary_attributes(&self,w:&str,e:&str)->Res<BTreeMap<String,Value>>{
        valid_id(w)?;valid_id(e)?;
        let key=format!("world:{w}:entity:{e}");
        if self.book.get(&key).is_none_or(|r|r.kind!="IdeaEntity"){return Err("unknown measured entity".into())}
        let prefix=format!("{key}:attribute:");
        let mut attrs=BTreeMap::new();
        for (k,r) in &self.book{if let Some(field)=k.strip_prefix(&prefix){
            if r.kind!="IdeaFact"||r.value["attribute"]!=field||attrs.insert(field.into(),r.value["value"].clone()).is_some(){return Err("invalid world attribute provenance".into())}
        }}
        if attrs.is_empty()||attrs.values().any(Value::is_null){return Err("probe requires complete observed attributes".into())}Ok(attrs)
    }
    fn boundary_reference_prediction(&self,s:&Spec,p:&Probe,i:usize)->Res<(Pin,bool)>{
        let r=&s.references[i];
        let a=self.context_member(&r.context,&r.world,&p.entities[i],&s.label,serde_json::to_value(&s.target)?)?;
        let answer=a["answer"].as_bool().ok_or("reference procedure unavailable or challenged")?;
        let program=a["program"].as_str().ok_or("missing actual reference program")?.to_owned();
        let pr=self.book.get(&program).ok_or("unknown reference program")?;
        let internal=pr.value["label"].as_str().ok_or("reference program label")?.to_owned();
        if pr.kind!="IdeaConceptProgram"{return Err("reference is not actual A3 program".into())}
        Ok((Pin{program,internal},answer))
    }
    fn boundary_validate_spec(&self,id:&str,s:&Spec)->Res<Vec<Boundary>>{
        let _=base(id)?;s.target.validate()?;valid_id(&s.label)?;
        if s.references[0].context==s.references[1].context||s.references[0].world==s.references[1].world||s.probes.is_empty()||s.probes.len()>256{
            return Err("requires two distinct reference contexts/worlds and 1..256 probes".into())
        }
        for r in &s.references{valid_id(&r.context)?;valid_id(&r.world)?;}
        let mut ids=BTreeSet::new();
        for p in &s.probes{
            valid_id(&p.id)?;for e in &p.entities{valid_id(e)?;}
            if !ids.insert(&p.id){return Err("duplicate probe id".into())}
        }
        if let Some(prior)=&s.supersedes{if prior==id||!self.book.contains_key(&pkey(&base(prior)?)){return Err("supersession must link earlier boundary program".into())}}
        validated_domains(&s.domains)
    }
    pub fn boundary_start(&mut self,id:&str,spec:Value)->Res<Value>{
        let b=base(id)?;let s:Spec=serde_json::from_value(spec)?;
        let candidates=self.boundary_validate_spec(id,&s)?;
        let mut pins:Option<[Pin;2]>=None;let mut predictions=vec![];
        for p in &s.probes{
            let attrs=self.boundary_attributes(&s.references[0].world,&p.entities[0])?;
            if self.boundary_attributes(&s.references[1].world,&p.entities[1])?!=attrs{return Err("reference probe attributes differ".into())}
            if predictions.iter().any(|q:&Prediction|q.attrs==attrs){return Err("duplicate reference probe attributes".into())}
            let (a,x)=self.boundary_reference_prediction(&s,p,0)?;let (b,y)=self.boundary_reference_prediction(&s,p,1)?;
            let pair=[a,b];if pins.as_ref().is_some_and(|p|p!=&pair){return Err("ambiguous reference program".into())}
            pins=Some(pair);predictions.push(Prediction{probe:p.id.clone(),attrs,answers:[x,y]});
        }
        if !predictions.iter().any(|p|p.answers[0]!=p.answers[1]){return Err("reference procedures indistinguishable on supplied probe domain".into())}
        let root=Root{spec:s,pins:pins.unwrap(),predictions,candidates};
        self.append(Book::from([(b,root_record(id,&root)?)]))?;
        self.boundary_status(id)
    }
    fn boundary_root(&self,id:&str)->Res<Root>{
        let b=base(id)?;let r=self.book.get(&b).ok_or("unknown boundary inquiry")?;
        let root:Root=serde_json::from_value(r.value.clone())?;
        if root.candidates!=self.boundary_validate_spec(id,&root.spec)?||*r!=root_record(id,&root)?||root.predictions.len()!=root.spec.probes.len(){
            return Err("boundary root correspondence mismatch".into())
        }
        for (i,p) in root.spec.probes.iter().enumerate(){
            let q=&root.predictions[i];
            if q.probe!=p.id||q.attrs!=self.boundary_attributes(&root.spec.references[0].world,&p.entities[0])?||
                q.attrs!=self.boundary_attributes(&root.spec.references[1].world,&p.entities[1])?{return Err("reference probe provenance mismatch".into())}
        }
        for p in &root.pins{
            let r=self.book.get(&p.program).ok_or("missing pinned program")?;
            if r.kind!="IdeaConceptProgram"||r.value["label"]!=p.internal{return Err("pinned program mismatch".into())}
        }
        Ok(root)
    }
    fn boundary_reference_current(&self,r:&Root)->bool{
        r.spec.probes.iter().zip(&r.predictions).all(|(p,q)|(0..2).all(|i|
            self.boundary_reference_prediction(&r.spec,p,i).is_ok_and(|(pin,answer)|pin==r.pins[i]&&answer==q.answers[i])))
    }
    fn boundary_source_receipt(&self,w:&str,l:&str,index:usize)->Res<WorldReceipt>{
        for id in [w,l]{valid_id(id)?;}
        if self.book.get(&format!("world:{w}")).is_none_or(|r|r.kind!="IdeaWorld"){return Err("missing observed world".into())}
        let v=self.evidence_view(l)?;
        let src=v["records"].get(index).and_then(|r|r.get("Source")).ok_or("not an independent registered source")?;
        if src["world"]!=w{return Err("feature source world mismatch".into())}
        let packet:FeaturePacket=serde_json::from_str(src["attestation"].as_str().ok_or("missing feature source attestation")?)?;
        if packet.schema!="context-boundary-features-v1"{return Err("wrong measured feature packet schema".into())}
        // No independently authenticated sensor is claimed: the packet is
        // attested by the source, then preserved as exact immutable evidence.
        Ok(WorldReceipt{world:w.into(),ledger:l.into(),source_index:index,features:packet.features})
    }
    pub fn boundary_world(&mut self,id:&str,world:&str,ledger:&str,source_index:usize)->Res<Value>{
        let b=base(id)?;let r=self.boundary_root(id)?;
        let receipt=self.boundary_source_receipt(world,ledger,source_index)?;
        // Out-of-domain readings remain registered evidence so queries can
        // explicitly return unsupported rather than silently discard them.
        self.append(Book::from([(wkey(&b,world),receipt_record(&b,&receipt)?)]))?;
        Ok(json!({"receipt":receipt,"in_domain":domain_contains(&r.spec.domains,&receipt.features)}))
    }
    fn boundary_receipt(&self,b:&str,w:&str)->Res<WorldReceipt>{
        let r=self.book.get(&wkey(b,w)).ok_or("world lacks measured feature receipt")?;
        let receipt:WorldReceipt=serde_json::from_value(r.value.clone())?;
        if receipt.world!=w||receipt!=self.boundary_source_receipt(w,&receipt.ledger,receipt.source_index)?||*r!=receipt_record(b,&receipt)?{
            return Err("boundary feature receipt mismatch".into())
        }Ok(receipt)
    }
    pub fn boundary_experiment(&mut self,id:&str,spec:Value)->Res<Value>{
        let b=base(id)?;let r=self.boundary_root(id)?;let e:Experiment=serde_json::from_value(spec)?;
        valid_id(&e.id)?;probe(&r,&e.probe)?;
        if !domain_contains(&r.spec.domains,&e.features){return Err("intervention outside supplied discrete feature domain".into())}
        self.append(Book::from([(ekey(&b,&e.id),experiment_record(&b,&e)?)]))?;
        Ok(json!({"registered":e,"permission":"caller_supplied_allowable_experiment_not_executed"}))
    }
    fn boundary_experiment_read(&self,b:&str,r:&Root,id:&str)->Res<Experiment>{
        let exp=self.book.get(&ekey(b,id)).ok_or("unknown intervention")?;
        let e:Experiment=serde_json::from_value(exp.value.clone())?;
        if e.id!=id||*exp!=experiment_record(b,&e)?||!domain_contains(&r.spec.domains,&e.features){return Err("intervention provenance mismatch".into())}
        probe(r,&e.probe)?;Ok(e)
    }
    fn boundary_observation(&self,b:&str,r:&Root,c:&CaseSpec)->Res<(WorldReceipt,bool,bool)>{
        for id in [&c.id,&c.world,&c.entity,&c.probe]{valid_id(id)?}
        let w=self.boundary_receipt(b,&c.world)?;
        if !domain_contains(&r.spec.domains,&w.features){return Err("out-of-domain case".into())}
        let p=probe(r,&c.probe)?;
        if p.attrs!=self.boundary_attributes(&c.world,&c.entity)?{return Err("measured probe attributes differ from reference".into())}
        if let Some(e)=&c.experiment{
            let e=self.boundary_experiment_read(b,r,e)?;
            if e.features!=w.features||e.probe!=c.probe||c.purpose!=Purpose::Boundary{return Err("measurement does not match allowed intervention".into())}
        }
        let v=self.evidence_view(&w.ledger)?;
        let o=v["records"].get(c.observation).and_then(|r|r.get("Observed")).ok_or("case is not direct observation")?;
        let src=v["records"].get(w.source_index).and_then(|r|r.get("Source")).ok_or("missing feature source")?;
        let event=r.spec.target.event(&w.world,&c.entity);
        if o["event"]!=event||o["source"]!=src["id"]{return Err("observation scope/source differs from feature receipt".into())}
        let truth=match o["truth"].as_str(){Some("Positive")=>true,Some("Negative")=>false,_=>return Err("unknown observation polarity".into())};
        let a=self.evidence_assess(&w.ledger,event)?;let a=&a["assessment"];
        let active=if truth{a["status"]=="Supported"&&a["positive"].as_array().is_some_and(|v|v.iter().any(|i|i.as_u64()==Some(c.observation as u64)))}
            else{a["status"]=="Refuted"&&a["negative"].as_array().is_some_and(|v|v.iter().any(|i|i.as_u64()==Some(c.observation as u64)))};
        Ok((w,truth,active))
    }
    pub fn boundary_measure(&mut self,id:&str,spec:Value)->Res<Value>{
        let b=base(id)?;let r=self.boundary_root(id)?;let c:CaseSpec=serde_json::from_value(spec)?;
        if !self.boundary_reference_current(&r){return Err("reference program challenged".into())}
        let (w,truth,active)=self.boundary_observation(&b,&r,&c)?;
        if !active{return Err("observation not currently unambiguous active evidence".into())}
        for (existing,_,_) in self.boundary_cases(&b,&r)?{
            if existing.spec.id==c.id||existing.spec.experiment.is_some()&&existing.spec.experiment==c.experiment||
                existing.spec.purpose==c.purpose&&existing.spec.world==c.world&&existing.spec.probe==c.probe{
                return Err("duplicate boundary measurement; use a new version for revised evidence".into())
            }
        }
        let case=Case{spec:c,truth};
        self.append(Book::from([(ckey(&b,&case.spec.id),case_record(&b,&case,&w)?)]))?;
        self.boundary_status(id)
    }
    fn boundary_cases(&self,b:&str,r:&Root)->Res<Vec<(Case,WorldReceipt,bool)>>{
        let prefix=format!("{b}:case:");let mut out=vec![];let mut experiments=BTreeSet::new();let mut unique=BTreeSet::new();
        for (k,rec) in &self.book{if let Some(id)=k.strip_prefix(&prefix){
            let c:Case=serde_json::from_value(rec.value.clone())?;
            let (w,t,active)=self.boundary_observation(b,r,&c.spec)?;
            if id!=c.spec.id||c.truth!=t||*rec!=case_record(b,&c,&w)?||!unique.insert((c.spec.purpose as u8,c.spec.world.clone(),c.spec.probe.clone()))||
                c.spec.experiment.as_ref().is_some_and(|e|!experiments.insert(e.clone())){
                return Err("boundary case correspondence mismatch".into())
            }
            out.push((c,w,active));
        }}Ok(out)
    }
    fn boundary_activation(&self,b:&str,r:&Root)->Res<Option<Activation>>{
        let Some(rec)=self.book.get(&pkey(b)) else{return Ok(None)};
        let act:Activation=serde_json::from_value(rec.value.clone())?;
        if !r.candidates.contains(&act.boundary)||act.cases.is_empty()||act.cases.windows(2).any(|w|w[0]>=w[1])||
            *rec!=activation_record(b,&act,r)?{return Err("boundary activation correspondence mismatch".into())}
        // Reconstruct the frozen acquisition case subset, including historical
        // corrected observations; verify unique learned predicate on that subset.
        let cases=self.boundary_cases(b,r)?;
        let frozen:Vec<_>=cases.iter().filter(|(c,_,_)|act.cases.contains(&c.spec.id)).collect();
        if frozen.len()!=act.cases.len()||frozen.iter().any(|(c,_,_)|c.spec.purpose!=Purpose::Boundary){return Err("missing frozen boundary cases".into())}
        let mut survivors=vec![];
        for h in &r.candidates{
            let mut ok=true;
            for (c,w,_) in &frozen{if probe(r,&c.spec.probe)?.answers[usize::from(h.second(&w.features)?) ]!=c.truth{ok=false}}
            if ok{survivors.push(h)}
        }
        if survivors!=vec![&act.boundary]{return Err("activated boundary not uniquely supported by frozen cases".into())}
        let mut coverage=[false;2];
        for (c,w,_) in &frozen{
            let p=probe(r,&c.spec.probe)?;
            let n=usize::from(act.boundary.second(&w.features)?);
            if p.answers[0]!=p.answers[1]&&p.answers[n]==c.truth{coverage[n]=true}
        }
        if !coverage.iter().all(|x|*x){return Err("activation lacks both reference contexts".into())}
        Ok(Some(act))
    }
    fn boundary_survivors(&self,b:&str,r:&Root)->Res<(Vec<Boundary>,Vec<String>,Vec<String>)>{
        let cases=self.boundary_cases(b,r)?;
        let mut candidates=r.candidates.clone();let mut challenged=vec![];let mut frozen=vec![];
        for (c,w,active) in cases{
            if c.spec.purpose!=Purpose::Boundary{continue}
            if !active{challenged.push(c.spec.id.clone());continue}
            let p=probe(r,&c.spec.probe)?;
            let mut remaining=vec![];
            for h in candidates{if p.answers[usize::from(h.second(&w.features)?) ]==c.truth{remaining.push(h)}}
            candidates=remaining;frozen.push(c.spec.id);
        }
        Ok((candidates,challenged,frozen))
    }
    pub fn boundary_status(&self,id:&str)->Res<Value>{
        let b=base(id)?;let r=self.boundary_root(id)?;
        let (remaining,challenged,frozen)=self.boundary_survivors(&b,&r)?;
        let activation=self.boundary_activation(&b,&r)?;
        let references_current=self.boundary_reference_current(&r);
        let status=if !references_current||!challenged.is_empty(){ "boundary_challenged" }
            else if let Some(a)=&activation{if remaining.contains(&a.boundary){"activated"}else{"boundary_challenged"}}
            else if remaining.is_empty(){"contradicted"}
            else if remaining.len()==1{"unique_candidate"}
            else{"ambiguous"};
        Ok(json!({"status":status,"supplied_feature_domains":r.spec.domains,"initial_candidates":r.candidates,
            "surviving_candidates":remaining,"challenged_cases":challenged,"boundary_cases":frozen,
            "reference_programs":r.pins.iter().map(|p|&p.program).collect::<Vec<_>>(),
            "reference_programs_current":references_current,"activation":activation,
            "evidence_origin":"caller_attested_feature_source_and_independent_observation_records"}))
    }
    pub fn boundary_next(&self,id:&str)->Res<Value>{
        let b=base(id)?;let r=self.boundary_root(id)?;
        let status=self.boundary_status(id)?;
        if status["status"]!="ambiguous"{return Ok(json!({"status":status["status"],"choice":Value::Null}))}
        let candidates:Vec<Boundary>=serde_json::from_value(status["surviving_candidates"].clone())?;
        let used:BTreeSet<_>=self.boundary_cases(&b,&r)?.into_iter().filter_map(|(c,_,_)|c.spec.experiment).collect();
        let prefix=format!("{b}:experiment:");let mut best:Option<(usize,Experiment,usize,usize)>=None;
        for (k,_) in &self.book{if let Some(id)=k.strip_prefix(&prefix){
            let e=self.boundary_experiment_read(&b,&r,id)?;
            if used.contains(id){continue}
            let p=probe(&r,&e.probe)?;
            let mut positive=0;
            for h in &candidates{if p.answers[usize::from(h.second(&e.features)?) ]{positive+=1}}
            let negative=candidates.len()-positive;let score=positive.min(negative);
            if score>0&&best.as_ref().is_none_or(|(s,..)|score>*s){best=Some((score,e,positive,negative))}
        }}
        let choice=best.map(|(guaranteed_elimination,experiment,positive,negative)|json!({"experiment":experiment,"guaranteed_elimination":guaranteed_elimination,"positive":positive,"negative":negative}));
        Ok(json!({"status":if choice.is_some(){"ask"}else{"ambiguous_no_distinguishing_permitted_experiment"},"choice":choice}))
    }
    pub fn boundary_activate(&mut self,id:&str)->Res<Value>{
        let b=base(id)?;let r=self.boundary_root(id)?;
        let status=self.boundary_status(id)?;
        if status["status"]!="unique_candidate"{return Err("boundary must have one unchallenged candidate, not an already activated program".into())}
        let boundary:Boundary=serde_json::from_value(status["surviving_candidates"][0].clone())?;
        let mut coverage=[false;2];let mut keys=vec![];
        for (c,w,active) in self.boundary_cases(&b,&r)?{
            if active&&c.spec.purpose==Purpose::Boundary{
                let p=probe(&r,&c.spec.probe)?;
                let n=usize::from(boundary.second(&w.features)?);
                if p.answers[0]!=p.answers[1]&&p.answers[n]==c.truth{coverage[n]=true}
                keys.push(c.spec.id);
            }
        }
        if !coverage.iter().all(|x|*x){return Err("both reference contexts require independently measured distinguishing evidence".into())}
        let a=Activation{boundary,cases:keys};
        self.append(Book::from([(pkey(&b),activation_record(&b,&a,&r)?)]))?;
        self.boundary_status(id)
    }
    pub fn boundary_infer(&self,id:&str,world:&str)->Res<Value>{
        let b=base(id)?;let r=self.boundary_root(id)?;
        let w=self.boundary_receipt(&b,world)?;
        if !domain_contains(&r.spec.domains,&w.features){return Ok(json!({"status":"unsupported_feature_domain","context":Value::Null,"world":world}))}
        let status=self.boundary_status(id)?;
        if matches!(status["status"].as_str(),Some("boundary_challenged"|"contradicted")){
            return Ok(json!({"status":status["status"],"context":Value::Null,"world":world}))
        }
        let candidates:Vec<Boundary>=serde_json::from_value(status["surviving_candidates"].clone())?;
        let mut conclusions=BTreeSet::new();
        for h in candidates{conclusions.insert(h.second(&w.features)?);}
        if conclusions.len()!=1{return Ok(json!({"status":"ambiguous_context","context":Value::Null,"world":world}))}
        let second=*conclusions.first().unwrap();let n=usize::from(second);
        Ok(json!({"status":if status["status"]=="activated"{"derived_context_candidate"}else{"unactivated_context_candidate"},
            "context":r.spec.references[n].context,"second":second,"reference_program":r.pins[n].program,"world":world,"binding":false}))
    }
    pub fn boundary_bind(&mut self,id:&str,world:&str)->Res<Value>{
        let b=base(id)?;let r=self.boundary_root(id)?;
        let inferred=self.boundary_infer(id,world)?;
        if inferred["status"]!="derived_context_candidate"{return Err("binding requires an activated unchallenged in-domain boundary".into())}
        let second=inferred["second"].as_bool().ok_or("missing conclusion")?;
        let mut proved=BTreeSet::new();let mut keys=vec![];
        for (c,_,active) in self.boundary_cases(&b,&r)?{
            if c.spec.world==world&&c.spec.purpose==Purpose::Applicability{
                if !active||probe(&r,&c.spec.probe)?.answers[usize::from(second)]!=c.truth{return Err("applicability observation refutes or challenges selected program".into())}
                proved.insert(c.spec.probe.clone());keys.push(c.spec.id);
            }
        }
        if proved.len()!=r.spec.probes.len(){return Err("all declared applicability probes require independent observations before binding".into())}
        let d=DerivedBinding{world:world.into(),second,cases:keys};
        self.append(Book::from([(bkey(&b,world),derived_record(&b,&d,&r)?)]))?;
        Ok(json!({"status":"derived_binding","binding":d,"context":inferred["context"],"reference_program":inferred["reference_program"]}))
    }
    pub fn boundary_member(&self,id:&str,world:&str,entity:&str)->Res<Value>{
        let b=base(id)?;let r=self.boundary_root(id)?;
        let inference=self.boundary_infer(id,world)?;
        if inference["status"]!="derived_context_candidate"{return Ok(json!({"answer":Value::Null,"status":inference["status"]}))}
        let Some(rec)=self.book.get(&bkey(&b,world))else{return Ok(json!({"answer":Value::Null,"status":"missing_derived_binding"}))};
        let d:DerivedBinding=serde_json::from_value(rec.value.clone())?;
        if d.world!=world||inference["second"].as_bool()!=Some(d.second)||*rec!=derived_record(&b,&d,&r)?||
            d.cases.windows(2).any(|w|w[0]>=w[1]){return Err("derived binding correspondence mismatch".into())}
        let cases=self.boundary_cases(&b,&r)?;
        let frozen:Vec<_>=cases.iter().filter(|(c,_,_)|d.cases.contains(&c.spec.id)).collect();
        let mut proved=BTreeSet::new();
        if frozen.len()!=d.cases.len(){return Err("missing applicability evidence".into())}
        for (c,_,active) in frozen{
            if c.spec.world!=world||c.spec.purpose!=Purpose::Applicability||!proved.insert(c.spec.probe.clone()){
                return Err("derived applicability correspondence mismatch".into())
            }
            if !active||probe(&r,&c.spec.probe)?.answers[usize::from(d.second)]!=c.truth{
                return Ok(json!({"answer":Value::Null,"status":"binding_evidence_challenged"}))
            }
        }
        if proved.len()!=r.spec.probes.len(){return Err("incomplete persisted applicability domain".into())}
        let attrs=self.boundary_attributes(world,entity)?;
        let Some(p)=r.predictions.iter().find(|p|p.attrs==attrs)else{return Ok(json!({"answer":Value::Null,"status":"unsupported_probe_attributes"}))};
        let selected=&r.pins[usize::from(d.second)];
        let actual=self.concept_member(world,entity,&selected.internal)?;
        if actual["answer"].as_bool()!=Some(p.answers[usize::from(d.second)])||actual["provenance"]!=selected.program{
            return Ok(json!({"answer":Value::Null,"status":"reference_program_mismatch"}))
        }
        Ok(json!({"answer":actual["answer"],"status":"answered_with_derived_context","context":inference["context"],
            "boundary_program":pkey(&b),"reference_program":selected.program,"conditional":true,"finite_probe_domain":true}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use sha2::{Sha256,Digest};
    use std::path::PathBuf;
    struct Temp(PathBuf);
    impl Temp{fn new()->Self{let mut b=[0u8;12];getrandom::fill(&mut b).unwrap();let p=std::env::temp_dir().join(format!("idea-boundary-{:02x?}",b).replace(['[',']',',',' '],""));std::fs::create_dir(&p).unwrap();Self(p)}}
    impl Drop for Temp{fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
    fn target()->Value{json!({"predicate":"lift","theme":"platform","time":"three-ticks","recipient":null})}
    fn features(load:i64,marker:&str)->Value{json!({"load":load,"marker":marker})}
    fn rig(d:i64)->String{format!("rig-{d}")}
    fn make_world(s:&mut Store,w:&str,load:i64,marker:&str)->usize{
        let rigs:BTreeMap<_,_>=(0..8).map(|d|(rig(d),json!({"drive":d.to_string()}))).collect();
        s.observe_json(w,json!({"objects":rigs,"complete_objects":true})).unwrap();
        let packet=json!({"schema":"context-boundary-features-v1","features":features(load,marker)});
        let v=s.evidence_apply("l",json!({"op":"source","source":{"id":w,"world":w,"attestation":packet.to_string()}})).unwrap();
        v["revision"].as_u64().unwrap() as usize-1
    }
    fn observe(s:&mut Store,w:&str,load:i64,drive:i64,purpose:&str,correction:Option<(usize,bool)>)->usize{
        // Same discrete simulated dynamics as grounding lab. Explicit finite
        // physical state transitions; no supplied class-specific truth table.
        let mut h=0i64;let mut v=0i64;let mut trace=vec![];let mut reached=false;
        for _ in 0..3{
            v+=drive-load;let next=h+v;
            if next<=0{h=0;v=0}else if next>=6{h=6;v=0;reached=true}else{h=next}
            trace.push(json!({"height":h,"velocity":v}));
        }
        let truth=correction.map_or(reached,|(_,replacement)|replacement);
        // Corrections deliberately simulate revised/countervailing source
        // evidence, not a second physically authentic trajectory.
        let payload=json!({"schema":"authored-lift-trace-v1","world":w,"purpose":purpose,"load":load,"drive":drive,
            "trace":trace,"measured":reached,"reported":truth,"synthetic_correction":correction.is_some()}).to_string();
        let hash=format!("{:x}",Sha256::digest(payload.as_bytes()));
        let o=json!({"source":w,"artifact":format!("artifact-{hash}"),"artifact_digest":hash,"evidence_locator":"/trace",
            "event":{"world":w,"agent":rig(drive),"predicate":"lift","theme":"platform","time":"three-ticks","recipient":null},
            "truth":if truth{"Positive"}else{"Negative"},"extent":if truth{"WitnessedOccurrence"}else{"FullNegativeCoverage"}});
        let a=json!({"payload":payload,"digest":hash});
        let v=s.evidence_apply("l",match correction{None=>json!({"op":"observe","observation":o,"artifact":a}),
            Some((old,_))=>json!({"op":"correct","old":old,"replacement":o,"artifact":a,"reason":"authored adversarial source correction"})}).unwrap();
        v["revision"].as_u64().unwrap() as usize-if correction.is_some(){2}else{1}
    }
    fn seed(s:&mut Store,w:&str,c:&str,load:i64,marker:&str)->usize{
        let source=make_world(s,w,load,marker);
        s.context_register(c,json!({"load":load,"marker":marker})).unwrap();
        s.context_bind(w,c,"l",source,"authored reference seed context").unwrap();
        let inquiry=format!("seed-{c}");
        let mut step=s.context_start(&inquiry,"lift reaches platform",w,c,target()).unwrap();
        while step["status"]=="ask"{
            let d=step["experiment"]["entity"].as_str().unwrap().strip_prefix("rig-").unwrap().parse().unwrap();
            let index=observe(s,w,load,d,"seed-learning",None);
            step=s.context_feedback(&inquiry,w,&rig(d),"l",index,true).unwrap();
        }
        assert_eq!(step["status"],"learned");
        s.context_activate(&inquiry).unwrap();source
    }
    fn spec(previous:Option<&str>)->Value{
        let probes:Vec<_>=(0..8).map(|d|json!({"id":rig(d),"entities":[rig(d),rig(d)]})).collect();
        json!({"label":"lift reaches platform","target":target(),
            "domains":{"load":{"kind":"integer","values":[2,4]},"marker":{"kind":"category","values":["amber","blue"]}},
            "references":[{"context":"light","world":"seed-old"},{"context":"heavy","world":"seed-new"}],
            "probes":probes,"supersedes":previous})
    }
    fn case(s:&mut Store,id:&str,name:&str,w:&str,drive:i64,i:usize,purpose:&str,experiment:Option<&str>)->Value{
        s.boundary_measure(id,json!({"id":name,"world":w,"entity":rig(drive),"probe":rig(drive),"observation":i,"purpose":purpose,"experiment":experiment})).unwrap()
    }
    fn bind(s:&mut Store,id:&str,w:&str,load:i64)->Vec<usize>{
        let mut indices=vec![];
        for drive in 0..8{
            let i=observe(s,w,load,drive,"applicability",None);
            case(s,id,&format!("check-{w}-{drive}"),w,drive,i,"applicability",None);
            indices.push(i);
        }
        s.boundary_bind(id,w).unwrap();indices
    }
    #[test]
    fn actual_grafeo_boundary_discovery_cold_replay_and_scoped_revision(){
        let t=Temp::new();let path=t.0.join("idea.grafeo");let mut s=Store::open(&path).unwrap();s.evidence_init("l").unwrap();
        let a=seed(&mut s,"seed-old","light",2,"amber");
        let b=seed(&mut s,"seed-new","heavy",4,"blue");
        let cross=make_world(&mut s,"cross",2,"blue");
        let other=make_world(&mut s,"other",4,"amber");
        let out=make_world(&mut s,"unsupported",3,"amber");
        s.boundary_start("v0",spec(None)).unwrap();
        for (w,i) in [("seed-old",a),("seed-new",b),("cross",cross),("other",other),("unsupported",out)]{
            s.boundary_world("v0",w,"l",i).unwrap();
        }
        let ia=observe(&mut s,"seed-old",2,3,"boundary-seed",None);
        let ib=observe(&mut s,"seed-new",4,3,"boundary-seed",None);
        case(&mut s,"v0","seed-a","seed-old",3,ia,"boundary",None);
        let status=case(&mut s,"v0","seed-b","seed-new",3,ib,"boundary",None);
        assert_eq!(status["surviving_candidates"].as_array().unwrap().len(),2);
        assert_eq!(s.boundary_infer("v0","cross").unwrap()["status"],"ambiguous_context");
        assert_eq!(s.boundary_infer("v0","unsupported").unwrap()["status"],"unsupported_feature_domain");
        for (id,load,marker) in [("correlated-a",2,"amber"),("correlated-b",4,"blue")]{
            s.boundary_experiment("v0",json!({"id":id,"features":features(load,marker),"probe":"rig-3"})).unwrap();
        }
        assert_eq!(s.boundary_next("v0").unwrap()["status"],"ambiguous_no_distinguishing_permitted_experiment");
        s.boundary_experiment("v0",json!({"id":"cross-probe","features":features(2,"blue"),"probe":"rig-3"})).unwrap();
        assert_eq!(s.boundary_next("v0").unwrap()["choice"]["experiment"]["id"],"cross-probe");
        assert!(s.boundary_bind("v0","cross").is_err());
        let ic=observe(&mut s,"cross",2,3,"intervention",None);
        case(&mut s,"v0","cross-case","cross",3,ic,"boundary",Some("cross-probe"));
        let activated=s.boundary_activate("v0").unwrap();
        assert_eq!(activated["activation"]["boundary"],json!({"op":"greater","feature":"load","cut":2,"second_when_true":true}));
        assert_eq!(s.boundary_infer("v0","cross").unwrap()["context"],"light");
        assert_eq!(s.boundary_member("v0","cross","rig-3").unwrap()["status"],"missing_derived_binding");
        let cross_cases=bind(&mut s,"v0","cross",2);
        // Distinct untouched crossed configuration under frozen program.
        bind(&mut s,"v0","other",4);
        let q0=s.boundary_member("v0","cross","rig-3").unwrap();
        let q1=s.boundary_member("v0","other","rig-3").unwrap();
        assert_eq!(q0["answer"],true);assert_eq!(q1["answer"],false);
        // No ordinary caller-attested context_bind is created for derived worlds.
        assert!(s.context_member("light","cross","rig-3","lift reaches platform",target()).is_err());
        s.close().unwrap();let mut s=Store::open(&path).unwrap();
        assert_eq!(s.boundary_member("v0","cross","rig-3").unwrap(),q0);
        assert_eq!(s.boundary_member("v0","other","rig-3").unwrap(),q1);
        // Applicability correction affects only derived binding for cross.
        // A same-truth corrected measurement still invalidates the old receipt:
        // evidence identity, not merely truth value, licenses a binding.
        let corrected=observe(&mut s,"cross",2,7,"applicability-receipt-correction",Some((cross_cases[7],true)));
        assert_eq!(s.boundary_member("v0","cross","rig-3").unwrap()["status"],"binding_evidence_challenged");
        assert_eq!(s.boundary_member("v0","other","rig-3").unwrap(),q1);
        // Supersede one of v0's exact boundary-selection observations. Keep
        // the program in history but require freshly measured evidence.
        let ic2=observe(&mut s,"cross",2,3,"boundary-receipt-correction",Some((ic,true)));
        assert_eq!(s.boundary_status("v0").unwrap()["status"],"boundary_challenged");
        assert_eq!(s.boundary_member("v0","other","rig-3").unwrap()["status"],"boundary_challenged");
        // New revision can use still-active independent seed and corrected
        // measurements, without overwriting prior scoped programs or bindings.
        s.boundary_start("v1",spec(Some("v0"))).unwrap();
        for (w,i) in [("seed-old",a),("seed-new",b),("cross",cross),("other",other)]{
            s.boundary_world("v1",w,"l",i).unwrap();
        }
        case(&mut s,"v1","seed-a","seed-old",3,ia,"boundary",None);
        case(&mut s,"v1","seed-b","seed-new",3,ib,"boundary",None);
        case(&mut s,"v1","corrected","cross",3,ic2,"boundary",None);
        s.boundary_activate("v1").unwrap();
        for drive in 0..8{
            let index=if drive==7{corrected}else{cross_cases[drive as usize]};
            case(&mut s,"v1",&format!("new-check-{drive}"),"cross",drive,index,"applicability",None);
        }
        s.boundary_bind("v1","cross").unwrap();
        let revised=s.boundary_member("v1","cross","rig-3").unwrap();assert_eq!(revised["answer"],true);
        assert_eq!(s.explain("context-boundary:v1").unwrap()["record"]["links"]["SUPERSEDES"],"context-boundary:v0:program");
        s.close().unwrap();let s=Store::open(&path).unwrap();
        assert_eq!(s.boundary_status("v0").unwrap()["status"],"boundary_challenged");
        assert_eq!(s.boundary_member("v1","cross","rig-3").unwrap(),revised);
        assert_eq!(s.context_member("light","seed-old","rig-3","lift reaches platform",target()).unwrap()["answer"],true);
        assert_eq!(s.context_member("heavy","seed-new","rig-3","lift reaches platform",target()).unwrap()["answer"],false);
        s.close().unwrap();
    }
}
