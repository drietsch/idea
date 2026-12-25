//! A7 training-only syntax pattern induction over human UD annotations.
//! Explicit dependency relations are syntax, NOT semantic agent/theme roles.
//! No neural weights, no inference on held-out data, no world assertions.
use serde::{Deserialize, Serialize};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet}, fs, io::Write, path::Path};

type Res<T>=Result<T,Box<dyn std::error::Error>>;
const COMMIT:&str="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c";
const SOURCE:&str="UniversalDependencies/UD_English-EWT";
const TRAIN_SHA:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
const LICENSE_SHA:&str="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7";
fn hash(data:impl AsRef<[u8]>)->String{format!("{:x}",Sha256::digest(data.as_ref()))}
fn evidence_id(kind:&str,id:&str)->String{hash(format!("{SOURCE}/{COMMIT}/train/{kind}/{id}"))}

#[derive(Clone,Debug)]
struct Tok { id:usize,form:String,lemma:String,pos:String,feats:BTreeMap<String,String>,head:usize,rel:String }
#[derive(Clone,Debug)]
struct Sentence{doc:String,id:String,tokens:Vec<Tok>}
#[derive(Default,Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Counts{sentences:usize,documents:usize,basic_tokens:usize,multiword_wrappers:usize,empty_enhanced_nodes:usize}
#[derive(Default)]
struct Corpus{sentences:Vec<Sentence>,counts:Counts}
fn parse_feats(s:&str)->Res<BTreeMap<String,String>>{
    if s=="_"{return Ok(BTreeMap::new())}
    s.split('|').map(|x|{let (k,v)=x.split_once('=').ok_or("invalid feature")?;Ok((k.into(),v.into()))}).collect()
}
fn finish(out:&mut Corpus,doc:&str,id:&mut String,text:&mut bool,tokens:&mut Vec<Tok>)->Res<()>{
    if tokens.is_empty(){if !id.is_empty(){return Err("sentence without basic tokens".into())}return Ok(())}
    if doc.is_empty()||id.is_empty()||!*text{return Err("missing provenance or text".into())}
    let ids:BTreeMap<_,_>=tokens.iter().map(|t|(t.id,t)).collect();
    if ids.len()!=tokens.len()||tokens.iter().filter(|t|t.head==0).count()!=1{return Err("duplicate token or invalid root count".into())}
    for t in tokens.iter(){
        let mut seen=BTreeSet::new();let mut cur=t.id;
        while cur!=0{if !seen.insert(cur){return Err("cyclic basic dependency".into())}
            cur=ids.get(&cur).ok_or("dangling basic dependency")?.head;}
    }
    out.counts.basic_tokens+=tokens.len();out.counts.sentences+=1;
    out.sentences.push(Sentence{doc:doc.into(),id:std::mem::take(id),tokens:std::mem::take(tokens)});
    *text=false;Ok(())
}
fn parse(raw:&str)->Res<Corpus>{
    let mut out=Corpus::default();let mut doc=String::new();let mut sent=String::new();
    let mut text=false;let mut tokens=vec![];
    for (n,line) in raw.lines().enumerate(){
        if line.is_empty(){finish(&mut out,&doc,&mut sent,&mut text,&mut tokens)?;continue}
        if let Some(v)=line.strip_prefix("# newdoc id = "){
            if !tokens.is_empty()||!sent.is_empty(){return Err("document changed within sentence".into())}
            doc=v.into();continue
        }
        if let Some(v)=line.strip_prefix("# sent_id = "){if !sent.is_empty(){return Err("duplicate sentence ID metadata".into())}sent=v.into();continue}
        if line.starts_with("# text = "){text=true;continue}
        if line.starts_with('#'){continue}
        let c:Vec<_>=line.split('\t').collect();
        if c.len()!=10{return Err(format!("line {} has {} columns",n+1,c.len()).into())}
        // Multiword wrappers and enhanced empty nodes are not basic dependency
        // tokens. Count them, preserve their existence in metadata, do not
        // incorrectly turn them into independent syntactic witnesses.
        if c[0].contains('-'){out.counts.multiword_wrappers+=1;continue}
        if c[0].contains('.') {out.counts.empty_enhanced_nodes+=1;continue}
        tokens.push(Tok{id:c[0].parse()?,form:c[1].into(),lemma:c[2].into(),pos:c[3].into(),
            feats:parse_feats(c[5])?,head:c[6].parse()?,rel:c[7].into()});
    }
    finish(&mut out,&doc,&mut sent,&mut text,&mut tokens)?;
    let names:BTreeSet<_>=out.sentences.iter().map(|s|&s.doc).collect();
    let ids:BTreeSet<_>=out.sentences.iter().map(|s|&s.id).collect();
    if ids.len()!=out.sentences.len(){return Err("duplicate source sentence ID".into())}
    out.counts.documents=names.len();Ok(out)
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Class{upos:String,morph:BTreeMap<String,String>}
fn class(t:&Tok)->Class{
    let keys=["Case","Definite","Number","Person","Gender","Poss","PronType","Reflex","Polarity","VerbForm","Voice","Tense","Mood"];
    Class{upos:t.pos.clone(),morph:t.feats.iter().filter(|(k,_)|keys.contains(&k.as_str())).map(|(k,v)|(k.clone(),v.clone())).collect()}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Slot{side:String,relation:String,class:Class}
fn slot(head:&Tok,child:&Tok)->Slot{Slot{side:if child.id<head.id{"before"}else{"after"}.into(),relation:child.rel.clone(),class:class(child)}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Pattern{family:String,head:Class,attachment:Option<Slot>,children:Vec<Slot>,surface:Option<String>,lemma:Option<String>}
#[derive(Default,Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Evidence{occurrences:usize,sentence_ids:BTreeSet<String>,document_ids:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Record{pattern:Pattern,support:Evidence}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
struct Memory{schema:String,source:String,commit:String,split:String,source_sha256:String,license_sha256:String,counts:Counts,patterns:Vec<Record>,note:String}
fn base_rel(r:&str)->&str{r.split(':').next().unwrap_or(r)}
fn is_argument(r:&str)->bool{matches!(base_rel(r),"nsubj"|"csubj"|"obj"|"iobj"|"obl"|"expl"|"ccomp"|"xcomp")}
fn is_comp(r:&str)->bool{matches!(base_rel(r),"ccomp"|"xcomp"|"acl"|"advcl")}
fn is_nominal_child(r:&str)->bool{matches!(base_rel(r),"det"|"amod"|"nummod"|"compound"|"flat"|"fixed"|"nmod"|"case"|"appos"|"acl"|"clf"|"conj")}
fn modifier_child(r:&str)->bool{matches!(base_rel(r),"aux"|"cop"|"mark"|"advmod"|"expl")}
fn pattern(family:&str,t:&Tok,attachment:Option<Slot>,kids:Vec<Slot>,lex:bool)->Pattern{
    Pattern{family:family.into(),head:class(t),attachment,children:kids,
        surface:lex.then(||t.form.to_lowercase()),lemma:lex.then(||t.lemma.to_lowercase())}
}
fn learn(c:&Corpus)->Memory{
    let mut m=BTreeMap::<Pattern,Evidence>::new();
    for s in &c.sentences{
        let sent=evidence_id("sentence",&s.id);let doc=evidence_id("document",&s.doc);
        let ids:BTreeMap<_,_>=s.tokens.iter().map(|t|(t.id,t)).collect();
        let mut children=BTreeMap::<usize,Vec<&Tok>>::new();
        for t in &s.tokens{children.entry(t.head).or_default().push(t)}
        let add=|map:&mut BTreeMap<Pattern,Evidence>,p:Pattern|{
            let e=map.entry(p).or_default();e.occurrences+=1;e.sentence_ids.insert(sent.clone());e.document_ids.insert(doc.clone());
        };
        for t in &s.tokens{
            let kids=children.get(&t.id).map(Vec::as_slice).unwrap_or(&[]);
            let parent=ids.get(&t.head).map(|p|Slot{side:if t.id<p.id{"before"}else{"after"}.into(),relation:t.rel.clone(),class:class(p)});
            let select=|pred:fn(&str)->bool|kids.iter().filter(|k|pred(&k.rel)).map(|k|slot(t,k)).collect::<Vec<_>>();
            if matches!(t.pos.as_str(),"NOUN"|"PROPN"|"PRON"){
                let nom=select(is_nominal_child);
                add(&mut m,pattern("nominal_shape",t,None,nom.clone(),false));
                if t.pos=="PROPN"{add(&mut m,pattern("name_shape",t,parent.clone(),nom,false))}
                if t.pos=="PRON"{
                    add(&mut m,pattern("pronoun_morphology",t,None,vec![],true));
                    // Pronoun attachment is syntax, not antecedent assignment.
                    if let Some(p)=ids.get(&t.head){
                        let attachment=Slot{side:if t.id<p.id{"before"}else{"after"}.into(),relation:t.rel.clone(),class:class(p)};
                        add(&mut m,pattern("pronoun_attachment",t,Some(attachment),vec![],false))
                    }
                }
            }
            if t.pos=="VERB"||kids.iter().any(|k|is_argument(&k.rel)){
                let selected=|r:&str|is_argument(r)||modifier_child(r);
                add(&mut m,pattern("argument_shape",t,None,select(selected),false));
            }
            if t.feats.get("Polarity").is_some_and(|x|x=="Neg"){
                let attach=ids.get(&t.head).map(|p|Slot{side:if t.id<p.id{"before"}else{"after"}.into(),relation:t.rel.clone(),class:class(p)});
                add(&mut m,pattern("negative_attachment_candidate",t,attach,select(modifier_child),true));
            }
            if is_comp(&t.rel){
                if let Some(p)=ids.get(&t.head){
                    let attach=Slot{side:if t.id<p.id{"before"}else{"after"}.into(),relation:t.rel.clone(),class:class(p)};
                    let selected=|r:&str|is_argument(r)||modifier_child(r);
                    add(&mut m,pattern("complement_or_subordinate_shape",t,Some(attach),select(selected),false));
                }
            }
        }
    }
    Memory{schema:"idea-a7-ud-syntax-prior-v1".into(),source:SOURCE.into(),commit:COMMIT.into(),split:"train".into(),
        source_sha256:TRAIN_SHA.into(),license_sha256:LICENSE_SHA.into(),counts:c.counts.clone(),
        patterns:m.into_iter().map(|(pattern,support)|Record{pattern,support}).collect(),
        note:"Syntactic annotations only; no semantic roles, scope truth, reference binding, or world assertions. Reusable if >=2 source documents; evidence IDs are hashed source document/sentence identifiers.".into()}
}
#[derive(Default,Serialize)]
struct FamilySummary{patterns:usize,occurrences:usize,reusable_patterns:usize,reusable_occurrences:usize}
fn summary(m:&Memory,canonical_sha:&str)->serde_json::Value{
    let mut family=BTreeMap::<String,FamilySummary>::new();
    for r in &m.patterns{
        let f=family.entry(r.pattern.family.clone()).or_default();f.patterns+=1;f.occurrences+=r.support.occurrences;
        if r.support.document_ids.len()>=2{f.reusable_patterns+=1;f.reusable_occurrences+=r.support.occurrences;}
    }
    serde_json::json!({"schema":m.schema,"source":m.source,"commit":m.commit,"split":m.split,
        "source_sha256":m.source_sha256,"license_sha256":m.license_sha256,"canonical_sha256":canonical_sha,
        "counts":m.counts,"patterns":m.patterns.len(),"families":family,
        "gate":"reusable pattern requires evidence from at least two unique source documents (not semantic truth)",
        "asserted_world_facts":0,"evaluation":"training inventory only; no dev/test accessed"})
}
fn write_new(path:&Path,bytes:&[u8])->Res<()>{
    let mut f=fs::OpenOptions::new().create_new(true).write(true).open(path)?;
    f.write_all(bytes)?;f.sync_all()?;Ok(())
}
fn inspect(path:&Path)->Res<serde_json::Value>{
    let raw=fs::read(path)?;let m:Memory=serde_json::from_slice(&raw)?;
    if m.schema!="idea-a7-ud-syntax-prior-v1"||m.source!=SOURCE||m.commit!=COMMIT||m.split!="train"||
        m.source_sha256!=TRAIN_SHA||m.license_sha256!=LICENSE_SHA{return Err("source manifest mismatch".into())}
    if raw!=serde_json::to_vec(&m)? {return Err("noncanonical or altered serialization".into())}
    if m.patterns.windows(2).any(|x|x[0].pattern>=x[1].pattern){return Err("noncanonical pattern order".into())}
    if m.patterns.iter().any(|r|r.support.sentence_ids.is_empty()||r.support.document_ids.is_empty()||
        r.support.occurrences<r.support.sentence_ids.len()||r.support.sentence_ids.len()<r.support.document_ids.len()){
        return Err("invalid support evidence".into())
    }
    Ok(summary(&m,&hash(raw)))
}
fn train(path:&Path,license:&Path,out:&Path)->Res<serde_json::Value>{
    if out.exists(){return Err("output exists; immutable artifact not overwritten".into())}
    let raw=fs::read(path)?;
    if hash(&raw)!=TRAIN_SHA||hash(fs::read(license)?)!=LICENSE_SHA{return Err("pinned TRAIN or license fingerprint mismatch".into())}
    let c=parse(std::str::from_utf8(&raw)?)?;
    let m=learn(&c);let bytes=serde_json::to_vec(&m)?;
    write_new(out,&bytes)?;
    let cold=inspect(out)?;if cold["canonical_sha256"]!=hash(&bytes){return Err("cold digest mismatch".into())}
    Ok(cold)
}
fn main()->Res<()>{
    let a:Vec<_>=std::env::args().skip(1).collect();
    let result=match a.as_slice(){
        [mode,raw,license,out] if mode=="train"=>train(Path::new(raw),Path::new(license),Path::new(out))?,
        [mode,mem] if mode=="inspect"=>inspect(Path::new(mem))?,
        _=>return Err("usage: idea-a7-ewt-trainer train TRAIN.conllu LICENSE.txt OUT.json | inspect OUT.json".into())
    };
    println!("{}",serde_json::to_string_pretty(&result)?);Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    const RAW:&str=concat!(
        "# newdoc id = invented-doc-1\n# sent_id = authored1\n# text = She did not tell Jo.\n",
        "1\tShe\tshe\tPRON\tPRP\tCase=Nom|Number=Sing|Person=3|PronType=Prs\t4\tnsubj\t_\t_\n",
        "2\tdid\tdo\tAUX\tVBD\tVerbForm=Fin\t4\taux\t_\t_\n",
        "3\tnot\tnot\tPART\tRB\tPolarity=Neg\t4\tadvmod\t_\t_\n",
        "4\ttell\ttell\tVERB\tVB\tVerbForm=Inf\t0\troot\t_\t_\n",
        "5\tJo\tJo\tPROPN\tNNP\tNumber=Sing\t4\tobj\t_\t_\n",
        "6\t.\t.\tPUNCT\t.\t_\t4\tpunct\t_\t_\n\n",
        "# newdoc id = invented-doc-2\n# sent_id = authored2\n# text = She thinks Jo left.\n",
        "1\tShe\tshe\tPRON\tPRP\tCase=Nom|Number=Sing|Person=3|PronType=Prs\t2\tnsubj\t_\t_\n",
        "2\tthinks\tthink\tVERB\tVBZ\tVerbForm=Fin\t0\troot\t_\t_\n",
        "3\tJo\tJo\tPROPN\tNNP\tNumber=Sing\t4\tnsubj\t_\t_\n",
        "4\tleft\tleave\tVERB\tVBD\tVerbForm=Fin\t2\tccomp\t_\t_\n",
        "5\t.\t.\tPUNCT\t.\t_\t2\tpunct\t_\t_\n"
    );
    #[test]fn learns_syntax_not_role_or_scope_truth(){
        let c=parse(RAW).unwrap();assert_eq!(c.counts.sentences,2);assert_eq!(c.counts.documents,2);
        let m=learn(&c);
        let pron=m.patterns.iter().find(|r|r.pattern.family=="pronoun_morphology").unwrap();
        assert_eq!(pron.support.occurrences,2);assert_eq!(pron.support.document_ids.len(),2);
        let neg=m.patterns.iter().find(|r|r.pattern.family=="negative_attachment_candidate").unwrap();
        assert_eq!(neg.pattern.attachment.as_ref().unwrap().relation,"advmod");
        let comp=m.patterns.iter().find(|r|r.pattern.family=="complement_or_subordinate_shape").unwrap();
        assert_eq!(comp.pattern.attachment.as_ref().unwrap().relation,"ccomp");
        assert!(m.patterns.iter().any(|r|r.pattern.family=="argument_shape"&&r.pattern.children.iter().any(|s|s.relation=="nsubj")));
        assert!(!m.patterns.iter().flat_map(|r|r.pattern.children.iter()).any(|s|matches!(s.relation.as_str(),"agent"|"theme")));
        assert!(m.patterns.iter().filter(|r|r.pattern.family=="name_shape").all(|r|r.pattern.surface.is_none()&&r.pattern.lemma.is_none()));
    }
    #[test]fn deterministic_serialization_and_source_evidence(){
        let m=learn(&parse(RAW).unwrap());let a=serde_json::to_vec(&m).unwrap();
        let b=serde_json::to_vec(&learn(&parse(RAW).unwrap())).unwrap();assert_eq!(a,b);
        let copy:Memory=serde_json::from_slice(&a).unwrap();assert_eq!(m,copy);
        assert!(copy.patterns.iter().all(|r|r.support.sentence_ids.iter().all(|h|h.len()==64)));
    }
    #[test]fn rejects_bad_tree(){assert!(parse(&RAW.replace("4\tnsubj","1\tnsubj")).is_err())}
}
