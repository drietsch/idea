//! Command-line and local JSON-lines interfaces for the reusable IDEA engine.
use research_engine::idea::{Res, Store};
#[path = "../idea/web.rs"]
mod web;
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
};
fn read<T: serde::de::DeserializeOwned>(p: &str) -> Res<T> {
    Ok(serde_json::from_slice(&fs::read(p)?)?)
}
const USAGE: &str = "idea DB init|import COORD_MEMORY GRAPH_MEMORY|observe ID WORLD_JSON|ask ID QUESTION|inspect|explain KEY|start ID CONNECTOR POOL_JSON|invent ID CONNECTOR ATTR1 ATTR2|next ID|feedback ID EXPERIMENT true/false|activate ID|scope-invent ID CONNECTOR|scope-next ID|scope-feedback ID EXPERIMENT true/false|scope-activate ID|concept-start ID LABEL WORLD|concept-next ID|concept-passive ID|concept-feedback ID WORLD ENTITY true/false|concept-activate ID|concept-member WORLD ENTITY LABEL|concept-relation CHILD PARENT|wordnet-register DIR|wordnet-preteach DIR|define WORD|wordnet-candidates DIR LEFT RIGHT|read CONTEXT QUESTION|reading-train JSONL SOURCE|reading-batch JSONL|chart-register DIR|chart-parse SENTENCE|chart-compare PREMISE HYPOTHESIS|document-observe ID SENTENCES_JSON|document-query ID QUESTION|discourse-observe ID SENTENCES_JSON|discourse-view ID|discourse-query ID QUERY_JSON|syntax-register ARTIFACT LICENSE|syntax-summary|syntax-probe SENTENCE|a6-eval INPUT_JSONL|web [PORT]|serve";
fn dispatch(store: &mut Store, request: &Value) -> Res<Value> {
    let get = |key: &str| -> Res<&str> {
        request[key]
            .as_str()
            .ok_or_else(|| format!("missing or non-string {key}").into())
    };
    Ok(match get("op")? {
        "inspect" => store.inspect(),
        "overview" => store.workspace_view()?,
        "world" => store.observation_view(get("id")?)?,
        "explain" => store.explain(get("key")?)?,
        "observe" => store.observe_json(get("id")?, request["world"].clone())?,
        "ask" => store.ask(get("world")?, get("question")?)?,
        "start" => store.start_json(get("id")?, get("connector")?, request["pool"].clone())?,
        "invent" => store.invent(
            get("id")?,
            get("connector")?,
            get("attribute1")?,
            get("attribute2")?,
        )?,
        "next" => store.next(get("id")?)?,
        "feedback" => store.feedback(
            get("id")?,
            get("experiment")?,
            request["answer"]
                .as_bool()
                .ok_or("answer must be boolean")?,
        )?,
        "activate" => store.activate(get("id")?)?,
        "scope-invent" => store.scope_invent(get("id")?, get("connector")?)?,
        "scope-next" => store.scope_next(get("id")?)?,
        "scope-feedback" => store.scope_feedback(
            get("id")?,
            get("experiment")?,
            request["answer"]
                .as_bool()
                .ok_or("answer must be boolean")?,
        )?,
        "scope-activate" => store.scope_activate(get("id")?)?,
        "concept-start" => store.concept_start(get("id")?, get("label")?, get("world")?)?,
        "concept-next" => store.concept_next(get("id")?, true)?,
        "concept-passive" => store.concept_next(get("id")?, false)?,
        "concept-feedback" => store.concept_feedback(
            get("id")?,
            get("world")?,
            get("entity")?,
            request["answer"]
                .as_bool()
                .ok_or("answer must be boolean")?,
            request["active"].as_bool().unwrap_or(true),
        )?,
        "concept-activate" => store.concept_activate(get("id")?)?,
        "concept-member" => store.concept_member(get("world")?, get("entity")?, get("label")?)?,
        "concept-relation" => store.concept_relation(get("child")?, get("parent")?)?,
        "wordnet-register" => store.wordnet_register(Path::new(get("dir")?))?,
        "define" => store.define(get("word")?)?,
        "read" => store.read_question(get("context")?, get("question")?)?,
        "discourse-observe" => store.discourse_observe(get("id")?,serde_json::from_value(request["sentences"].clone())?)?,
        "discourse-view" => store.discourse_view(get("id")?)?,
        "discourse-query" => store.discourse_query(get("id")?,request["query"].clone())?,
        "syntax-summary" => store.syntax_summary()?,
        "syntax-probe" => store.syntax_probe(get("sentence")?)?,
        "chart-parse" => store.chart_parse(get("sentence")?)?,
        "chart-compare" => store.chart_compare(get("premise")?,get("hypothesis")?)?,
        "document-observe" => store.document_observe(get("id")?,serde_json::from_value(request["sentences"].clone())?)?,
        "document-query" => store.document_query(get("id")?,get("question")?)?,
        "wordnet-candidates" => {
            store.wordnet_candidates(Path::new(get("dir")?), get("left")?, get("right")?)?
        }
        _ => return Err("unknown request operation".into()),
    })
}
/// Single-client local protocol. Each response is returned only after the
/// graph has closed successfully, and errors do not terminate the process.
/// No network listener, autonomous external access or generated execution.
fn serve(path: &Path) -> Res<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        let result = (|| -> Res<Value> {
            if line.len() > 4 * 1024 * 1024 {
                return Err("request exceeds 4 MiB".into());
            }
            let request: Value = serde_json::from_str(&line)?;
            let mut store = Store::open(path)?;
            let result = dispatch(&mut store, &request);
            store.close()?;
            result
        })();
        let reply = match result {
            Ok(v) => json!({"ok":true,"result":v}),
            Err(e) => json!({"ok":false,"error":e.to_string()}),
        };
        writeln!(stdout, "{}", serde_json::to_string(&reply)?)?;
        stdout.flush()?;
    }
    Ok(())
}
fn main() -> Res<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let get = |i: usize| -> Res<&str> {
        args.get(i)
            .map(String::as_str)
            .ok_or_else(|| format!("missing argument {i}").into())
    };
    if args.is_empty() || args[0] == "--help" {
        println!("{USAGE}");
        return Ok(());
    }
    let path = PathBuf::from(get(0)?);
    let cmd = get(1)?;
    if cmd == "web" {
        return web::serve_web(
            &path,
            args.get(2).map(|p| p.parse()).transpose()?.unwrap_or(8765),
        );
    }
    if cmd == "serve" {
        return serve(&path);
    }
    let mut store = Store::open(&path)?;
    if cmd=="reading-batch" {
        store.reading_batch(io::BufReader::new(fs::File::open(get(2)?)?),io::stdout().lock())?;
        return store.close()
    }
    if cmd=="a6-eval" {
        // Test harness, actual integrated Store APIs. This entry point receives
        // only input rows, never gold worlds or labels. Use an isolated copy.
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct InputRow {id:String,premise:Vec<String>,hypothesis:String}
        let input=io::BufReader::new(fs::File::open(get(2)?)?);
        let mut writer=io::stdout().lock();
        let mut ids=std::collections::BTreeSet::new();
        for line in input.lines(){
            let row:InputRow=serde_json::from_str(&line?)?;
            if !ids.insert(row.id.clone()){return Err("duplicate evaluation row".into())}
            let observation=store.document_observe(&row.id,row.premise)?;
            let result=store.document_query(&row.id,&row.hypothesis)?;
            let complete=observation["abstained"].as_u64()==Some(0);
            let strict=complete && observation["lexical_prior_unresolved"]!=true && result["lexical_prior_unresolved"]!=true;
            let label=if !strict{"abstain"}else{match result["status"].as_str(){
              Some("supported_by_passage")=>"entails",
              Some("contradicted_by_passage")=>"contradicts",
              Some("missing_evidence")=>"unknown",
              Some("ambiguous_reference")=>"ambiguous",
              _=>"abstain"
            }};
            let mut prediction=json!({"id":row.id,"label":label,"observation":observation,"result":result});
            if complete && prediction["observation"].get("worlds").is_some_and(|v|v.is_array()){prediction["worlds"]=prediction["observation"]["worlds"].clone();}
            writeln!(writer,"{}",serde_json::to_string(&prediction)?)?;
        }
        writer.flush()?;
        return store.close()
    }
    let out = match cmd {
        "reading-train" => store.reading_train(io::BufReader::new(fs::File::open(get(2)?)?),get(3)?)?,
        "read" => store.read_question(get(2)?,get(3)?)?,
        "discourse-observe" => store.discourse_observe(get(2)?,read(get(3)?)?)?,
        "discourse-view" => store.discourse_view(get(2)?)?,
        "discourse-query" => store.discourse_query(get(2)?,read(get(3)?)?)?,
        "syntax-register" => store.syntax_register(Path::new(get(2)?),Path::new(get(3)?))?,
        "syntax-summary" => store.syntax_summary()?,
        "syntax-probe" => store.syntax_probe(get(2)?)?,
        "chart-register" => store.chart_register(Path::new(get(2)?))?,
        "chart-parse" => store.chart_parse(get(2)?)?,
        "chart-compare" => store.chart_compare(get(2)?,get(3)?)?,
        "document-observe" => store.document_observe(get(2)?,read(get(3)?)?)?,
        "document-query" => store.document_query(get(2)?,get(3)?)?,
        "init" | "inspect" => store.inspect(),
        "overview" => store.workspace_view()?,
        "world" => store.observation_view(get(2)?)?,
        "import" => store.import(Path::new(get(2)?), Path::new(get(3)?))?,
        "observe" => store.observe_json(get(2)?, read(get(3)?)?)?,
        "explain" => store.explain(get(2)?)?,
        "ask" => store.ask(get(2)?, get(3)?)?,
        "start" => store.start_json(get(2)?, get(3)?, read(get(4)?)?)?,
        "invent" => store.invent(get(2)?, get(3)?, get(4)?, get(5)?)?,
        "next" => store.next(get(2)?)?,
        "feedback" => store.feedback(get(2)?, get(3)?, get(4)?.parse()?)?,
        "activate" => store.activate(get(2)?)?,
        "scope-invent" => store.scope_invent(get(2)?, get(3)?)?,
        "scope-next" => store.scope_next(get(2)?)?,
        "scope-feedback" => store.scope_feedback(get(2)?, get(3)?, get(4)?.parse()?)?,
        "scope-activate" => store.scope_activate(get(2)?)?,
        "concept-start" => store.concept_start(get(2)?, get(3)?, get(4)?)?,
        "concept-next" => store.concept_next(get(2)?, true)?,
        "concept-passive" => store.concept_next(get(2)?, false)?,
        "concept-feedback" => {
            store.concept_feedback(get(2)?, get(3)?, get(4)?, get(5)?.parse()?, true)?
        }
        "concept-activate" => store.concept_activate(get(2)?)?,
        "concept-member" => store.concept_member(get(2)?, get(3)?, get(4)?)?,
        "concept-relation" => store.concept_relation(get(2)?, get(3)?)?,
        "wordnet-register" => store.wordnet_register(Path::new(get(2)?))?,
        "wordnet-preteach" => store.wordnet_preteach(Path::new(get(2)?))?,
        "define" => store.define(get(2)?)?,
        "wordnet-candidates" => store.wordnet_candidates(Path::new(get(2)?), get(3)?, get(4)?)?,
        _ => return Err(USAGE.into()),
    };
    store.close()?;
    println!("{}", serde_json::to_string_pretty(&out)?);
    Ok(())
}
