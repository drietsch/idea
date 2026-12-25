//! Human PropBank EWT TRAIN annotation importer, aligned to audited UD EWT TRAIN.
//! Numbered PropBank roles remain roleset-scoped identifiers. No generic role
//! taxonomy conversion, semantic truth, or world assertion is performed.
use serde::{Deserialize,Serialize};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs,io::Write,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
const PB:&str="propbank/propbank-release";
const COMMIT:&str="4abade0b53ce4a181e1d98b3518101c1a44d395a";
const PB_LICENSE:&str="9348ddfd44da5a127c59141981954746a860ec8e03e0412cf3af7134af0f97e2";
const TRAIN_LIST:&str="e2a0dc8d778e524f78ce4003f4fdf2872a7ceb76f9effef9881ced0301bf6a9d";
const UD_SHA:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
const UD_COMMIT:&str="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c";
fn hash(x:impl AsRef<[u8]>)->String{format!("{:x}",Sha256::digest(x))}
fn evidence_id(kind:&str,v:&str)->String{hash(format!("{PB}/{COMMIT}/EWT/train/{kind}/{v}"))}
#[derive(Clone,Debug)]
struct Tok{id:usize,lemma:String,upos:String,xpos:String,head:usize,rel:String,features:String}
#[derive(Clone,Debug)]
struct UdSentence{id:String,tokens:Vec<Tok>}
type Ud=BTreeMap<String,BTreeMap<usize,UdSentence>>;
fn parse_ud(raw:&str)->Res<Ud>{
    let mut m=Ud::new();let mut doc=String::new();let mut sid=String::new();let mut tokens=vec![];
    fn finish(m:&mut Ud,doc:&str,sid:&mut String,tokens:&mut Vec<Tok>)->Res<()>{
        if tokens.is_empty(){if !sid.is_empty(){return Err("empty UD sentence".into())}return Ok(())}
        let n=sid.strip_prefix(doc).and_then(|x|x.strip_prefix('-')).ok_or("UD doc/sentence mismatch")?.parse::<usize>()?.checked_sub(1).ok_or("invalid UD sentence ordinal")?;
        if tokens.iter().enumerate().any(|(i,t)|t.id!=i+1){return Err("noncontiguous basic UD token IDs".into())}
        if m.entry(doc.into()).or_default().insert(n,UdSentence{id:std::mem::take(sid),tokens:std::mem::take(tokens)}).is_some(){return Err("duplicate UD source ID".into())}Ok(())
    }
    for l in raw.lines(){
        if l.is_empty(){finish(&mut m,&doc,&mut sid,&mut tokens)?;continue}
        if let Some(x)=l.strip_prefix("# newdoc id = "){if !sid.is_empty(){return Err("document changed within UD sentence".into())}doc=x.into();continue}
        if let Some(x)=l.strip_prefix("# sent_id = "){if !sid.is_empty(){return Err("duplicate UD sent_id".into())}sid=x.into();continue}
        if l.starts_with('#'){continue}
        let c:Vec<_>=l.split('\t').collect();if c.len()!=10{return Err("invalid UD row".into())}
        if c[0].contains('-')||c[0].contains('.') {continue}
        tokens.push(Tok{id:c[0].parse()?,lemma:c[2].into(),upos:c[3].into(),xpos:c[4].into(),head:c[6].parse()?,rel:c[7].into(),features:c[5].into()});
    }
    finish(&mut m,&doc,&mut sid,&mut tokens)?;Ok(m)
}
#[derive(Clone,Debug)]
struct PbToken{index:usize,xpos:String,lemma:String,sense:String,roles:Vec<String>}
type Pb=BTreeMap<usize,Vec<PbToken>>;
fn parse_pb(raw:&str,path:&str)->Res<Pb>{
    let expected=path.strip_prefix("data/").and_then(|s|s.strip_suffix(".gold_skel")).ok_or("invalid PB path")?;
    let mut m=Pb::new();
    for l in raw.lines(){
        let l=l.trim();if l.is_empty()||l.starts_with('#'){continue}
        let c:Vec<_>=l.split_whitespace().collect();
        if c.len()<8||c[0]!=expected||c[3]!="[WORD]"{return Err("unexpected PB skeleton row/provenance".into())}
        let n=c[1].parse::<usize>()?;let index=c[2].parse::<usize>()?;
        let rows=m.entry(n).or_default();
        if index!=rows.len(){return Err("noncontiguous PB token index".into())}
        rows.push(PbToken{index,xpos:c[4].into(),lemma:c[6].into(),sense:c[7].into(),roles:c[8..].iter().map(|x|x.to_string()).collect()});
    }
    Ok(m)
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Span{role:String,start:usize,end:usize}
/// Parse simple bracketed PropBank BIO-like span columns. Fail closed on
/// malformed or nested/overlapping spans instead of guessing labels.
fn spans(rows:&[PbToken],col:usize)->Option<Vec<Span>>{
    let mut open:Option<(String,usize)>=None;let mut result=vec![];
    for (i,t) in rows.iter().enumerate(){
        let cell=t.roles.get(col)?.as_str();
        if cell=="*"{continue}
        if cell=="*)"{let (role,start)=open.take()?;result.push(Span{role,start,end:i+1});continue}
        if let Some(s)=cell.strip_prefix('('){
            if open.is_some(){return None}
            if let Some(role)=s.strip_suffix("*)"){
                if role.is_empty()||role.contains(['(',')','*','|']){return None}
                result.push(Span{role:role.into(),start:i,end:i+1});continue
            }
            if let Some(role)=s.strip_suffix('*'){
                if role.is_empty()||role.contains(['(',')','*','|']){return None}
                open=Some((role.into(),i));continue
            }
        }
        return None
    }
    if open.is_some(){return None}Some(result)
}
fn core(r:&str)->bool{matches!(r,"ARG0"|"ARG1"|"ARG2"|"ARG3"|"ARG4"|"ARG5"|"ARGA")}
fn base(s:&str)->&str{s.split(':').next().unwrap_or(s)}
fn arg_relation(s:&str)->bool{matches!(base(s),"nsubj"|"csubj"|"obj"|"iobj"|"obl"|"ccomp"|"xcomp")}
fn voice(t:&Tok,ts:&[Tok])->Option<String>{
    let explicit_pass=t.features.split('|').any(|x|x=="Voice=Pass");
    let explicit_act=t.features.split('|').any(|x|x=="Voice=Act");
    let dep_pass=ts.iter().any(|x|x.head==t.id&&matches!(x.rel.as_str(),"aux:pass"|"nsubj:pass"|"csubj:pass"));
    if explicit_act&&(explicit_pass||dep_pass){return None}
    Some(if explicit_pass||dep_pass{"passive_syntax"}else{"nonpassive_syntax"}.into())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Slot{side:String,relation:String,upos:String,case_lemmas:Vec<String>,role:String}
/// Strict projection: exactly one argument span head is a direct dependency
/// of the predicate, and every span token can reach that head within span.
fn slot(span:&Span,pred:&Tok,ts:&[Tok])->Option<Slot>{
    if span.start>=span.end||span.end>ts.len()||span.start<=pred.id-1&&pred.id-1<span.end{return None}
    let heads:Vec<_>=ts[span.start..span.end].iter().filter(|t|t.head==pred.id&&arg_relation(&t.rel)).collect();
    if heads.len()!=1{return None}
    let head=heads[0];
    for t in &ts[span.start..span.end]{
        let mut cur=t.id;let mut seen=BTreeSet::new();
        while cur!=head.id{
            if cur==0||cur<=span.start||cur>span.end||!seen.insert(cur){return None}
            cur=ts.get(cur-1)?.head;
        }
    }
    let case_lemmas=ts[span.start..span.end].iter().filter(|t|t.head==head.id&&base(&t.rel)=="case").map(|t|t.lemma.clone()).collect();
    Some(Slot{side:if head.id<pred.id{"before"}else{"after"}.into(),relation:head.rel.clone(),upos:head.upos.clone(),case_lemmas,role:span.role.clone()})
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Frame{lemma:String,roleset:String,voice:String,slots:Vec<Slot>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct PartialRole{lemma:String,roleset:String,voice:String,slot:Slot}
#[derive(Clone,Debug,Default,Serialize,Deserialize,PartialEq,Eq)]
struct Support{occurrences:u64,documents:BTreeSet<String>,sentences:BTreeSet<String>,predicate_ids:BTreeSet<String>}
impl Support{fn add(&mut self,doc:&str,sentence:&str,pred:&str){self.occurrences+=1;self.documents.insert(doc.into());self.sentences.insert(sentence.into());self.predicate_ids.insert(pred.into());}}
#[derive(Default,Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Stats{ud_train_docs:usize,ud_train_sentences:usize,pb_files:usize,pb_sentences:usize,exact_xpos_sentences:usize,alignment_rejected_sentences:usize,
    predicate_annotations:usize,verbal_lemma_anchors:usize,malformed_role_columns:usize,core_spans:usize,aligned_core_spans:usize,
    rejected_core_spans:usize,complete_frames:usize,incomplete_frames:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Memory{schema:String,source:String,commit:String,split:String,pb_manifest_sha256:String,train_list_sha256:String,ud_train_sha256:String,license_sha256:String,
    stats:Stats,frames:Vec<(Frame,Support)>,partial_roles:Vec<(PartialRole,Support)>,note:String}
fn ingest(doc:&str,ud:&BTreeMap<usize,UdSentence>,pb:&Pb,m:&mut BTreeMap<Frame,Support>,p:&mut BTreeMap<PartialRole,Support>,stats:&mut Stats){
    stats.pb_files+=1;
    for (ordinal,rows) in pb{
        stats.pb_sentences+=1;
        let Some(us)=ud.get(ordinal)else{stats.alignment_rejected_sentences+=1;continue};
        if rows.len()!=us.tokens.len()||rows.iter().zip(&us.tokens).any(|(a,b)|a.index+1!=b.id||a.xpos!=b.xpos){stats.alignment_rejected_sentences+=1;continue}
        stats.exact_xpos_sentences+=1;
        let preds:Vec<_>=rows.iter().filter(|r|r.sense!="-").collect();
        stats.predicate_annotations+=preds.len();
        if rows.iter().any(|r|r.roles.len()!=preds.len()){stats.malformed_role_columns+=preds.len();continue}
        for (c,pred) in preds.iter().enumerate(){
            let t=&us.tokens[pred.index];
            // Lexical lemma agreement between independently sourced UD
            // annotation and PropBank anchor; no recovery from ambiguous POS.
            if t.upos!="VERB"||t.lemma.to_lowercase()!=pred.lemma.to_lowercase(){continue}
            let Some(v)=voice(t,&us.tokens)else{continue};
            stats.verbal_lemma_anchors+=1;
            let Some(ss)=spans(rows,c)else{stats.malformed_role_columns+=1;continue};
            if ss.iter().filter(|s|s.role=="V"&&s.start==pred.index&&s.end==pred.index+1).count()!=1{stats.malformed_role_columns+=1;continue}
            let did=evidence_id("document",doc);let sid=evidence_id("sentence",&us.id);let pid=evidence_id("predicate",&format!("{}/{}",us.id,pred.index));
            let (mut slots,mut labels,mut incomplete)=(vec![],BTreeSet::new(),false);
            for s in &ss{
                if s.role.starts_with("C-ARG")||s.role.starts_with("R-ARG"){incomplete=true;continue}
                if !core(&s.role){continue}
                stats.core_spans+=1;
                if !labels.insert(s.role.clone()){incomplete=true;}
                let Some(slot)=slot(s,t,&us.tokens)else{stats.rejected_core_spans+=1;incomplete=true;continue};
                stats.aligned_core_spans+=1;
                p.entry(PartialRole{lemma:t.lemma.clone(),roleset:pred.sense.clone(),voice:v.clone(),slot:slot.clone()}).or_default().add(&did,&sid,&pid);
                slots.push(slot);
            }
            if incomplete||slots.is_empty(){stats.incomplete_frames+=1;continue}
            // Span parser returns source order; preserve participant order
            // across same-relation and ditransitive arguments.
            m.entry(Frame{lemma:t.lemma.clone(),roleset:pred.sense.clone(),voice:v,slots}).or_default().add(&did,&sid,&pid);
            stats.complete_frames+=1;
        }
    }
}
#[derive(Deserialize)]
struct FileRec{path:String,doc:String,sha256:String}
#[derive(Deserialize)]
struct Manifest{source:String,commit:String,split:String,train_list_sha256:String,eligible_jobs:usize,downloaded:usize,files:Vec<FileRec>}
fn train(ud_path:&Path,list_path:&Path,license:&Path,manifest_path:&Path,dir:&Path,out:&Path)->Res<serde_json::Value>{
    if out.exists(){return Err("immutable output exists".into())}
    let raw=fs::read(ud_path)?;let list=fs::read(list_path)?;
    if hash(&raw)!=UD_SHA||hash(&list)!=TRAIN_LIST||hash(fs::read(license)?)!=PB_LICENSE{return Err("pinned TRAIN/license mismatch".into())}
    let allow:BTreeSet<_>=std::str::from_utf8(&list)?.lines().filter(|s|!s.trim().is_empty()).map(|s|format!("data/google/ewt/{}.gold_skel",s.trim())).collect();
    let mem=fs::read(manifest_path)?;let manifest:Manifest=serde_json::from_slice(&mem)?;
    if manifest.source!=PB||manifest.commit!=COMMIT||manifest.split!="train"||manifest.train_list_sha256!=TRAIN_LIST||manifest.downloaded!=manifest.files.len()||manifest.eligible_jobs!=allow.len(){return Err("PB manifest mismatch".into())}
    let ud=parse_ud(std::str::from_utf8(&raw)?)?;
    let mut stats=Stats{ud_train_docs:ud.len(),ud_train_sentences:ud.values().map(BTreeMap::len).sum(),..Stats::default()};
    let mut frames=BTreeMap::new();let mut partial=BTreeMap::new();let mut seen=BTreeSet::new();
    for f in &manifest.files{
        if !allow.contains(&f.path)||!seen.insert(&f.doc)||f.doc.contains(['/', '\\'])||f.doc.contains(".."){return Err("non-TRAIN or duplicate PB file".into())}
        let path_doc=f.path.strip_prefix("data/google/ewt/").and_then(|s|s.strip_suffix(".xml.gold_skel")).ok_or("PB filename")?;
        let parts:Vec<_>=path_doc.split('/').collect();
        if parts.len()!=3||f.doc!=format!("{}-{}",parts[0],parts[2]){return Err("PB document crosswalk mismatch".into())}
        let us=ud.get(&f.doc).ok_or("PB occurs outside UD TRAIN")?;
        let b=fs::read(dir.join(format!("{}.gold_skel",f.doc)))?;
        if hash(&b)!=f.sha256{return Err("PB source fingerprint mismatch".into())}
        let pb=parse_pb(std::str::from_utf8(&b)?,&f.path).map_err(|e|format!("PB {}: {e}",f.doc))?;
        ingest(&f.doc,us,&pb,&mut frames,&mut partial,&mut stats);
    }
    let m=Memory{schema:"idea-a7d-pb-ud-role-prior-v1".into(),source:PB.into(),commit:COMMIT.into(),split:"train".into(),
        pb_manifest_sha256:hash(mem),train_list_sha256:TRAIN_LIST.into(),ud_train_sha256:UD_SHA.into(),license_sha256:PB_LICENSE.into(),
        stats,frames:frames.into_iter().collect(),partial_roles:partial.into_iter().collect(),
        note:"Human PropBank roleset-specific core roles aligned to direct UD dependency heads on exact POS/token/sentence/lemma evidence. No global ARG-to-agent conversion, no assertion. Partial evidence never promoted to complete frames.".into()};
    let b=serde_json::to_vec(&m)?;let d=hash(&b);let mut f=fs::OpenOptions::new().create_new(true).write(true).open(out)?;f.write_all(&b)?;f.sync_all()?;drop(f);inspect(out,&d)
}
fn valid(e:&Support)->bool{e.occurrences as usize>=e.predicate_ids.len()&&e.predicate_ids.len()>=e.sentences.len()&&e.sentences.len()>=e.documents.len()&&!e.documents.is_empty()}
fn cold(path:&Path,d:&str)->Res<Memory>{
    let b=fs::read(path)?;if hash(&b)!=d{return Err("role memory fingerprint mismatch".into())}
    let m:Memory=serde_json::from_slice(&b)?;
    if b!=serde_json::to_vec(&m)?||m.source!=PB||m.commit!=COMMIT||m.split!="train"||m.train_list_sha256!=TRAIN_LIST||m.ud_train_sha256!=UD_SHA||m.license_sha256!=PB_LICENSE{return Err("canonical source mismatch".into())}
    if m.frames.windows(2).any(|xs|xs[0].0>=xs[1].0)||m.partial_roles.windows(2).any(|xs|xs[0].0>=xs[1].0)||m.frames.iter().any(|(_,e)|!valid(e))||m.partial_roles.iter().any(|(_,e)|!valid(e)){return Err("invalid role evidence order/count".into())}
    Ok(m)
}
fn inspect(path:&Path,d:&str)->Res<serde_json::Value>{
    let m=cold(path,d)?;
    let mut voices=BTreeMap::<String,[usize;2]>::new();for (f,e) in &m.frames{let a=voices.entry(f.voice.clone()).or_default();a[0]+=1;if e.documents.len()>=2{a[1]+=1;}}
    let lemmas=m.frames.iter().map(|(f,_)|&f.lemma).collect::<BTreeSet<_>>();
    let senses=m.frames.iter().map(|(f,_)|&f.roleset).collect::<BTreeSet<_>>();
    let multi=m.frames.iter().filter(|(_,e)|e.documents.len()>=2).count();
    let mut projected=BTreeMap::<(String,String,Vec<(String,String,Vec<String>)>),BTreeSet<(String,Vec<String>)>>::new();
    for (f,_) in &m.frames{
        // Syntactic projection removes UPOS and retains complete relation/side
        // and case-marker signature; compare all possible roleset assignments.
        let slots=&f.slots;
        let k=(f.lemma.clone(),f.voice.clone(),slots.iter().map(|s|(s.side.clone(),s.relation.clone(),s.case_lemmas.clone())).collect());
        projected.entry(k).or_default().insert((f.roleset.clone(),slots.iter().map(|s|s.role.clone()).collect()));
    }
    Ok(serde_json::json!({"schema":m.schema,"source":m.source,"commit":COMMIT,"split":"train","ud_commit":UD_COMMIT,
        "pb_manifest_sha256":m.pb_manifest_sha256,"canonical_sha256":d,"stats":m.stats,"distinct_complete_frames":m.frames.len(),"multi_document_complete_frames":multi,
        "distinct_partial_roles":m.partial_roles.len(),"multi_document_partial_roles":m.partial_roles.iter().filter(|(_,e)|e.documents.len()>=2).count(),
        "distinct_complete_frame_lemmas":lemmas.len(),"rolesets":senses.len(),"voice_frame_counts_total_and_multi_document":voices,
        "projected_syntax_keys":projected.len(),"projected_keys_with_alternative_rolesets_or_roles":projected.values().filter(|v|v.len()>1).count(),
        "asserted_world_facts":0,"evaluation":"TRAIN annotation inventory only; no development or test data accessed"}))
}
fn main()->Res<()>{
    let args:Vec<_>=std::env::args().skip(1).collect();
    let result=match args.as_slice(){
        [mode,ud,list,license,manifest,dir,out] if mode=="train"=>train(Path::new(ud),Path::new(list),Path::new(license),Path::new(manifest),Path::new(dir),Path::new(out))?,
        [mode,path,d] if mode=="inspect"=>inspect(Path::new(path),d)?,
        [mode,path,d,lemma] if mode=="lookup"=>{
            let m=cold(Path::new(path),d)?;
            serde_json::json!({"lemma":lemma,"complete_candidates":m.frames.iter().filter(|(f,_)|&f.lemma==lemma).collect::<Vec<_>>(),
                "partial_evidence":m.partial_roles.iter().filter(|(f,_)|&f.lemma==lemma).collect::<Vec<_>>(),
                "selected":null,"source":PB,"commit":COMMIT,"grounded":false,"note":m.note})
        },
        _=>return Err("usage: train UD_TRAIN PB_TRAIN_LIST PB_LICENSE PB_MANIFEST PB_DIR OUT | inspect MEMORY EXPECTED_SHA | lookup MEMORY EXPECTED_SHA LEMMA".into())
    };println!("{}",serde_json::to_string_pretty(&result)?);Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn keeps_roleset_scoped_voice_and_alignment(){
        // Authored annotation regression, not an external benchmark.
        let ud="# newdoc id = sample-x\n# sent_id = sample-x-0001\n# text = Ivy rested.\n1\tIvy\tIvy\tPROPN\tNNP\t_\t2\tnsubj\t_\t_\n2\trested\trest\tVERB\tVBD\tVerbForm=Fin\t0\troot\t_\t_\n3\t.\t.\tPUNCT\t.\t_\t2\tpunct\t_\t_\n";
        let pb="google/ewt/sample/00/x.xml 0 0 [WORD] NNP * - - (ARG1*)\ngoogle/ewt/sample/00/x.xml 0 1 [WORD] VBD * rest rest.99 (V*)\ngoogle/ewt/sample/00/x.xml 0 2 [WORD] . * - - *\n";
        let mut f=BTreeMap::new();let mut p=BTreeMap::new();let mut s=Stats::default();
        ingest("sample-x",&parse_ud(ud).unwrap()["sample-x"],&parse_pb(pb,"data/google/ewt/sample/00/x.xml.gold_skel").unwrap(),&mut f,&mut p,&mut s);
        let frame=f.keys().next().unwrap();assert_eq!(frame.roleset,"rest.99");assert_eq!(frame.slots[0].role,"ARG1");assert_eq!(frame.slots[0].relation,"nsubj");assert_eq!(s.complete_frames,1);
        assert!(p.keys().all(|r|r.roleset=="rest.99"));
    }
    #[test]fn no_alignment_by_count_only(){
        let ud="# newdoc id = d\n# sent_id = d-0001\n# text = rested\n1\trested\trest\tVERB\tVBD\t_\t0\troot\t_\t_\n";
        let pb="google/ewt/sample/00/x.xml 0 0 [WORD] NN * rest rest.99 (V*)\n";
        let mut f=BTreeMap::new();let mut p=BTreeMap::new();let mut s=Stats::default();
        ingest("d",&parse_ud(ud).unwrap()["d"],&parse_pb(pb,"data/google/ewt/sample/00/x.xml.gold_skel").unwrap(),&mut f,&mut p,&mut s);
        assert_eq!(s.alignment_rejected_sentences,1);assert!(f.is_empty()&&p.is_empty())
    }
    #[test]fn span_parser_rejects_malformed_and_accepts_contiguous(){
        let row=|x:&str,i|PbToken{index:i,xpos:"NN".into(),lemma:"-".into(),sense:"-".into(),roles:vec![x.into()]};
        assert_eq!(spans(&[row("(ARG2*",0),row("*)",1)],0).unwrap(),vec![Span{role:"ARG2".into(),start:0,end:2}]);
        assert!(spans(&[row("(ARG2*",0)],0).is_none());
    }
}
