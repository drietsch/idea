//! EWT TRAIN-only lexical form/morphology evidence and raw span candidates.
//! No POS choice, semantic role, entity identity, or world fact is inferred.
use serde::{Deserialize,Serialize};
use sha2::{Sha256,Digest};
use std::{collections::{BTreeMap,BTreeSet},fs,io::Write,path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
const SRC:&str="UniversalDependencies/UD_English-EWT";
const COMMIT:&str="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c";
const TRAIN:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
pub(super) const PUBLIC_SCHEMA:&str="idea-a7-ewt-lexical-public-v1";
const LIC:&str="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7";
fn sha(x:impl AsRef<[u8]>)->String{format!("{:x}",Sha256::digest(x))}
fn id(kind:&str,x:&str)->String{sha(format!("{SRC}/{COMMIT}/train/{kind}/{x}"))}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Reading{lemma:String,upos:String,xpos:String,feats:BTreeMap<String,String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Component{form:String,reading:Reading}
#[derive(Default,Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Evidence{occurrences:usize,sentence_ids:BTreeSet<String>,document_ids:BTreeSet<String>}
impl Evidence{fn add(&mut self,s:&str,d:&str){self.occurrences+=1;self.sentence_ids.insert(s.into());self.document_ids.insert(d.into());}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Entry{form:String,reading:Reading,support:Evidence}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Wrapper{form:String,components:Vec<Component>,support:Evidence}
#[derive(Clone,Debug,Default,Serialize,Deserialize,PartialEq,Eq)]
struct Counts{sentences:usize,documents:usize,basic_tokens:usize,multiword_wrappers:usize,empty_enhanced:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub(super) struct Memory{schema:String,source:String,commit:String,split:String,source_sha256:String,license_sha256:String,counts:Counts,entries:Vec<Entry>,wrappers:Vec<Wrapper>,enhanced_only:Vec<Entry>,note:String}
fn reading(c:&[&str])->Res<Reading>{
    let feats=if c[5]=="_"{BTreeMap::new()}else{
        c[5].split('|').map(|x|{let(k,v)=x.split_once('=').ok_or("invalid feature")?;Ok((k.into(),v.into()))}).collect::<Res<_>>()?
    };Ok(Reading{lemma:c[2].into(),upos:c[3].into(),xpos:c[4].into(),feats})
}
type EntryMap=BTreeMap<(String,Reading),Evidence>;
type WrapperMap=BTreeMap<(String,Vec<Component>),Evidence>;
#[derive(Default)]
struct Sentence{doc:String,sid:String,text:bool,basic:BTreeMap<usize,Component>,wrap:Vec<(usize,usize,String)>,empty:Vec<Component>}
fn finish(s:&mut Sentence,docs:&mut BTreeSet<String>,ids:&mut BTreeSet<String>,entries:&mut EntryMap,wrappers:&mut WrapperMap,enhanced:&mut EntryMap,c:&mut Counts)->Res<()>{
    if s.basic.is_empty(){
        if !s.sid.is_empty()||!s.wrap.is_empty()||!s.empty.is_empty(){return Err("sentence without basic tokens".into())}
        return Ok(())
    }
    if s.doc.is_empty()||s.sid.is_empty()||!s.text{return Err("missing sentence/document/text provenance".into())}
    if !ids.insert(s.sid.clone()){return Err("duplicate sentence ID".into())}
    docs.insert(s.doc.clone());let a=id("sentence",&s.sid);let b=id("document",&s.doc);
    for x in s.basic.values(){entries.entry((x.form.clone(),x.reading.clone())).or_default().add(&a,&b)}
    for x in &s.empty{enhanced.entry((x.form.clone(),x.reading.clone())).or_default().add(&a,&b)}
    for (lo,hi,form) in &s.wrap{
        if lo>=hi{return Err("invalid wrapper sequence".into())}
        let parts=(*lo..=*hi).map(|i|s.basic.get(&i).cloned().ok_or("wrapper component absent")).collect::<Result<Vec<_>,_>>()?;
        wrappers.entry((form.clone(),parts)).or_default().add(&a,&b);
    }
    c.sentences+=1;c.basic_tokens+=s.basic.len();c.multiword_wrappers+=s.wrap.len();c.empty_enhanced+=s.empty.len();
    s.sid.clear();s.text=false;s.basic.clear();s.wrap.clear();s.empty.clear();Ok(())
}
fn learn(raw:&str)->Res<Memory>{
    let mut s=Sentence::default();let mut counts=Counts::default();let mut docs=BTreeSet::new();let mut ids=BTreeSet::new();
    let mut entries=EntryMap::new();let mut wrappers=WrapperMap::new();let mut enhanced=EntryMap::new();
    for (n,line) in raw.lines().enumerate(){
        if line.is_empty(){finish(&mut s,&mut docs,&mut ids,&mut entries,&mut wrappers,&mut enhanced,&mut counts)?;continue}
        if let Some(v)=line.strip_prefix("# newdoc id = "){
            if !s.sid.is_empty(){return Err("document changed within sentence".into())}s.doc=v.into();continue
        }
        if let Some(v)=line.strip_prefix("# sent_id = "){if !s.sid.is_empty(){return Err("duplicate sentence metadata".into())}s.sid=v.into();continue}
        if line.starts_with("# text = "){s.text=true;continue}
        if line.starts_with('#'){continue}
        let c:Vec<_>=line.split('\t').collect();if c.len()!=10{return Err(format!("invalid CoNLL-U columns at line {}",n+1).into())}
        if let Some((lo,hi))=c[0].split_once('-'){s.wrap.push((lo.parse()?,hi.parse()?,c[1].into()));continue}
        let item=Component{form:c[1].into(),reading:reading(&c)?};
        if c[0].contains('.') {s.empty.push(item);continue}
        if s.basic.insert(c[0].parse()?,item).is_some(){return Err("duplicate basic token ID".into())}
    }
    finish(&mut s,&mut docs,&mut ids,&mut entries,&mut wrappers,&mut enhanced,&mut counts)?;
    counts.documents=docs.len();
    let es=|m:EntryMap|m.into_iter().map(|((form,reading),support)|Entry{form,reading,support}).collect();
    Ok(Memory{schema:"idea-a7-ewt-lexical-prior-v1".into(),source:SRC.into(),commit:COMMIT.into(),split:"train".into(),
        source_sha256:TRAIN.into(),license_sha256:LIC.into(),counts,entries:es(entries),enhanced_only:es(enhanced),
        wrappers:wrappers.into_iter().map(|((form,components),support)|Wrapper{form,components,support}).collect(),
        note:"Human-annotated lexical evidence only; all observed readings preserved, no POS or sense chosen, no referent/semantic role/world assertion. Enhanced empty nodes recorded separately, never used as raw surface lookup.".into()})
}
fn valid_evidence(e:&Evidence)->bool{e.occurrences>=e.sentence_ids.len()&&e.sentence_ids.len()>=e.document_ids.len()&&!e.document_ids.is_empty()&&e.sentence_ids.iter().chain(&e.document_ids).all(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
pub(super) fn cold(path:&Path,expected:Option<&str>)->Res<(Memory,String)>{
    let b=fs::read(path)?;let d=sha(&b);
    if expected.is_some_and(|x|x!=d){return Err("memory fingerprint mismatch".into())}
    let m:Memory=serde_json::from_slice(&b)?;
    if !matches!(m.schema.as_str(),"idea-a7-ewt-lexical-prior-v1"|PUBLIC_SCHEMA)||m.source!=SRC||m.commit!=COMMIT||m.split!="train"||m.source_sha256!=TRAIN||m.license_sha256!=LIC{return Err("source metadata mismatch".into())}
    if b!=serde_json::to_vec(&m)? {return Err("noncanonical memory".into())}
    let check=|r:&[Entry]|r.windows(2).all(|p|(&p[0].form,&p[0].reading)<(&p[1].form,&p[1].reading))&&r.iter().all(|x|valid_evidence(&x.support));
    if !check(&m.entries)||!check(&m.enhanced_only)||!m.wrappers.windows(2).all(|p|(&p[0].form,&p[0].components)<(&p[1].form,&p[1].components))||!m.wrappers.iter().all(|x|x.components.len()>=2&&valid_evidence(&x.support)){return Err("lexical evidence order or support invalid".into())}
    if m.entries.iter().map(|x|x.support.occurrences).sum::<usize>()!=m.counts.basic_tokens||
        m.wrappers.iter().map(|x|x.support.occurrences).sum::<usize>()!=m.counts.multiword_wrappers||
        m.enhanced_only.iter().map(|x|x.support.occurrences).sum::<usize>()!=m.counts.empty_enhanced{return Err("occurrence counts mismatch".into())}
    Ok((m,d))
}
/// Conservative publication filter: remove contact-like individual lexical
/// forms, lemmas, wrapper components and unusually long strings. This is
/// data minimization, not a general-purpose anonymizer or a claim that the
/// underlying source is private. All retained morphology/evidence is unchanged.
pub(super) fn public_safe_surface(s:&str)->bool{
    let l=s.to_lowercase();
    let digits=s.chars().filter(|c|c.is_ascii_digit()).count();
    let domain=[".com",".org",".net",".edu",".gov",".int",".uk",".de",".at",".io",".us",".ca",".au",".info",".biz"].iter().any(|d|l.ends_with(d)&&l.len()>d.len());
    s.len()<=64&&digits<8&&!(s.len()>1&&s.contains('@'))&&
        !l.starts_with("www.")&&!l.contains("://")&&!domain&&
        !(s.chars().any(|c|c.is_alphanumeric())&&(s.contains('/')||s.contains('\\')))
}
pub(super) fn public_filtered(m:&Memory)->Memory{
    let mut m=m.clone();
    let entry=|e:&Entry|public_safe_surface(&e.form)&&public_safe_surface(&e.reading.lemma);
    m.entries.retain(entry);m.enhanced_only.retain(entry);
    m.wrappers.retain(|w|public_safe_surface(&w.form)&&w.components.iter().all(|c|public_safe_surface(&c.form)&&public_safe_surface(&c.reading.lemma)));
    m.counts.basic_tokens=m.entries.iter().map(|x|x.support.occurrences).sum();
    m.counts.multiword_wrappers=m.wrappers.iter().map(|x|x.support.occurrences).sum();
    m.counts.empty_enhanced=m.enhanced_only.iter().map(|x|x.support.occurrences).sum();
    m.schema=PUBLIC_SCHEMA.into();
    m.note="Public EWT TRAIN lexical derivative. Contact-like forms, domain/path-like forms, long digit strings and forms over 64 bytes removed from all lexical entries and wrapper components. Remaining readings and evidence unchanged. No source passages or world assertions; annotations/database CC BY-SA 4.0.".into();
    m
}
/// Read-only exact basic noun-plural evidence for A9q procedural acquisition.
/// Keep the original canonical entry ordinal and payload; no forms inferred,
/// no wrappers/enhanced nodes and no source sentences exposed.
pub(super) fn noun_plural_evidence(m:&Memory)->Res<Vec<serde_json::Value>>{
    m.entries.iter().enumerate().filter(|(_,e)|e.reading.upos=="NOUN"&&e.reading.xpos=="NNS"&&e.reading.feats.get("Number").map(String::as_str)==Some("Plur"))
        .map(|(ordinal,e)|{let row=serde_json::to_value(e)?;let record_sha256=sha(serde_json::to_vec(&row)?);
            Ok(serde_json::json!({"ordinal":ordinal,"record_sha256":record_sha256,"record":row}))}).collect()
}
pub(super) fn summary(m:&Memory,digest:&str)->serde_json::Value{
    let mut forms=BTreeMap::<&str,BTreeSet<&Reading>>::new();
    let mut pos=BTreeMap::<String,usize>::new();
    let mut lemmas=BTreeSet::new();
    for e in &m.entries{forms.entry(&e.form).or_default().insert(&e.reading);lemmas.insert(&e.reading.lemma);*pos.entry(e.reading.upos.clone()).or_default()+=e.support.occurrences;}
    serde_json::json!({"source":SRC,"commit":COMMIT,"split":"train","schema":m.schema,
        "source_sha256":TRAIN,"license_sha256":LIC,"canonical_sha256":digest,"counts":m.counts,
        "distinct_forms":forms.len(),"distinct_lemmas":lemmas.len(),"lexical_readings":m.entries.len(),
        "ambiguous_forms":forms.values().filter(|v|v.len()>1).count(),
        "multi_document_readings":m.entries.iter().filter(|x|x.support.document_ids.len()>=2).count(),
        "wrapper_forms":m.wrappers.iter().map(|x|&x.form).collect::<BTreeSet<_>>().len(),
        "wrapper_analyses":m.wrappers.len(),"enhanced_only_analyses":m.enhanced_only.len(),
        "pos_occurrences":pos,"asserted_facts":0,"evaluation":"training inventory only; no dev/test accessed"})
}
fn train(path:&Path,license:&Path,out:&Path)->Res<serde_json::Value>{
    if out.exists(){return Err("immutable output exists".into())}
    let b=fs::read(path)?;if sha(&b)!=TRAIN||sha(fs::read(license)?)!=LIC{return Err("pinned TRAIN/license fingerprint mismatch".into())}
    let m=learn(std::str::from_utf8(&b)?)?;let bytes=serde_json::to_vec(&m)?;let d=sha(&bytes);
    let mut f=fs::OpenOptions::new().create_new(true).write(true).open(out)?;f.write_all(&bytes)?;f.sync_all()?;drop(f);
    let (m,c)=cold(out,Some(&d))?;Ok(summary(&m,&c))
}
#[derive(Debug,Serialize)]
struct Span<'a>{start_byte:usize,end_byte:usize,surface:&'a str}
fn spans(text:&str)->Vec<Span<'_>>{
    let chars:Vec<_>=text.char_indices().collect();let mut out=vec![];let mut i=0;
    while i<chars.len(){
        let (start,c)=chars[i];if c.is_whitespace(){i+=1;continue}
        i+=1;
        if c.is_alphanumeric(){
            while i<chars.len(){
                let c=chars[i].1;
                // Keep internal apostrophes/hyphens in orthographic tokens.
                // Segmentation is proposed by learned wrappers below.
                if c.is_alphanumeric()||(matches!(c,'\''|'’'|'-')&&i+1<chars.len()&&chars[i+1].1.is_alphanumeric()){i+=1}else{break}
            }
        }
        let end=chars.get(i).map_or(text.len(),|x|x.0);
        out.push(Span{start_byte:start,end_byte:end,surface:&text[start..end]});
    }
    out
}
struct Index<'a>{exact:BTreeMap<&'a str,Vec<&'a Entry>>,fold:BTreeMap<String,Vec<&'a Entry>>,wrappers:BTreeMap<String,Vec<&'a Wrapper>>}
impl<'a> Index<'a>{
    fn new(m:&'a Memory)->Self{
        let mut i=Self{exact:BTreeMap::new(),fold:BTreeMap::new(),wrappers:BTreeMap::new()};
        for e in &m.entries{i.exact.entry(e.form.as_str()).or_default().push(e);i.fold.entry(e.form.to_lowercase()).or_default().push(e)}
        for w in &m.wrappers{i.wrappers.entry(w.form.to_lowercase()).or_default().push(w)}
        i
    }
    fn lookup(&self,text:&str)->serde_json::Value{
        let parts=spans(text);
        // Keep base orthographic spans and additional attested no-whitespace
        // merged spans (e.g. punctuation-bearing forms). Never pick a path.
        let mut lattice=vec![];
        for (i,s) in parts.iter().enumerate(){
            let mut candidates=vec![];
            for end in i..parts.len().min(i+12){
                if end>i&&parts[end-1].end_byte!=parts[end].start_byte{break}
                let a=s.start_byte;let b=parts[end].end_byte;
                let form=&text[a..b];let folded=form.to_lowercase();
                let exact=self.exact.get(form).cloned().unwrap_or_default();
                let variants=self.fold.get(&folded).map(|r|r.iter().filter(|e|e.form!=form).copied().collect::<Vec<_>>()).unwrap_or_default();
                let wrapper=self.wrappers.get(&folded).cloned().unwrap_or_default();
                if end!=i&&exact.is_empty()&&variants.is_empty()&&wrapper.is_empty(){continue}
                candidates.push(serde_json::json!({"start_byte":a,"end_byte":b,"surface":form,"exact_readings":exact,
                    "case_variant_readings":variants,"observed_wrapper_paths":wrapper,
                    "status":if exact.is_empty()&&variants.is_empty()&&wrapper.is_empty(){"unknown_surface"}else{"lexical_candidates"},
                    "selected":null,"source":SRC,"source_commit":COMMIT,"split":"train","grounded":false}));
            }
            lattice.extend(candidates);
        }
        serde_json::json!({"text":text,"orthographic_spans":parts,"span_lattice":lattice,"selected_path":null,
            "note":"Candidates only: exact and lowercase surface variants separated; wrappers provide observed segmentation/reading paths. No sense, identity, role or world truth inferred."})
    }
}
pub(super) fn lookup(m:&Memory,text:&str)->serde_json::Value { Index::new(m).lookup(text) }
pub(super) fn run()->Res<()>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    let r=match a.as_slice(){
        [mode,raw,license,out] if mode=="train"=>train(Path::new(raw),Path::new(license),Path::new(out))?,
        [mode,path,digest] if mode=="inspect"=>{let(m,d)=cold(Path::new(path),Some(digest))?;summary(&m,&d)},
        [mode,path,digest,text] if mode=="lookup"=>{let(m,_)=cold(Path::new(path),Some(digest))?;Index::new(&m).lookup(text)},
        _=>return Err("usage: train TRAIN LICENSE OUT | inspect MEMORY EXPECTED_SHA256 | lookup MEMORY EXPECTED_SHA256 TEXT".into())
    };println!("{}",serde_json::to_string_pretty(&r)?);Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    const RAW:&str=concat!(
      "# newdoc id = unit-A\n# sent_id = sample-A\n# text = Mira won't row.\n",
      "1\tMira\tMira\tPROPN\tNNP\tNumber=Sing\t3\tnsubj\t_\t_\n",
      "2-3\twon't\t_\t_\t_\t_\t_\t_\t_\t_\n",
      "2\two\twill\tAUX\tMD\tVerbForm=Fin\t4\taux\t_\t_\n",
      "3\tn't\tnot\tPART\tRB\tPolarity=Neg\t4\tadvmod\t_\t_\n",
      "4\trow\trow\tVERB\tVB\tVerbForm=Inf\t0\troot\t_\t_\n",
      "5\t.\t.\tPUNCT\t.\t_\t4\tpunct\t_\t_\n\n",
      "# newdoc id = unit-B\n# sent_id = sample-B\n# text = A row.\n",
      "1\tA\ta\tDET\tDT\tDefinite=Ind|PronType=Art\t2\tdet\t_\t_\n",
      "2\trow\trow\tNOUN\tNN\tNumber=Sing\t0\troot\t_\t_\n",
      "3\t.\t.\tPUNCT\t.\t_\t2\tpunct\t_\t_\n"
    );
    #[test]fn public_filter_removes_contact_forms_without_erasing_language(){
        for value in ["sample@example.invalid","https://example.invalid/x","www.example.invalid","123-456-7890","12345678","a/b","example.com"]{assert!(!public_safe_surface(value),"{value}")}
        for value in ["helped","cabin","Néva","won't","-","@","12.5"]{assert!(public_safe_surface(value),"{value}")}
        let original=learn(RAW).unwrap();let filtered=public_filtered(&original);
        assert_eq!(filtered.schema,PUBLIC_SCHEMA);
        assert_eq!(filtered.entries,original.entries);
        assert_eq!(filtered,public_filtered(&filtered));
    }
    #[test]fn all_observed_readings_and_wrapper(){
        let m=learn(RAW).unwrap();assert_eq!(m.counts.basic_tokens,8);assert_eq!(m.counts.documents,2);
        let r=Index::new(&m).lookup("Mira won't row.");
        let a=r["span_lattice"].as_array().unwrap();
        assert_eq!(a.iter().find(|x|x["surface"]=="row").unwrap()["exact_readings"].as_array().unwrap().len(),2);
        assert_eq!(a.iter().find(|x|x["surface"]=="won't").unwrap()["observed_wrapper_paths"][0]["components"].as_array().unwrap().len(),2);
        assert!(r["selected_path"].is_null());
        let dot=m.entries.iter().find(|x|x.form==".").unwrap();
        assert_eq!(dot.support.document_ids.len(),2);
    }
    #[test]fn raw_utf8_byte_spans_unknown_and_case(){
        let m=learn(RAW).unwrap();let text="  MIRA héx.";let r=Index::new(&m).lookup(text);
        for x in r["span_lattice"].as_array().unwrap(){let a=x["start_byte"].as_u64().unwrap() as usize;let b=x["end_byte"].as_u64().unwrap() as usize;assert_eq!(&text[a..b],x["surface"].as_str().unwrap())}
        let a=r["span_lattice"].as_array().unwrap();assert_eq!(a[0]["case_variant_readings"].as_array().unwrap().len(),1);assert_eq!(a[1]["status"],"unknown_surface");
    }
    #[test]fn deterministic_canonical_and_bad_wrapper(){
        let a=serde_json::to_vec(&learn(RAW).unwrap()).unwrap();assert_eq!(a,serde_json::to_vec(&learn(RAW).unwrap()).unwrap());
        assert!(learn(&RAW.replace("2-3\t","2-9\t")).is_err());
    }
}
