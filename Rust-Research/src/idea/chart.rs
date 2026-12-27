//! Phase33 learned chart as a read-only source prior, not an asserted world.
use super::{rec, Book, Res, Store};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, collections::{BTreeMap,BTreeSet,HashMap}, path::{Path, PathBuf}};
use grafeo::{GrafeoDB,Value as V};
use std::cell::{OnceCell,RefCell};

#[allow(dead_code)]
#[path="../bin/phase33_chart.rs"]
mod learned;
const KEY:&str="source:phase33-chart";
const GRAMMAR:&str="caaed78c3fb47171517e2b664bccfa2e5841a935efd2db95e07abb10da3336b5";
const CHART:&str="ab0461fd21e020abfc77989610932497360122b892c6d206704e90b8ad5be631";
const FILES:[(&str,&str);5]=[
 ("cogs-grammar.grafeo","9006e3b2fcbdf4b35005a5eed7be0301a45bdab52058f371258693ac1b4995f2"),
 ("constituent-chart.grafeo","a94a92d3980c55efc9b7f5c94f0150ed9c50a701999ca76d0a37c936cc6f451e"),
 ("digest.txt","e58ea79eb97bbc90cb705246b95c19db3c9964dbd73e108c076af5f3a3d1bc05"),
 ("chart-digest.txt","f9a5159feb568df1840736575ed515e1f8e30ddb3124ad0202be47c3609d10e1"),
 ("SLOG-LICENSE.txt","5dfa5d2bea441ee493a697e6bc4463d1c58a9b31945e5d9d6e7b44ce9a318aa5"),
];
fn verify_files(p:&Path,license:&Path)->Res<()> {
    for (name,expected) in FILES {
        let source=if name=="SLOG-LICENSE.txt" {license.to_owned()}else{p.join(name)};
        let got=format!("{:x}",Sha256::digest(fs::read(&source)?));
        if got!=expected {return Err(format!("Phase33 physical fingerprint mismatch: {name}").into())}
    }
    Ok(())
}
fn load_verified(p:&Path)->Res<learned::LearnedChart>{
    verify_files(p,&p.join("SLOG-LICENSE.txt"))?;
    let chart=learned::LearnedChart::load(p)?;
    let m=chart.metadata();
    if m["grammar_digest"]!=GRAMMAR||m["chart_digest"]!=CHART {
        return Err("Phase33 canonical memory mismatch".into());
    }
    Ok(chart)
}
#[derive(Debug,Serialize)]
struct Token<'a>{index:usize,surface:&'a str,start_byte:usize,end_byte:usize}
// The chart's lexical and construction evidence uses whitespace-separated words
// and isolated punctuation. Never erase unsupported input or invent token spans.
fn tokenize(s:&str)->Vec<Token<'_>>{
    let mut out=Vec::new(); let mut start=None;
    fn push<'a>(out:&mut Vec<Token<'a>>,s:&'a str,start:usize,end:usize) {
        out.push(Token{index:out.len(),surface:&s[start..end],start_byte:start,end_byte:end});
    }
    for (i,c) in s.char_indices(){
        if c.is_whitespace()||matches!(c,'.'|'?'|'!'|','|';'|':'|'('|')'|'['|']'|'"'|'“'|'”'|'…'){
            if let Some(b)=start.take(){push(&mut out,s,b,i)}
            if !c.is_whitespace(){push(&mut out,s,i,i+c.len_utf8())}
        }else if start.is_none(){start=Some(i)}
    }
    if let Some(b)=start{push(&mut out,s,b,s.len())}
    out
}
pub(super) fn token_spans(s:&str)->Value{json!(tokenize(s))}
fn chart_input(t:&[Token<'_>])->String{t.iter().map(|t|t.surface).collect::<Vec<_>>().join(" ")}
fn decorate(mut result:Value,s:&str,tokens:&[Token<'_>])->Value{
    result["input"]=json!(s);
    result["chart_input"]=json!(chart_input(tokens));
    result["token_spans"]=json!(tokens);
    let registered=result["reason"]!="learned_chart_not_registered";
    result["provenance"]=json!({"registered":registered,"source":KEY,"grammar_digest":GRAMMAR,"chart_digest":CHART,
       "method":if result.get("lexical_bridge").is_some(){"Phase33 learned chart + unresolved lexical hypotheses; strict learned role frames"}else{"Phase33 learned constituent chart; strict role frames; top-two bounded derivations"},
       "asserted_world_fact":false,"evidence_score_is_probability":false});
    result["note"]=json!("Bounded learned semantic candidate, not an assertion of truth or reference. Token indices refer to token_spans; questions and complement content are not asserted facts.");
    result
}
// Only corpus-backed lexical hypotheses; never pick a sense from a synset or
// copy WordNet verb frames. Existing Phase33 frame evidence is required.
fn regular_forms(w:&str)->BTreeSet<String>{
    let mut forms=BTreeSet::from([w.to_owned()]);
    for (old,new) in [("s",""),("es",""),("ies","y"),("ing",""),("ing","e"),("ed",""),("ed","e")]{
        if w.ends_with(old)&&w.len()>old.len()+1 {forms.insert(format!("{}{new}",&w[..w.len()-old.len()]));}
    }
    forms
}
type LexOptions=BTreeMap<(String,String),BTreeSet<String>>;
fn signatures(p:&Path)->Res<Vec<(u64,std::time::SystemTime)>> {
    FILES.iter().map(|(f,_)|{let m=fs::metadata(p.join(f))?;Ok((m.len(),m.modified()?))}).collect()
}
/// Verified once on cold activation. The chart and lexical structures are
/// immutable in-memory snapshots for this Store's lifetime.
pub(super) struct ChartCache{
    chart:learned::LearnedChart,
    files:Vec<(u64,std::time::SystemTime)>,
    lexical:OnceCell<Option<GrafeoDB>>,
    forms:RefCell<BTreeMap<String,LexOptions>>,
}
impl ChartCache{
    fn word_options(&self,db:&GrafeoDB,w:&str)->Res<LexOptions>{
        if let Some(v)=self.forms.borrow().get(w){return Ok(v.clone())}
        let session=db.session();
        let params=|w:&str|HashMap::from([("word".into(),V::from(w))]);
        let mut bases=regular_forms(w);
        for row in session.execute_with_params("MATCH (m:WN3Morph {word:$word}) RETURN m.base",params(w))?.into_rows(){
            bases.extend(serde_json::from_str::<Vec<String>>(row[0].as_str().ok_or("WordNet morph base")?)?);
        }
        let mut candidates=LexOptions::new();
        for lemma in &bases{
            for row in session.execute_with_params("MATCH (w:WN3Word {word:$word})-[:HAS_SENSE]->(n:WN3Sense) RETURN n.record",params(lemma))?.into_rows(){
                let r:Value=serde_json::from_str(row[0].as_str().ok_or("WordNet sense")?)?;
                let Some(sid)=r["sid"].as_str()else{continue};
                let cat=match r["pos"].as_str(){
                    Some("n")=>"N", Some("v") if self.chart.has_verb_frame(lemma)=>"V", _=>continue,
                };
                candidates.entry((cat.into(),lemma.clone())).or_default().insert(sid.to_string());
            }
        }
        self.forms.borrow_mut().insert(w.to_string(),candidates.clone());
        Ok(candidates)
    }
}
impl Store{
    fn with_lexical_bridge(&self,cache:&ChartCache,tokens:&[Token<'_>])->Res<Value>{
        let chart=&cache.chart;
        let input=chart_input(tokens);
        let mut base=chart.parse_json(&input);
        if base["status"]=="candidate"||base["reason"]=="tied_semantic_candidates"{
            return Ok(base);
        }
        if cache.lexical.get().is_none(){if let Some(db)=self.lexical_db()?{let _=cache.lexical.set(Some(db));}}
        let Some(db)=cache.lexical.get().and_then(Option::as_ref) else {return Ok(base)};
        let mut forms=BTreeMap::<usize,Vec<(String,String)>>::new();
        let mut evidence=vec![];
        for t in tokens {
            let w=t.surface.to_lowercase();
            if w.is_empty()||!w.chars().all(|c|c.is_alphabetic()||c=='-'||c=='\'')||chart.has_function(&w){continue}
            let known=chart.lexical_categories(&w);
            // Existing lexical entries remain untouched, and no new lemma
            // can contribute verb roles unless its frame already exists.
            if known.iter().any(|c|c=="N"||c=="P")&&known.iter().any(|c|c=="V"){continue;}
            let mut candidates=cache.word_options(db,&w)?;
            candidates.retain(|(cat,_),_|match cat.as_str(){
                "N"=>!known.iter().any(|c|c=="N"||c=="P"),
                "V"=>!known.iter().any(|c|c=="V"),_=>false,
            });
            // Explicit non-initial capitalization supplies a possible name,
            // not a resolved referent. Unknown initial words are not guessed.
            if t.index>0&&t.surface.chars().next().is_some_and(char::is_uppercase)&&known.is_empty()&&candidates.is_empty(){
                candidates.insert(("P".into(),t.surface.into()),BTreeSet::new());
            }
            if !candidates.is_empty(){
                forms.insert(t.index,candidates.keys().cloned().collect());
                evidence.push(json!({"token_index":t.index,"surface":t.surface,
                    "hypotheses":candidates.into_iter().map(|((cat,lemma),senses)|json!({
                        "category":cat,"lemma":lemma,"candidate_sense_ids":senses,
                        "source":if cat=="P"{"capitalization; unresolved proper name hypothesis"}else{"source:wordnet3.0-full"},
                        "learned_frame_required":cat=="V","sense_selected":false})).collect::<Vec<_>>()}));
            }
        }
        if !forms.is_empty(){
            let mut expanded=chart.parse_bridge_json(&input,&forms);
            expanded["lexical_bridge"]=json!({"strict_status":base["status"],"strict_reason":base["reason"],
                "strict_candidates":base["candidates"],"lexical_hypotheses":evidence,"asserted_world_fact":false,
                "note":"Only previously unsupported chart entries are proposed. Nominal senses are unresolved and verb roles require an already learned Phase33 frame."});
            base=expanded;
        }
        Ok(base)
    }

    fn chart_dir(&self)->PathBuf {
        let mut name=self.db_path.as_os_str().to_os_string();name.push(".phase33-chart");PathBuf::from(name)
    }
    fn chart_metadata(chart:&learned::LearnedChart)->Value{
        let mut m=chart.metadata();
        m["representation"]=json!("source-prior, not asserted world facts");
        m["source"]=json!("Phase33-preflight/memory-v2");
        m["corpus"]=json!("SLOG/COGS controlled language training; historical benchmark not independent");
        m["physical_sha256"]=json!(FILES.iter().copied().collect::<std::collections::BTreeMap<_,_>>());
        m
    }
    pub fn chart_register(&mut self, root:&Path)->Res<Value>{
        let p=if root.join("memory-v2").is_dir(){root.join("memory-v2")}else{root.to_owned()};
        let mut license=p.join("SLOG-LICENSE.txt");
        if !license.exists(){license=p.parent().ok_or("missing Phase33 license")?.join("SLOG-LICENSE.txt")}
        verify_files(&p,&license)?;
        let dest=self.chart_dir();
        if !dest.exists(){
            let tmp=dest.with_extension(format!("phase33-chart-build-{}",std::process::id()));
            fs::create_dir(&tmp)?;
            let build=(||->Res<()>{
                for (name,_) in FILES {
                    fs::copy(if name=="SLOG-LICENSE.txt"{license.clone()}else{p.join(name)},tmp.join(name))?;
                }
                load_verified(&tmp)?;
                fs::rename(&tmp,&dest)?;
                Ok(())
            })();
            if build.is_err(){let _=fs::remove_dir_all(&tmp);}
            build?;
        }
        let chart=load_verified(&dest)?;
        let m=Self::chart_metadata(&chart);
        let mut b=Book::new();
        b.insert(KEY.into(),rec("IdeaLearnedChartPrior",m.clone(),&[]));
        let n=self.append(b)?;
        Ok(json!({"inserted":n,"chart":m,"verified":true}))
    }
    fn active_chart(&self)->Res<Option<&ChartCache>> {
        let Some(record)=self.book.get(KEY)else{return Ok(None)};
        let p=self.chart_dir();
        if self.chart_cache.get().is_none(){
            let chart=load_verified(&p)?;
            if record.kind!="IdeaLearnedChartPrior"||record.value!=Self::chart_metadata(&chart) {
                return Err("committed Phase33 chart manifest mismatch".into());
            }
            let _=self.chart_cache.set(ChartCache{chart,files:signatures(&p)?,lexical:OnceCell::new(),forms:RefCell::new(BTreeMap::new())});
        }
        let cache=self.chart_cache.get().ok_or("chart cache not initialized")?;
        // Fast integrity tripwire between full cold verification passes. File
        // changes (including the tamper regression) fail closed.
        if cache.files!=signatures(&p)?{return Err("Phase33 snapshot files changed during open Store".into())}
        Ok(Some(cache))
    }
    /// A15 purpose-specific read of the same physically verified Phase33
    /// grammar used to produce chart_parse. Historical parser JSON untouched.
    pub(super) fn chart_relative_scope_evidence(&self,sentence:&str)->Res<Value>{
        let ts=tokenize(sentence);let input=chart_input(&ts);
        let Some(cache)=self.active_chart()?else{return Ok(json!({"registered":false,"chart_input":input}))};
        let mut v=cache.chart.relative_scope_evidence(&input);
        v["registered"]=json!(true);v["source"]=json!(KEY);v["grammar_digest"]=json!(GRAMMAR);
        v["chart_digest"]=json!(CHART);v["chart_input"]=json!(input);
        Ok(v)
    }
    pub fn chart_parse(&self,sentence:&str)->Res<Value>{
        let tokens=tokenize(sentence);
        let result=match self.active_chart()? {
            Some(chart)=>self.with_lexical_bridge(chart,&tokens)?,
            None=>json!({"status":"abstain","reason":"learned_chart_not_registered","candidates":[]})
        };
        Ok(decorate(result,sentence,&tokens))
    }
    /// Separate A16 provisional parser; never writes/merges a Store or learned
    /// chart, and does not consult the unresolved WordNet morphology bridge.
    pub(super) fn chart_parse_provisional_frame(&self,sentence:&str,surface:&str,activation:&str)->Res<Value>{
        let tokens=tokenize(sentence);
        let result=match self.active_chart()?{
            Some(cache)=>cache.chart.parse_provisional_frame_json(&chart_input(&tokens),surface)?,
            None=>json!({"status":"abstain","reason":"learned_chart_not_registered","candidates":[]})
        };
        let mut v=decorate(result,sentence,&tokens);
        v["provenance"]["method"]=json!("Phase33 verified learned constructions plus isolated A16 authored-simulator provisional exact frame; strict role geometry; top-two bounded derivations");
        v["provenance"]["provisional_frame_activation_sha256"]=json!(activation);
        v["provenance"]["world_commitment"]=json!(false);
        Ok(v)
    }
    pub(super) fn chart_parse_with_forms(&self,sentence:&str,forms:&BTreeMap<usize,Vec<(String,String)>>)->Res<Value>{
        let tokens=tokenize(sentence);
        if forms.keys().any(|i|*i>=tokens.len()){return Err("lexical hypothesis token outside chart input".into())}
        let result=match self.active_chart()?{
            Some(cache)=>cache.chart.parse_bridge_json(&chart_input(&tokens),forms),
            None=>json!({"status":"abstain","reason":"learned_chart_not_registered","candidates":[]})
        };
        Ok(decorate(result,sentence,&tokens))
    }
    pub fn chart_compare(&self,premise:&str,hypothesis:&str)->Res<Value>{
        let p=tokenize(premise);let h=tokenize(hypothesis);
        let (mut out,first,second)=match self.active_chart()?{
            Some(chart)=>{
                let a=self.with_lexical_bridge(chart,&p)?;let b=self.with_lexical_bridge(chart,&h)?;
                (if a["lexical_bridge"].is_object()||b["lexical_bridge"].is_object(){json!({"formal_candidate_entailment":"abstain_unresolved_lexical_prior"})}else{learned::LearnedChart::compare_candidates(&a,&b)},a,b)
            },
            None=>(json!({"formal_candidate_entailment":"abstain_learned_chart_not_registered"}),
                json!({"status":"abstain","reason":"learned_chart_not_registered"}),
                json!({"status":"abstain","reason":"learned_chart_not_registered"}))
        };
        out["premise"]=json!(premise);out["hypothesis"]=json!(hypothesis);
        out["premise_parse"]=decorate(first,premise,&p);out["hypothesis_parse"]=decorate(second,hypothesis,&h);
        out["note"]=json!("Only positive extensional event-graph candidates are compared. No world fact or unrestricted English truth is asserted.");
        Ok(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn token_spans_are_lossless_for_nonspace(){
        let text="  Alice helped a dog.  Who helped Chloé? ";
        let t=tokenize(text);
        assert_eq!(chart_input(&t),"Alice helped a dog . Who helped Chloé ?");
        for (i,k) in t.iter().enumerate(){assert_eq!(k.index,i);assert_eq!(&text[k.start_byte..k.end_byte],k.surface)}
    }
    #[test]fn lexical_bridge_uses_registered_prior(){
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let v5=root.join("Idea-app/v5");
        if !v5.join("idea.wordnet.grafeo").exists()||!root.join("Phase33-preflight/memory-v2").exists(){
            eprintln!("Verified WordNet/Phase33 workspace absent; bridge integration fixture not run");return;
        }
        let tmp=std::env::temp_dir().join(format!("idea-chart-bridge-test-{}",std::process::id()));
        fs::create_dir_all(&tmp).unwrap();
        for f in ["idea.grafeo","idea.wordnet.grafeo","idea.wordnet.LICENSE.txt"]{fs::copy(v5.join(f),tmp.join(f)).unwrap();}
        let mut store=Store::open(&tmp.join("idea.grafeo")).unwrap();
        store.chart_register(&root.join("Phase33-preflight")).unwrap();
        let r=store.chart_parse("A parrot helped a rabbit.").unwrap();
        assert_eq!(r["status"],"candidate","{r}");
        let e=&r["lexical_bridge"]["lexical_hypotheses"];
        assert!(e.is_array(),"{r}");
        assert!(e.as_array().unwrap().iter().any(|entry|entry["surface"]=="parrot"),"{r}");
        assert!(r["meaning_graph"].as_array().unwrap().iter().any(|a|a["p"]=="help"&&a["suffix"]==". agent"),"{r}");
        let unknown=store.chart_parse("A parrot zargled a rabbit.").unwrap();
        assert_eq!(unknown["status"],"abstain","{unknown}");
        let prior=store.chart_parse("A crane helped a rabbit.").unwrap();
        let hypotheses=prior["lexical_bridge"]["lexical_hypotheses"].as_array().unwrap();
        assert!(hypotheses.iter().flat_map(|x|x["hypotheses"].as_array().unwrap()).any(|x|x["lemma"]=="crane"&&x["candidate_sense_ids"].as_array().is_some_and(|ids|ids.len()>1)&&x["sense_selected"]==false),"{prior}");
        store.close().unwrap();fs::remove_dir_all(tmp).unwrap();
    }
    #[test]fn verified_memory_adapter_regression(){
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../Phase33-preflight");
        // Repository-only source distributions do not include the verified data.
        if !root.join("memory-v2").is_dir(){eprintln!("Phase33 data absent; integration regression not run");return}
        let tmp=std::env::temp_dir().join(format!("idea-chart-test-{}",std::process::id()));
        fs::create_dir_all(&tmp).unwrap();let path=tmp.join("idea.grafeo");
        let mut store=Store::open(&path).unwrap();
        assert_eq!(store.chart_parse("Alice helped a dog.") .unwrap()["status"],"abstain");
        assert_eq!(store.chart_register(&root).unwrap()["inserted"],1);
        assert_eq!(store.chart_register(&root).unwrap()["inserted"],0);
        let n=store.book.len();
        let r=store.chart_parse("A boy beside a chair helped a dog.").unwrap();
        assert_eq!(r["status"],"candidate");assert_eq!(r["root"]["Var"],5);
        assert_eq!(r["meaning_graph"].as_array().unwrap().len(),6);
        let c=store.chart_compare("A boy helped a dog.","A dog was helped by a boy.").unwrap();
        assert_eq!(c["formal_candidate_entailment"],"yes");
        assert_eq!(store.chart_compare("A boy helped a dog.","The dog was helped by a boy.").unwrap()["formal_candidate_entailment"],"abstain_definite_reference");
        assert_eq!(r["provenance"]["asserted_world_fact"],false);
        assert_eq!(store.chart_parse("Zzz unknown ???").unwrap()["status"],"abstain");
        assert_eq!(store.book.len(),n);
        store.close().unwrap();
        let store=Store::open(&path).unwrap();
        assert_eq!(store.chart_parse("A boy beside a chair helped a dog.").unwrap(),r);
        fs::write(store.chart_dir().join("digest.txt"),"wrong").unwrap();
        assert!(store.chart_parse("A boy beside a chair helped a dog.").is_err());
        store.close().unwrap();fs::remove_dir_all(tmp).unwrap();
    }
}
