//! Bounded document semantics. Parsed passage claims are not world facts.
//! Each graph has sentence-local witnesses; no cross-clause coreference,
//! closed-world negation, lexical sense guessing, or complement flattening.
use super::{Book, Res, Store, rec, valid_id};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
enum Arg { Var(usize), Name(String) }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
struct Atom { def: bool, p: String, suffix: String, args: Vec<Arg> }
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all="snake_case")]
enum Polarity { Positive, Negative }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct EventHead {
    root: Arg,
    predicate: String,
    roles: BTreeMap<String, Arg>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Event {
    root: Arg,
    heads: Vec<EventHead>,
    atoms: Vec<Atom>,
    polarity: Polarity,
    #[serde(default)]
    lexical_prior_unresolved: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Sentence {
    index: usize,
    text: String,
    event: Option<Event>,
    reason: Option<String>,
    #[serde(default)]
    lexical_prior_unresolved: bool,
}

fn surface_scope_guard(text: &str, polarity: Polarity) -> bool {
    let words: Vec<_> = text.to_lowercase().split(|c: char| !c.is_alphabetic() && c != '\'' && c != '’')
        .filter(|s| !s.is_empty()).map(str::to_owned).collect();
    !words.iter().any(|w| matches!(w.as_str(), "if" | "unless" | "every" | "all" | "each" | "none" | "either" | "neither" | "or" | "any" | "might" | "may" | "could" | "would" | "should" | "must" | "can" | "cannot" | "possible" | "allegedly" | "probably" | "perhaps") ||
        (polarity == Polarity::Positive && (matches!(w.as_str(), "not" | "never" | "no") || w.ends_with("n't") || w.ends_with("n’t"))))
}

fn project(text: &str, chart: &Value, query: bool) -> Result<Event, String> {
    if chart["status"] != "candidate" {return Err("chart_abstained".into())}
    let polarity = match chart.get("polarity").and_then(Value::as_str) {
        None | Some("positive") => Polarity::Positive,
        Some("negative") if chart["negation_scope"] == "negated_existential" => Polarity::Negative,
        _ => return Err("unsupported_polarity".into()),
    };
    if !surface_scope_guard(text, polarity) {return Err("unsupported_scope".into())}
    let root: Arg = serde_json::from_value(chart["root"].clone()).map_err(|_| "invalid_root")?;
    if !matches!(root, Arg::Var(_)) {return Err("not_an_event".into())}
    let mut atoms: Vec<Atom> = serde_json::from_value(chart["meaning_graph"].clone()).map_err(|_| "invalid_graph")?;
    if atoms.is_empty() || atoms.len() > 64 {return Err("empty_or_oversized_graph".into())}
    atoms.sort(); atoms.dedup();
    let mut heads: BTreeMap<Arg, EventHead> = BTreeMap::new();
    // Collect all event heads first. Relative-clause links are checked below
    // against this typed inventory; a ccomp/xcomp graph is never extensional.
    for a in &atoms {
        if matches!(a.suffix.as_str(), ". agent" | ". theme" | ". recipient") {
            if a.args.len() != 2 || !matches!(a.args[0], Arg::Var(_)) || a.args[0] == a.args[1] {return Err("malformed_event".into())}
            let head=heads.entry(a.args[0].clone()).or_insert_with(||EventHead{root:a.args[0].clone(),predicate:a.p.clone(),roles:BTreeMap::new()});
            if head.predicate!=a.p {return Err("mixed_predicates".into())}
            if head.roles.insert(a.suffix[2..].to_owned(),a.args[1].clone()).is_some() {return Err("ambiguous_role".into())}
        }
    }
    if !heads.contains_key(&root) {return Err("not_an_event".into())}
    if polarity==Polarity::Negative && heads.len()!=1 {return Err("unsupported_negative_scope".into())}
    let mut entities = BTreeSet::new();
    let mut relatives = Vec::new();
    let mut gaps = 0;
    for a in &atoms {
        if a.def {return Err("unresolved_definite_reference".into())}
        if a.p.is_empty() || a.args.is_empty() || a.args.iter().any(|x| matches!(x,Arg::Name(s) if s.is_empty() || s == "__EXTERNAL_GAP__")) {return Err("invalid_atom".into())}
        if a.args.iter().any(|x| matches!(x,Arg::Name(s) if s == "?")) {
            gaps += 1;
            if !query || polarity == Polarity::Negative {return Err("unsupported_open_proposition".into())}
        }
        match a.suffix.as_str() {
            ". agent" | ". theme" | ". recipient" => {
                if heads.contains_key(&a.args[1]) {return Err("event_as_participant".into())}
                entities.insert(a.args[1].clone());
            }
            "" if a.args.len() == 1 && !heads.contains_key(&a.args[0]) && !matches!(&a.args[0], Arg::Name(s) if s == "?") => {entities.insert(a.args[0].clone());}
            // Explicit entity-to-entity prepositional relations.
            s if s.starts_with(". nmod . ") && a.args.len() == 2 && a.args.iter().all(|x| !heads.contains_key(x) && !matches!(x,Arg::Name(s) if s == "?")) => {
                entities.extend(a.args.iter().cloned());
            }
            // Relative clauses in Phase33 use a typed entity→event link.
            // The target event must really contain the modified entity as a
            // participant, and its anchor is not the matrix event.
            ". nmod" if a.args.len()==2 && !heads.contains_key(&a.args[0]) && a.args[1]!=root && !matches!(&a.args[0],Arg::Name(s) if s=="?") => {
                let Some(h)=heads.get(&a.args[1]) else {return Err("unknown_relative_event".into())};
                if !h.roles.values().any(|x| x==&a.args[0]) || !atoms.iter().any(|noun|noun.suffix.is_empty() && noun.p==a.p && noun.args.as_slice()==std::slice::from_ref(&a.args[0])) {return Err("unresolved_relative_anchor".into())}
                entities.insert(a.args[0].clone());
                relatives.push((a.args[0].clone(),a.args[1].clone()));
            }
            _ => return Err("unsupported_or_nonextensional_relation".into()),
        }
    }
    if gaps > 1 {return Err("multiple_query_positions".into())}
    if query && text.trim_end().ends_with('?') && gaps == 0 {return Err("unsupported_question_structure".into())}
    // Every non-root event requires exactly one relative-clause anchor, and
    // every node must be reachable from the matrix event. This excludes
    // detached events and accidental cross-clause/unknown-scope flattening.
    for id in heads.keys().filter(|x| **x!=root) {
        if relatives.iter().filter(|(_,r)| r==id).count()!=1 {return Err("unanchored_or_ambiguous_relative_event".into())}
    }
    let mut seen=BTreeSet::from([root.clone()]);
    for _ in 0..atoms.len() {
        let before=seen.len();
        for a in &atoms {if a.args.iter().any(|x|seen.contains(x)){seen.extend(a.args.iter().cloned());}}
        if before==seen.len() {break}
    }
    if !heads.keys().chain(entities.iter()).all(|x|seen.contains(x)) {return Err("disconnected_graph".into())}
    // Every anonymous entity must be independently described. The only
    // exception is the single explicit WH-variable. Named terms are kept
    // as literal constants, never coreferenced with descriptions.
    for x in &entities {
        if matches!(x,Arg::Var(_)) && !atoms.iter().any(|a| a.suffix.is_empty() && a.args.as_slice() == std::slice::from_ref(x)) {
            return Err("untyped_entity".into());
        }
    }
    Ok(Event {root,heads:heads.into_values().collect(),atoms,polarity,lexical_prior_unresolved:chart["lexical_bridge"].is_object()})
}

// A homomorphism from a positive existential query into the document graph
// is a sound weakening: same predicate/role/identity, only constraints may
// be dropped. Never combine witnesses from different sentences. A bounded
// search returns None (abstain), not a misleading negative, on exhaustion.
fn is_variable(x: &Arg) -> bool {matches!(x,Arg::Var(_)) || matches!(x,Arg::Name(s) if s == "?")}
fn bind(q: &Arg, p: &Arg, mapping: &mut BTreeMap<Arg,Arg>) -> bool {
    if !is_variable(q) {return q == p}
    if let Some(old) = mapping.get(q) {return old == p}
    mapping.insert(q.clone(),p.clone()); true
}
fn mappings(pattern: &Event, premise: &Event) -> Option<Vec<BTreeMap<Arg,Arg>>> {
    // Root is merely a syntactic matrix anchor, not part of the positive
    // extensional logical formula. A single event query may map to a
    // directly asserted relative-clause event.
    let mut pending = vec![BTreeMap::new()];
    let mut budget = 8192usize;
    for q in &pattern.atoms {
        let mut next = BTreeSet::new();
        for p in &premise.atoms {
            if q.p != p.p || q.suffix != p.suffix || q.args.len() != p.args.len() {continue}
            for m in &pending {
                if budget==0 {return None}; budget-=1;
                let mut m = m.clone();
                if q.args.iter().zip(&p.args).all(|(q,p)| bind(q,p,&mut m)) {next.insert(m);}
            }
        }
        pending = next.into_iter().collect();
        if pending.is_empty() {break}
    }
    Some(pending)
}
fn description(e: &Event, arg: &Arg) -> String {
    match arg {Arg::Name(n) => n.clone(), Arg::Var(_) => e.atoms.iter().filter(|a| a.suffix.is_empty() && a.args.as_slice() == std::slice::from_ref(arg)).map(|a|a.p.clone()).collect::<Vec<_>>().join(" & ")}
}
// A normalized view is deliberately lossy and offered only when all witness
// descriptions are exact single concepts/names, without collisions. The
// typed graph remains the authority for identity, scope and inference.
fn worlds(e:&Event)->Option<Vec<Value>> {
    if e.polarity!=Polarity::Positive {return None}
    let mut identities=BTreeMap::<String,Arg>::new();
    let mut out=Vec::new();
    for h in &e.heads {
        let mut row=vec![json!([]),json!(h.predicate)];
        for role in ["agent","theme","recipient"] {
            let Some(x)=h.roles.get(role) else {row.push(Value::Null);continue};
            if matches!(x,Arg::Name(s) if s=="?") {return None}
            if matches!(x,Arg::Var(_)) && e.atoms.iter().filter(|a|a.suffix.is_empty() && a.args.as_slice()==std::slice::from_ref(x)).count()!=1 {return None}
            let d=description(e,x);
            if d.is_empty() || identities.get(&d).is_some_and(|old|old!=x) {return None}
            identities.insert(d.clone(),x.clone());
            let canonical=match x {Arg::Var(_)=>format!("{} {d}",if d.starts_with(['a','e','i','o','u']){"an"}else{"a"}),Arg::Name(_)=>d};
            row.push(json!(canonical));
        }
        out.push(json!(row));
    }
    Some(out)
}

fn evaluate(doc: &str, question: &str, query: &Event, sentences: &[Sentence]) -> Value {
    let gap = Arg::Name("?".into());
    let wh = query.atoms.iter().any(|a| a.args.contains(&gap));
    let mut support = Vec::new();
    let mut contradiction = Vec::new();
    let mut witnesses: BTreeMap<(usize,Arg), String> = BTreeMap::new();
    let mut conditional=query.lexical_prior_unresolved;
    let document_unresolved=sentences.iter().any(|s|s.lexical_prior_unresolved);
    for s in sentences {
        let Some(p) = &s.event else {continue};
        // Negative existential information runs in reverse implication:
        // not exists P contradicts exists (P and Q), not vice versa.
        if wh && p.polarity == Polarity::Negative {continue}
        let reverse = (query.polarity, p.polarity) == (Polarity::Negative,Polarity::Negative) || (query.polarity,p.polarity)==(Polarity::Positive,Polarity::Negative);
        let ms = if reverse {mappings(p,query)} else {mappings(query,p)};
        let Some(ms) = ms else {return json!({"status":"abstain","reason":"matching_budget","document":doc,"question":question})};
        if ms.is_empty() {continue}
        conditional|=p.lexical_prior_unresolved;
        let evidence = json!({"sentence_index":s.index,"sentence":s.text,"evidence_status":"passage_claim_only","polarity":p.polarity,"lexical_prior_unresolved":p.lexical_prior_unresolved,"conditional_on_lexical_hypotheses":p.lexical_prior_unresolved||query.lexical_prior_unresolved});
        if query.polarity == p.polarity {
            support.push(evidence);
            if wh {for m in ms {if let Some(a) = m.get(&gap) {witnesses.insert((s.index,a.clone()), description(p,a));}}}
        } else {contradiction.push(evidence);}
    }
    let bindings: Vec<_> = witnesses.iter().map(|((i,arg),d)|json!({"sentence_index":i,"local_entity":arg,"description":d})).collect();
    let status = if !support.is_empty() && !contradiction.is_empty() {"conflicting_passage_claims"}
        else if !contradiction.is_empty() {"contradicted_by_passage"}
        else if support.is_empty() {"missing_evidence"}
        else if wh && bindings.len()!=1 {"ambiguous_reference"}
        else {"supported_by_passage"};
    let candidate_answer = if wh && status=="supported_by_passage" {bindings[0]["description"].clone()} else {Value::Null};
    let status=if conditional {match status {"supported_by_passage"=>"candidate_support_unresolved_lexicon","contradicted_by_passage"=>"candidate_contradiction_unresolved_lexicon",_=>status}}else{status};
    json!({"status":status,"document":doc,"question":question,"answer":if conditional{Value::Null}else{candidate_answer.clone()},"proposed_answer":if conditional{candidate_answer}else{Value::Null},"bindings":bindings,"support":support,"contradiction":contradiction,"evidence_status":"passage_claim_only","lexical_prior_unresolved":query.lexical_prior_unresolved||document_unresolved,"query_lexical_prior_unresolved":query.lexical_prior_unresolved,"document_lexical_prior_unresolved":document_unresolved,"conditional_on_lexical_hypotheses":conditional,"reason":if conditional{Some("unresolved_lexical_hypotheses")}else{None},"note":"Existential candidate matching only; no claim of external truth or cross-sentence coreference."})
}

impl Store {
    pub fn document_observe(&mut self, id:&str, sentences:Vec<String>) -> Res<Value> {
        valid_id(id)?;
        if sentences.is_empty() || sentences.len() > 256 || sentences.iter().any(|s|s.is_empty() || s.len()>8192) {return Err("document outside supported size".into())}
        let key = format!("document:{id}");
        let mut b = Book::new();
        b.insert(key.clone(),rec("IdeaDocument",json!({"id":id,"sentences":sentences,"claim_policy":"passage_claim_only"}),&[]));
        let mut accepted=0;
        let mut conditional_sentences=0;
        let mut lexical_prior_unresolved=false;
        let mut rejected=Vec::new();
        let mut worlds_by_sentence=Vec::new();
        let mut all_worlds=Vec::new();
        let mut complete_worlds=true;
        let mut passage_descriptions=BTreeSet::<String>::new();
        for (index,text) in sentences.iter().enumerate() {
            let chart=self.chart_parse(text)?;
            let (event,reason)=match project(text,&chart,false) {Ok(e)=>(Some(e),None),Err(r)=>{rejected.push(json!({"sentence_index":index,"reason":r}));(None,Some(r))}};
            let unresolved=chart["lexical_bridge"].is_object();
            lexical_prior_unresolved|=unresolved;
            if unresolved && event.is_some(){conditional_sentences+=1;}
            let sentence=Sentence{index,text:text.clone(),event,reason,lexical_prior_unresolved:unresolved};
            let proposed=sentence.event.as_ref().and_then(worlds);
            let normalized=if unresolved{None}else{proposed.clone()};
            if let Some(rows)=&normalized {
                let anonymous:BTreeSet<_>=rows.iter().filter_map(Value::as_array).flat_map(|r|r.iter().skip(2)).filter_map(Value::as_str).filter(|s|s.starts_with("a ")||s.starts_with("an ")).map(str::to_owned).collect();
                for d in anonymous {if !passage_descriptions.insert(d) {complete_worlds=false;}}
                all_worlds.extend(rows.clone());
            }else{complete_worlds=false;}
            worlds_by_sentence.push(json!({"sentence_index":index,"worlds":normalized,"candidate_worlds":if unresolved{proposed.clone()}else{None},"lexical_prior_unresolved":unresolved,"conditional_on_lexical_hypotheses":unresolved}));
            let sk=format!("document:{id}:sentence:{index}");
            let mut sentence_refs=vec![("DOCUMENT",key.as_str())];
            if self.book.contains_key("source:phase33-chart") {sentence_refs.push(("PARSED_WITH","source:phase33-chart"));}
            b.insert(sk.clone(),rec("IdeaDocumentSentence",json!({"projection":sentence,"chart":chart,"worlds":normalized,"candidate_worlds":if unresolved{proposed}else{None},"lexical_prior_unresolved":unresolved,"conditional_on_lexical_hypotheses":unresolved,"evidence_status":"passage_claim_only"}),&sentence_refs));
            if let Some(e)=&sentence.event {
                accepted+=1;
                let mut nodes=BTreeMap::<Arg,String>::new();
                let mut args:BTreeSet<_>=e.atoms.iter().flat_map(|a|a.args.iter().cloned()).collect();
                for h in &e.heads {args.remove(&h.root);}
                for (ordinal,arg) in args.into_iter().enumerate() {
                    let nk=format!("{sk}:entity:{ordinal}");
                    nodes.insert(arg.clone(),nk.clone());
                    b.insert(nk,rec("IdeaDocumentEntity",json!({"local_entity":arg,"description":description(e,&arg),"lexical_prior_unresolved":unresolved}),&[("SENTENCE",&sk)]));
                }
                for (ordinal,h) in e.heads.iter().enumerate() {
                    let ek=format!("{sk}:event:{ordinal}");
                    let mut refs = vec![("SENTENCE".to_owned(),sk.clone())];
                    for (r,arg) in &h.roles {refs.push((r.to_uppercase(),nodes[arg].clone()));}
                    if let Some(rel)=e.atoms.iter().find(|a|a.suffix==". nmod" && a.args[1]==h.root) {refs.push(("RELATIVE_ANCHOR".into(),nodes[&rel.args[0]].clone()));}
                    let refs:Vec<_>=refs.iter().map(|(r,k)|(r.as_str(),k.as_str())).collect();
                    b.insert(ek,rec("IdeaDocumentEvent",json!({"local_event":h.root,"predicate":h.predicate,"matrix_event":h.root==e.root,"polarity":e.polarity,"lexical_prior_unresolved":unresolved,"conditional_on_lexical_hypotheses":unresolved,"evidence_status":"passage_claim_only"}),&refs));
                }
            }
        }
        let appended=self.append(b)?;
        Ok(json!({"document":id,"sentences":sentences.len(),"accepted":accepted,"resolved_sentences":accepted-conditional_sentences,"conditional_sentences":conditional_sentences,"lexical_prior_unresolved":lexical_prior_unresolved,"conditional_on_lexical_hypotheses":conditional_sentences>0,"abstained":rejected.len(),"rejected":rejected,"records_appended":appended,"worlds":if complete_worlds{json!([{"positive":all_worlds,"negative":[]}])}else{Value::Null},"worlds_by_sentence":worlds_by_sentence,"evidence_status":"passage_claim_only"}))
    }
    pub fn document_query(&self,id:&str,question:&str)->Res<Value>{
        valid_id(id)?;
        let key=format!("document:{id}");
        if !self.book.contains_key(&key) {return Ok(json!({"status":"unknown_document","document":id}))}
        let chart=self.chart_parse(question)?;
        let query=match project(question,&chart,true){Ok(q)=>q,Err(r)=>return Ok(json!({"status":"abstain","reason":r,"document":id,"question":question,"lexical_prior_unresolved":chart["lexical_bridge"].is_object(),"conditional_on_lexical_hypotheses":chart["lexical_bridge"].is_object(),"query_parse":chart}))};
        let prefix=format!("{key}:sentence:");
        let mut sentences:Vec<Sentence>=self.book.range(prefix.clone()..).take_while(|(k,_)|k.starts_with(&prefix)).filter(|(_,r)|r.kind=="IdeaDocumentSentence").map(|(_,r)|serde_json::from_value(r.value["projection"].clone())).collect::<Result<_,_>>()?;
        sentences.sort_by_key(|s|s.index);
        let mut result=evaluate(id,question,&query,&sentences);
        result["query_parse"]=chart;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn v(i:usize)->Arg {Arg::Var(i)}
    fn n(s:&str)->Arg {Arg::Name(s.into())}
    fn a(p:&str,suffix:&str,args:Vec<Arg>)->Atom {Atom{def:false,p:p.into(),suffix:suffix.into(),args}}
    fn graph(atoms:Vec<Atom>,root:usize)->Value {json!({"status":"candidate","root":v(root),"meaning_graph":atoms})}
    fn chase(agent:&str,theme:&str,offset:usize)->Value {graph(vec![a(agent,"",vec![v(offset+1)]),a(theme,"",vec![v(offset+3)]),a("chase",". agent",vec![v(offset+2),v(offset+1)]),a("chase",". theme",vec![v(offset+2),v(offset+3)])],offset+2)}
    fn query(who:bool)->Event {
        let atoms=if who {vec![a("dog","",vec![v(4)]),a("chase",". agent",vec![v(3),n("?")]),a("chase",". theme",vec![v(3),v(4)])]} else {vec![a("dog","",vec![v(4)]),a("chase",". agent",vec![v(3),v(4)]),a("chase",". theme",vec![v(3),n("?")])]};
        project("What did a dog chase?",&graph(atoms,3),true).unwrap()
    }
    fn sentence(index:usize, event:Event)->Sentence {Sentence{index,text:format!("Sentence {index}"),lexical_prior_unresolved:event.lexical_prior_unresolved,event:Some(event),reason:None}}
    #[test] fn roles_and_missing_never_confused() {
        let p=project("A dog chased a rabbit.",&chase("dog","rabbit",0),false).unwrap();
        let s=vec![sentence(0,p)];
        let r=evaluate("d","What did a dog chase?",&query(false),&s);
        assert_eq!(r["status"],"supported_by_passage"); assert_eq!(r["answer"],"rabbit");
        assert_eq!(evaluate("d","Who chased a dog?",&query(true),&s)["status"],"missing_evidence");
    }
    #[test] fn same_local_var_in_two_sentences_is_not_same_witness() {
        let p=project("A dog chased a rabbit.",&chase("dog","rabbit",0),false).unwrap();
        let s=vec![sentence(0,p.clone()),sentence(1,p)];
        let r=evaluate("d","What did a dog chase?",&query(false),&s);
        assert_eq!(r["status"],"ambiguous_reference"); assert_eq!(r["bindings"].as_array().unwrap().len(),2);
    }
    #[test] fn existential_weakening_and_pp_constraint() {
        let mut g=chase("dog","rabbit",0);
        g["meaning_graph"].as_array_mut().unwrap().extend([json!(a("rug","",vec![v(9)])),json!(a("rabbit",". nmod . on",vec![v(3),v(9)]))]);
        let p=project("A dog chased a rabbit on a rug.",&g,false).unwrap();
        let q=project("A dog chased a rabbit.",&chase("dog","rabbit",3),true).unwrap();
        assert_eq!(evaluate("d","declarative query",&q,&[sentence(0,p.clone())])["status"],"supported_by_passage");
        assert_eq!(evaluate("d","declarative query",&p,&[sentence(0,q)])["status"],"missing_evidence");
    }
    #[test] fn no_complements_definites_or_unparsed_negation() {
        let mut g=chase("dog","rabbit",0);
        g["meaning_graph"][0]["def"]=json!(true);
        assert_eq!(project("The dog chased a rabbit.",&g,false).unwrap_err(),"unresolved_definite_reference");
        let mut g=chase("dog","rabbit",0);
        g["meaning_graph"].as_array_mut().unwrap().push(json!(a("chase",". ccomp",vec![v(2),v(8)])));
        assert!(project("A dog chased a rabbit.",&g,false).is_err());
        assert!(project("A dog did not chase a rabbit.",&chase("dog","rabbit",0),false).is_err());
        assert!(project("Every dog chased a rabbit.",&chase("dog","rabbit",0),false).is_err());
    }
    #[test] fn explicit_negative_graph_is_not_absence_and_never_wh_answer() {
        let mut g=chase("dog","rabbit",1);g["polarity"]=json!("negative");g["negation_scope"]=json!("negated_existential");
        let p=project("It is not the case that a dog chased a rabbit.",&g,false).unwrap();
        let q=project("A dog chased a rabbit.",&chase("dog","rabbit",0),true).unwrap();
        assert_eq!(evaluate("d","positive claim",&q,&[sentence(0,p.clone())])["status"],"contradicted_by_passage");
        assert_eq!(evaluate("d","What did a dog chase?",&query(false),&[sentence(0,p.clone())])["status"],"missing_evidence");
        assert_eq!(evaluate("d","positive claim",&q,&[sentence(0,p),sentence(1,q.clone())])["status"],"conflicting_passage_claims");
    }
    #[test] fn positive_relative_clause_projects_both_events_without_belief_flattening() {
        let mut g=chase("dog","rabbit",0);
        g["meaning_graph"].as_array_mut().unwrap().extend([
            json!(a("fox","",vec![v(8)])),
            json!(a("rabbit",". nmod",vec![v(3),v(9)])),
            json!(a("help",". agent",vec![v(9),v(8)])),
            json!(a("help",". theme",vec![v(9),v(3)])),
        ]);
        let p=project("A dog chased a rabbit that a fox helped.",&g,false).unwrap();
        assert_eq!(p.heads.len(),2);
        assert_eq!(worlds(&p).unwrap().len(),2);
        let q=project("A fox helped a rabbit.",&graph(vec![a("fox","",vec![v(1)]),a("rabbit","",vec![v(3)]),a("help",". agent",vec![v(2),v(1)]),a("help",". theme",vec![v(2),v(3)])],2),true).unwrap();
        assert_eq!(evaluate("d","positive claim",&q,&[sentence(0,p.clone())])["status"],"supported_by_passage");
        let swapped=project("A rabbit helped a fox.",&graph(vec![a("rabbit","",vec![v(1)]),a("fox","",vec![v(3)]),a("help",". agent",vec![v(2),v(1)]),a("help",". theme",vec![v(2),v(3)])],2),true).unwrap();
        assert_eq!(evaluate("d","swapped claim",&swapped,&[sentence(0,p)])["status"],"missing_evidence");
        g["meaning_graph"][5]["suffix"]=json!(". ccomp");
        assert!(project("A dog believed a rabbit was helped.",&g,false).is_err());
    }
    #[test] fn detached_events_and_ambiguous_relative_anchor_are_not_asserted() {
        let mut g=chase("dog","rabbit",0);
        g["meaning_graph"].as_array_mut().unwrap().extend([json!(a("help",". agent",vec![v(9),v(1)])),json!(a("help",". theme",vec![v(9),v(3)]))]);
        assert!(project("Malformed detached event.",&g,false).is_err());
        g["meaning_graph"].as_array_mut().unwrap().extend([json!(a("rabbit",". nmod",vec![v(3),v(9)])),json!(a("dog",". nmod",vec![v(1),v(9)]))]);
        assert!(project("Ambiguous attachment.",&g,false).is_err());
    }

    #[test] fn unresolved_lexical_bridge_yields_only_conditional_support() {
        let mut g=chase("dog","rabbit",0);
        g["lexical_bridge"]=json!({"lexical_hypotheses":[]});
        let p=project("A dog chased a rabbit.",&g,false).unwrap();
        let result=evaluate("d","What did a dog chase?",&query(false),&[sentence(0,p)]);
        assert_eq!(result["status"],"candidate_support_unresolved_lexicon");
        assert_eq!(result["answer"],Value::Null);
        assert_eq!(result["proposed_answer"],"rabbit");
        assert_eq!(result["conditional_on_lexical_hypotheses"],true);
        let mut q=query(false); q.lexical_prior_unresolved=true;
        let p=project("A dog chased a rabbit.",&chase("dog","rabbit",0),false).unwrap();
        let result=evaluate("d","What did a dog chase?",&q,&[sentence(0,p)]);
        assert_eq!(result["status"],"candidate_support_unresolved_lexicon");
    }

}
