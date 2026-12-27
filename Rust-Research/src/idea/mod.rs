//! IDEA: persistent, inspectable executable knowledge. No LLM inference.
//! The existing research engines are shared, not reimplemented.
mod concept;
mod chart;
mod event;
mod syntax;
#[allow(dead_code)]
mod lexicon_model;
mod ewt_lexicon;
mod role_prior;
mod roleset_metadata;
mod verbnet_prior;
mod snapshot;
mod a7b_decoder;
mod a7f_role_decoder;
mod roleset_discourse;
mod role_reference;
mod role_semantics;
#[allow(dead_code)]
mod discourse_reasoner;
mod discourse_inference;
mod question_compiler;
mod a9_evidence_reader;
mod a9_logic_solver;
mod a9_logic_verify;
mod a9_logic_english;
mod a9_logic_interface;
mod a9_quantifier_acquire;
mod a9_grounded_operator;
mod a9_structured_scene;
mod a9_procedural_invent;
mod a9l_procedure_library;
mod a9n_count_acquire;
mod a9n_count_syntax;
mod a9n_count_scene;
mod a9n_count_grounded;
mod a9p_count_question_syntax;
mod a9p_count_question_scene;
mod a9p_count_intervention;
mod a9p_count_feasibility;
mod a9p_opaque_count_answer;
mod a9q_morphology;
mod a9q_question_candidate;
mod a9q_question_grammar;
mod a9q_local_question_prior;
mod a9r_catalog;
mod a9r_lattice;
mod a9r_compose;
mod a9r_verify;
mod a9r_application;
mod a9s_catalog_index;
mod a9s_lattice;
mod a9s_compose;
mod a9s_verify;
mod a9s_application;
mod a9s_scope_evidence;
mod a9t_warm_catalog;
pub use a9t_warm_catalog::A9tGeneration;
mod a9v_warm_context;
mod a9w_paths;
mod a9w_relevance;
mod a9w_relevance_verify;
mod a9w_application;
mod a13b_owner_join;
mod a13c_obligation_index;
mod a9x_event_core;
mod a9x_event_evidence;
mod a9x_event_procedures;
mod a9x_event_store;
mod a9y_factor_core;
mod a9y_factor_store;
mod a9z_interval_core;
mod a9z_interval_evidence;
mod a9z_interval_store;
mod a10_work;
mod a10_question_core;
mod a10_question_store;
mod a10b_clarification_core;
mod a10b_service;
mod a10b_selected_scope;
mod a11_table_core;
mod a11_table_store;
mod a12_finite_ir;
mod a12_finite_core;
mod a12_finite_verify;
mod a12_finite_store;
mod a12_guard_bridge;
mod a12_role_core;
mod a12_role_store;
mod a12_raw_core;
mod a12_raw_store;
mod a14_dialogue_intent;
mod a15_relative_semantics;
mod a16_frame_acquisition;
mod a16_frame_relative;
mod a16_persisted_frame;
#[cfg(test)]
mod a12_finite_tests;
pub use a10b_service::A10bSession;
pub use a9w_application::A9wDiagnostic;
pub use a9v_warm_context::A9vWarmContext;
mod a9t_scope_controller;
mod a9u_scope_controller;
mod a9u_compose;
mod a9u_verify;
mod a9u_application;
mod a9u_reader_bridge;
mod a13_passage_segments;
pub(crate) mod a9v_owner_partition;
#[cfg(test)]
mod a9v_owner_oracle_tests;
#[cfg(test)]
mod a9u_constraint_audit;
mod a9t_wrapper;
mod a9t_star;
mod a9t_compose;
mod a9t_verify;
mod a9t_application;
#[cfg(test)]
mod a9s_authored_quotient_test;
#[cfg(test)]
mod a9r_authored_oracle_test;
mod a9_reader_windows;
mod a9_window_attention;
mod a7c_negation;
mod a7h_raw_scope;
#[allow(dead_code)]
mod negation_model;
mod negation_scope_store;
mod concept_context;
mod context_boundary;
mod context_english;
#[allow(dead_code)]
mod discourse;
mod discourse_adapter;
mod discourse_store;
mod evidence;
mod evidence_store;
pub mod reading;
#[allow(dead_code)]
#[path = "../bin/phase45_coordination.rs"]
mod coordination;
#[allow(dead_code)]
#[path = "../bin/phase44_gqa.rs"]
mod grounded;
mod lexical;
mod preteach;
mod scope;
use grafeo::{GrafeoDB, NodeId, Value as V};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
pub type Res<T> = Result<T, Box<dyn std::error::Error>>;
type Book = BTreeMap<String, Record>;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Record {
    kind: String,
    value: Value,
    links: BTreeMap<String, String>,
}
fn rec(kind: &str, value: Value, links: &[(&str, &str)]) -> Record {
    Record {
        kind: kind.into(),
        value,
        links: links
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect(),
    }
}
fn sha(x: &impl Serialize) -> Res<String> {
    Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(x)?)))
}
fn insert(b: &mut Book, key: String, r: Record) -> Res<()> {
    if let Some(old) = b.get(&key) {
        if old != &r {
            return Err(format!("conflicting immutable record {key}").into());
        }
    } else {
        b.insert(key, r);
    }
    Ok(())
}
fn valid_id(id: &str) -> Res<()> {
    if id.is_empty() || id.len() > 160 || id.contains(':') || id.chars().any(|c| c.is_control()) {
        return Err(
            "identifiers must be nonempty, at most 160 bytes, without colon/control characters"
                .into(),
        );
    }
    Ok(())
}
/// A content-addressed commit contains typed nodes and explicit links. An
/// interrupted append without its final commit edge is invisible to readers.
/// Historical facts are never silently overwritten.
pub struct Store {
    read_only: bool,
    db: GrafeoDB,
    book: Book,
    ids: BTreeMap<String, NodeId>,
    _write_lock: fs::File,
    db_path: PathBuf,
    chart_cache: std::cell::OnceCell<chart::ChartCache>,
    ewt_lexicon_cache: std::cell::OnceCell<ewt_lexicon::LexicalCache>,
    role_prior_cache: std::cell::OnceCell<role_prior::RolePriorCache>,
    roleset_metadata_cache: std::cell::OnceCell<roleset_metadata::RolesetMetadataCache>,
    ewt_syntax_cache: std::cell::OnceCell<syntax::SyntaxCache>,
    a7b_syntax_cache: std::cell::OnceCell<a7b_decoder::A7bSyntaxIndex>,
    a7h_scope_cache: std::cell::OnceCell<a7h_raw_scope::GrammarIndex>,
    a9r_catalog_cache: std::cell::OnceCell<a9r_catalog::CatalogCache>,
}
impl Store {
    pub fn open(path: &Path) -> Res<Self> {
        Self::open_impl(path, false)
    }
    // Same cooperative lock and physical/logical receipt checks, but no
    // mutable Grafeo handle for strict-current A9t generations.
    fn open_read_only_locked(path: &Path) -> Res<Self> {
        Self::open_impl(path, true)
    }
    fn open_impl(path: &Path, read_only: bool) -> Res<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        // Cooperating local CLI, protocol and web clients serialize
        // access to the same persistent database. Keep the lock inode
        // after close so another process cannot race file removal.
        let mut lock_path = path.as_os_str().to_os_string();
        lock_path.push(".idea.lock");
        let write_lock = fs::OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(lock_path)?;
        write_lock
            .try_lock()
            .map_err(|e| format!("IDEA database is busy: {e}"))?;
        let db = if read_only { GrafeoDB::open_read_only(path)? } else { GrafeoDB::open(path)? };
        let mut batches: BTreeMap<String, Book> = BTreeMap::new();
        let mut ids = BTreeMap::new();
        {
            let session = db.session();
            for row in session.execute("MATCH (c:IdeaCommit)-[:COMMITS]->(b:IdeaBatch)-[:CONTAINS]->(r:IdeaRecord) RETURN b.digest,r.key,r.payload,id(r)")?.into_rows(){
                let d=row[0].as_str().ok_or("missing batch digest")?;
                let key=row[1].as_str().ok_or("missing key")?;
                let payload=row[2].as_str().ok_or("missing payload")?;
                let nid=NodeId(row[3].as_int64().ok_or("missing node id")?.try_into()?);
                if let Some(old)=ids.insert(key.to_owned(),nid){if old!=nid{return Err("duplicate committed key nodes".into())}}
                insert(batches.entry(d.into()).or_default(),key.into(),serde_json::from_str(payload)?)?;
            }
        }
        let mut book = Book::new();
        for (digest, b) in batches {
            if sha(&b)? != digest {
                return Err("batch digest mismatch".into());
            }
            for (k, v) in b {
                insert(&mut book, k, v)?;
            }
        }
        for r in book.values() {
            for target in r.links.values() {
                if !book.contains_key(target) {
                    return Err(format!("missing graph target {target}").into());
                }
            }
        }
        let mut expected = BTreeSet::new();
        for (k, r) in &book {
            for (typ, t) in &r.links {
                expected.insert((ids[k].0, typ.clone(), ids[t].0));
            }
        }
        let committed: BTreeSet<_> = ids.values().map(|id| id.0).collect();
        let mut actual = BTreeSet::new();
        {
            let session = db.session();
            for row in session
                .execute("MATCH (n:IdeaRecord)-[e]->(r:IdeaRecord) RETURN id(n),type(e),id(r)")?
                .into_rows()
            {
                let from: u64 = row[0].as_int64().ok_or("invalid edge origin")?.try_into()?;
                if !committed.contains(&from) {
                    continue;
                }
                let typ = row[1].as_str().ok_or("invalid edge type")?.to_owned();
                let target: u64 = row[2].as_int64().ok_or("invalid edge target")?.try_into()?;
                actual.insert((from, typ, target));
            }
        }
        if actual != expected {
            return Err("committed physical graph links do not match provenance".into());
        }
        Ok(Self {
            read_only,
            db,
            book,
            ids,
            _write_lock: write_lock,
            db_path: path.to_owned(),
            chart_cache: std::cell::OnceCell::new(),
            ewt_lexicon_cache: std::cell::OnceCell::new(),
            role_prior_cache: std::cell::OnceCell::new(),
            roleset_metadata_cache: std::cell::OnceCell::new(),
            ewt_syntax_cache: std::cell::OnceCell::new(),
            a7b_syntax_cache: std::cell::OnceCell::new(),
            a7h_scope_cache: std::cell::OnceCell::new(),
            a9r_catalog_cache: std::cell::OnceCell::new(),
        })
    }
    fn append(&mut self, mut b: Book) -> Res<usize> {
        for (k, r) in &b {
            if let Some(old) = self.book.get(k) {
                if old != r {
                    return Err(format!("immutable record conflict: {k}").into());
                }
            }
        }
        b.retain(|k, _| !self.book.contains_key(k));
        if b.is_empty() {
            return Ok(0);
        }
        for r in b.values() {
            for target in r.links.values() {
                if !b.contains_key(target) && !self.book.contains_key(target) {
                    return Err(format!("unknown link target {target}").into());
                }
            }
        }
        let digest = sha(&b)?;
        let batch = self
            .db
            .create_node_with_props(&["IdeaBatch"], [("digest", V::from(digest.as_str()))])?;
        let mut ids = BTreeMap::new();
        for (k, r) in &b {
            let payload = serde_json::to_string(r)?;
            let id = self.db.create_node_with_props(
                &["IdeaRecord", r.kind.as_str()],
                [
                    ("key", V::from(k.as_str())),
                    ("payload", V::from(payload.as_str())),
                ],
            )?;
            self.db.create_edge(batch, id, "CONTAINS")?;
            ids.insert(k.clone(), id);
        }
        // Physical links resolve against committed node IDs, including
        // earlier batches. Reopening verifies the actual edges.
        for (k, r) in &b {
            for (typ, target) in &r.links {
                let t = ids
                    .get(target)
                    .or_else(|| self.ids.get(target))
                    .ok_or("missing target")?;
                self.db.create_edge(ids[k], *t, typ)?;
            }
        }
        let c = self
            .db
            .create_node_with_props(&["IdeaCommit"], [("digest", V::from(digest.as_str()))])?;
        self.db.create_edge(c, batch, "COMMITS")?;
        let n = b.len();
        self.book.extend(b);
        self.ids.extend(ids);
        Ok(n)
    }
    pub fn close(self) -> Res<()> {
        self.db.close()?;
        Ok(())
    }
    pub fn import(&mut self, cp: &Path, gp: &Path) -> Res<Value> {
        let c = coordination::cold(cp)?;
        let g = grounded::cold(gp)?;
        let cd = coordination::digest(&c);
        let gd = grounded::digest(&g);
        let mut b = Book::new();
        let cr = "source:coordination";
        let gr = "source:grounded";
        b.insert(
            cr.into(),
            rec(
                "IdeaSource",
                json!({"digest":cd,"pool_digest":c.pool_digest}),
                &[],
            ),
        );
        b.insert(
            gr.into(),
            rec(
                "IdeaSource",
                json!({"digest":gd,"train_sha":g.train_sha}),
                &[],
            ),
        );
        for (k, r) in &c.rules {
            b.insert(
                format!("operator:{k}"),
                rec(
                    "IdeaProgram",
                    json!({"connector":k,"rule":r}),
                    &[("ACQUIRED_FROM", cr)],
                ),
            );
        }
        for (i, e) in c.evidence.iter().enumerate() {
            let target = format!("operator:{}", e.1);
            b.insert(
                format!("coord-evidence:{i}"),
                rec(
                    "IdeaEvidence",
                    json!(e),
                    &[("FROM_SOURCE", cr), ("TESTS", &target)],
                ),
            );
        }
        let mut lex = g.lex.clone();
        lex.kinds.clear();
        for (k, v) in &g.bindings {
            lex.rels.remove(k);
            b.insert(
                format!("traversal:{k}"),
                rec(
                    "IdeaTraversal",
                    json!({"phrase":k,"binding":v}),
                    &[("ACQUIRED_FROM", gr)],
                ),
            );
        }
        b.insert(
            "lexicon:grounded".into(),
            rec("IdeaLexicon", json!(lex), &[("FROM_SOURCE", gr)]),
        );
        for (k, ns) in &g.lex.kinds {
            let kind = format!("concept:kind:{k}");
            b.insert(
                kind.clone(),
                rec(
                    "IdeaConcept",
                    json!({"kind":k,"epistemic_status":"candidate category"}),
                    &[("FROM_SOURCE", gr)],
                ),
            );
            for n in ns {
                let name = format!("concept:name:{n}");
                b.insert(
                    name.clone(),
                    rec("IdeaConcept", json!({"name":n}), &[("FROM_SOURCE", gr)]),
                );
                b.insert(
                    format!("membership:{k}:{n}"),
                    rec(
                        "IdeaCategoryProposal",
                        json!({"kind":k,"name":n}),
                        &[("MEMBER", &name), ("CATEGORY", &kind)],
                    ),
                );
            }
        }
        for (i, e) in g.evidence.iter().enumerate() {
            let t = format!("traversal:{}", e.phrase);
            let links = if b.contains_key(&t) {
                vec![("FROM_SOURCE", gr), ("TESTS", t.as_str())]
            } else {
                vec![("FROM_SOURCE", gr)]
            };
            b.insert(
                format!("graph-evidence:{i}"),
                rec("IdeaEvidence", json!(e), &links),
            );
        }
        for (i, e) in g.type_evidence.iter().enumerate() {
            let t = format!("membership:{}:{}", e.kind, e.name);
            let links = if b.contains_key(&t) {
                vec![("FROM_SOURCE", gr), ("TESTS", t.as_str())]
            } else {
                vec![("FROM_SOURCE", gr)]
            };
            b.insert(
                format!("kind-evidence:{i}"),
                rec("IdeaEvidence", json!(e), &links),
            );
        }
        let n = self.append(b)?;
        Ok(
            json!({"inserted":n,"coordination":cd,"grounded":gd,"rules":c.rules.len(),"category_proposals":g.lex.kinds.values().map(|x|x.len()).sum::<usize>()}),
        )
    }
    fn lexicon(&self) -> Res<Option<grounded::Lex>> {
        let Some(r) = self.book.get("lexicon:grounded") else {
            return Ok(None);
        };
        let mut l: grounded::Lex = serde_json::from_value(r.value.clone())?;
        for r in self.book.values() {
            if r.kind == "IdeaCategoryProposal" {
                let k = r.value["kind"].as_str().ok_or("kind")?;
                let n = r.value["name"].as_str().ok_or("name")?;
                l.kinds.entry(k.into()).or_default().insert(n.into());
            }
            if r.kind == "IdeaTraversal" {
                let k = r.value["phrase"].as_str().ok_or("phrase")?;
                let b: grounded::Binding = serde_json::from_value(r.value["binding"].clone())?;
                l.rels.insert(k.into(), b.operator);
            }
        }
        Ok(Some(l))
    }
    /// Record a complete or partial observed world. Missing attribute values are explicit nulls.
    pub fn observe_json(&mut self, id: &str, w: Value) -> Res<Value> {
        self.observe(id, serde_json::from_value(w)?)
    }
    /// Start an inquiry against externally supplied fully observed cases.
    pub fn start_json(&mut self, id: &str, connector: &str, pool: Value) -> Res<Value> {
        self.start(id, connector, serde_json::from_value(pool)?)
    }
    /// Invent discriminating counterfactual scenes for a new connective.
    /// The candidate space is finite (16 truth functions × four bindings),
    /// but no connective-specific truth function is supplied.
    pub fn invent(&mut self, id: &str, connector: &str, a: &str, b: &str) -> Res<Value> {
        for word in [connector, a, b] {
            if word.is_empty()
                || !word.chars().all(|c| c.is_ascii_lowercase())
                || matches!(word, "same" | "as" | "the")
            {
                return Err("use distinct lowercase words for the connector and attributes".into());
            }
        }
        if a == b || connector == a || connector == b {
            return Err("distinct words required".into());
        }
        let mut pool = vec![];
        for mask in 0..16 {
            let mut objects = BTreeMap::new();
            for (i, name) in ["subject", "reference", "distractor"].iter().enumerate() {
                let attrs = [a, b]
                    .iter()
                    .enumerate()
                    .map(|(j, k)| {
                        let bit = i == 0 || mask & (1 << ((i - 1) * 2 + j)) != 0;
                        (
                            k.to_string(),
                            Some(if bit { "alpha" } else { "beta" }.to_owned()),
                        )
                    })
                    .collect();
                objects.insert(name.to_string(), attrs);
            }
            pool.push(coordination::Observation {
                id: format!("case-{mask:02}"),
                question: format!(
                    "Does the subject have the same {a} {connector} {b} as the reference?"
                ),
                objects,
            });
        }
        self.start(id, connector, pool)
    }
    fn observe(&mut self, id: &str, w: World) -> Res<Value> {
        valid_id(id)?;
        if w.objects.is_empty() && w.scene.is_none() {
            return Err("empty observation world".into());
        }
        if w.complete_scene && w.scene.is_none() {
            return Err("complete_scene requires scene observations".into());
        }
        if let Some(s) = &w.scene {
            if s.width <= 0
                || s.height <= 0
                || s.objects.values().any(|o| {
                    o.relations
                        .iter()
                        .any(|r| !s.objects.contains_key(&r.object))
                })
            {
                return Err("invalid scene dimensions or unresolved scene relationship".into());
            }
        }
        let root = format!("world:{id}");
        let mut b = Book::new();
        b.insert(root.clone(),rec("IdeaWorld",json!({"id":id,"observation_digest":sha(&w)?,"complete_scene":w.complete_scene,"scene_meta":w.scene.as_ref().map(|s|json!({"width":s.width,"height":s.height,"location":s.location,"weather":s.weather}))}),&[]));
        if w.complete_objects {
            b.get_mut(&root).unwrap().value["complete_objects"] = json!(true);
        }
        for (name, attrs) in &w.objects {
            valid_id(name)?;
            for k in attrs.keys() {
                valid_id(k)?;
            }
            let entity = format!("{root}:entity:{name}");
            b.insert(
                entity.clone(),
                rec(
                    "IdeaEntity",
                    json!({"name":name}),
                    &[("OBSERVED_IN", &root)],
                ),
            );
            for (k, v) in attrs {
                b.insert(
                    format!("{entity}:attribute:{k}"),
                    rec(
                        "IdeaFact",
                        json!({"attribute":k,"value":v}),
                        &[("ABOUT", &entity)],
                    ),
                );
            }
        }
        if let Some(s) = w.scene {
            for (name, o) in s.objects {
                valid_id(&name)?;
                b.insert(
                    format!("{root}:scene:{name}"),
                    rec(
                        "IdeaSceneObject",
                        json!({"id":name,"object":o}),
                        &[("OBSERVED_IN", &root)],
                    ),
                );
            }
        }
        if self.book.contains_key(&root) && b.iter().any(|(k, r)| self.book.get(k) != Some(r)) {
            return Err("world is immutable; use a new observation id".into());
        }
        let n = self.append(b)?;
        Ok(json!({"world":id,"inserted":n}))
    }
    fn world(&self, id: &str) -> Res<World> {
        let root = format!("world:{id}");
        let r = self.book.get(&root).ok_or("unknown world")?;
        let meta = &r.value["scene_meta"];
        let mut objects = BTreeMap::new();
        let mut scene_objects: BTreeMap<String, grounded::Obj> = BTreeMap::new();
        for (key, n) in &self.book {
            if n.links.get("OBSERVED_IN") == Some(&root) {
                if n.kind == "IdeaEntity" {
                    let mut a = BTreeMap::new();
                    for f in self
                        .book
                        .values()
                        .filter(|f| f.kind == "IdeaFact" && f.links.get("ABOUT") == Some(key))
                    {
                        a.insert(
                            f.value["attribute"].as_str().ok_or("attribute")?.into(),
                            serde_json::from_value(f.value["value"].clone())?,
                        );
                    }
                    objects.insert(n.value["name"].as_str().ok_or("entity name")?.into(), a);
                } else if n.kind == "IdeaSceneObject" {
                    scene_objects.insert(
                        n.value["id"].as_str().ok_or("scene id")?.into(),
                        serde_json::from_value(n.value["object"].clone())?,
                    );
                }
            }
        }
        let scene = if meta.is_null() {
            None
        } else {
            let mut m = meta.clone();
            m["objects"] = json!(scene_objects);
            Some(serde_json::from_value(m)?)
        };
        Ok(World {
            objects,
            scene,
            complete_scene: r.value["complete_scene"].as_bool().unwrap_or(false),
            complete_objects: r.value["complete_objects"].as_bool().unwrap_or(false),
        })
    }
    fn learning(
        &self,
        id: &str,
    ) -> Res<(Vec<coordination::Observation>, Vec<coordination::Feedback>)> {
        let key = format!("inquiry:{id}");
        if !self.book.contains_key(&key) {
            return Err("unknown inquiry".into());
        }
        let mut pool = vec![];
        let mut fb = vec![];
        for r in self
            .book
            .values()
            .filter(|r| r.links.get("IN_INQUIRY") == Some(&key))
        {
            match r.kind.as_str() {
                "IdeaExperiment" => pool.push(serde_json::from_value(r.value.clone())?),
                "IdeaFeedback" => fb.push(serde_json::from_value(r.value.clone())?),
                _ => {}
            }
        }
        Ok((pool, fb))
    }
    fn start(
        &mut self,
        id: &str,
        connector: &str,
        pool: Vec<coordination::Observation>,
    ) -> Res<Value> {
        valid_id(id)?;
        valid_id(connector)?;
        if pool.is_empty() {
            return Err("empty inquiry".into());
        }
        let key = format!("inquiry:{id}");
        if self.book.contains_key(&key) {
            return Err("inquiry id already exists".into());
        }
        let mut b = Book::new();
        b.insert(
            key.clone(),
            rec("IdeaInquiry", json!({"connector":connector}), &[]),
        );
        let mut seen = BTreeSet::new();
        for o in pool {
            valid_id(&o.id)?;
            let f = coordination::parse(&o).ok_or("unsupported experiment frame")?;
            if f.connector != connector
                || !seen.insert(o.id.clone())
                || o.objects
                    .values()
                    .any(|a| f.attrs.iter().any(|k| a.get(k).is_none_or(|v| v.is_none())))
            {
                return Err(
                    "experiments must share connector, be unique and fully observed".into(),
                );
            }
            b.insert(
                format!("{key}:experiment:{}", o.id),
                rec("IdeaExperiment", json!(o), &[("IN_INQUIRY", &key)]),
            );
        }
        self.append(b)?;
        self.next(id)
    }
    pub fn next(&self, id: &str) -> Res<Value> {
        let (p, f) = self.learning(id)?;
        let c = coordination::survivors(&p, &f);
        let (connector, rules) = c.iter().next().ok_or("empty hypothesis set")?;
        let d = coordination::next(&p, &f, true);
        let experiment = d.as_ref().and_then(|d| p.iter().find(|o| o.id == d.id));
        Ok(
            json!({"inquiry":id,"connector":connector,"remaining":rules.len(),"status":if rules.is_empty(){"contradicted"}else if rules.len()==1{"learned"}else if d.is_some(){"ask"}else{"insufficient_evidence"},"experiment":experiment,"decision":d,"program":if rules.len()==1{Some(rules[0])}else{None}}),
        )
    }
    pub fn feedback(&mut self, id: &str, experiment: &str, answer: bool) -> Res<Value> {
        let (p, f) = self.learning(id)?;
        if !p.iter().any(|o| o.id == experiment) {
            return Err("unknown experiment".into());
        }
        if f.iter().any(|e| e.id == experiment) {
            return Err("feedback already recorded".into());
        }
        let key = format!("inquiry:{id}");
        let target = format!("{key}:experiment:{experiment}");
        let mut b = Book::new();
        b.insert(
            format!("{key}:feedback:{experiment}"),
            rec(
                "IdeaFeedback",
                json!({"id":experiment,"answer":answer}),
                &[("IN_INQUIRY", &key), ("ANSWERS", &target)],
            ),
        );
        self.append(b)?;
        self.next(id)
    }
    pub fn activate(&mut self, id: &str) -> Res<Value> {
        let (p, f) = self.learning(id)?;
        let l = coordination::fit(&p, &f);
        if l.rules.len() != 1 {
            return Err("activation requires uniquely evidenced program".into());
        }
        let (k, r) = l.rules.iter().next().unwrap();
        if self
            .book
            .values()
            .any(|x| x.kind == "IdeaRevision" && x.value["inquiry"] == id)
        {
            return Err("inquiry already activated".into());
        }
        let previous = self
            .book
            .iter()
            .filter(|(_, r)| r.kind == "IdeaRevision" && r.value["connector"] == *k)
            .count();
        let key = format!("revision:{k}:{previous:08}");
        let iq = format!("inquiry:{id}");
        let mut links = vec![("LEARNED_FROM", iq.as_str())];
        let prior = if previous == 0 {
            format!("operator:{k}")
        } else {
            format!("revision:{k}:{:08}", previous - 1)
        };
        if self.book.contains_key(&prior) {
            links.push(("SUPERSEDES", &prior));
        }
        let mut b = Book::new();
        b.insert(key,rec("IdeaRevision",json!({"connector":k,"rule":r,"revision":previous,"inquiry":id,"evidence_count":f.len()}),&links));
        self.append(b)?;
        Ok(json!({"activated":k,"revision":previous,"rule":r}))
    }
    pub fn ask(&self, id: &str, q: &str) -> Res<Value> {
        if let Some(answer) = self.lexical_question(q)? {
            return Ok(answer);
        }
        let w = self.world(id)?;
        if let Some(answer) = self.concept_ask(id, q)? {
            return Ok(answer);
        }
        if q.trim().to_ascii_lowercase().starts_with("is every ") {
            if let Some(answer) = self.scope_ask(q, &w.objects, w.complete_objects)? {
                return Ok(answer);
            }
        }
        let o = coordination::Observation {
            id: id.into(),
            question: q.into(),
            objects: w.objects,
        };
        if let Some(f) = coordination::parse(&o) {
            let mut candidates = self
                .book
                .iter()
                .filter(|(_, r)| r.kind == "IdeaRevision" && r.value["connector"] == f.connector)
                .collect::<Vec<_>>();
            candidates.sort_by_key(|(_, r)| r.value["revision"].as_u64().unwrap_or(0));
            let selected = candidates
                .last()
                .map(|(k, r)| ((*k).clone(), *r))
                .or_else(|| {
                    let k = format!("operator:{}", f.connector);
                    self.book.get(&k).map(|r| (k, r))
                });
            if let Some((key, r)) = selected {
                if let Some(iq) = r.value["inquiry"].as_str() {
                    let state = self.next(iq)?;
                    if state["status"] != "learned" {
                        return Ok(
                            json!({"answer":null,"status":"program_challenged","provenance":key,"inquiry":iq}),
                        );
                    }
                }
                let rule: coordination::Rule = serde_json::from_value(r.value["rule"].clone())?;
                let answer = coordination::eval(rule, &o, &f);
                return Ok(
                    json!({"answer":answer,"status":if answer.is_some(){"answered"}else{"unknown_observation"},"frame":f,"program":rule,"provenance":key}),
                );
            }
            return Ok(json!({"answer":null,"status":"unknown_connector","frame":f}));
        }
        if w.complete_scene {
            if let (Some(s), Some(l)) = (w.scene, self.lexicon()?) {
                let (a, p) = grounded::predict(q, &s, &l);
                return Ok(
                    json!({"answer":a,"status":if a.is_some(){"answered"}else{"unknown_or_ambiguous"},"programs":p,"provenance":"grounded graph; category links are empirical proposals; complete scene assumption"}),
                );
            }
        }
        Ok(json!({"answer":null,"status":"unsupported_or_incomplete_scene"}))
    }
    pub fn observation_view(&self, id: &str) -> Res<Value> {
        let w = self.world(id)?;
        Ok(
            json!({"id":id,"objects":w.objects,"scene":w.scene,"complete_objects":w.complete_objects,"complete_scene":w.complete_scene}),
        )
    }
    /// Return the actual committed node's content and typed provenance links.
    pub fn explain(&self, key: &str) -> Res<Value> {
        let r = self.book.get(key).ok_or("unknown graph record")?;
        let related: Vec<_> = self
            .book
            .iter()
            .filter(|(_, r)| r.links.values().any(|t| t == key))
            .map(|(k, r)| json!({"key":k,"kind":r.kind}))
            .collect();
        Ok(json!({"key":key,"record":r,"incoming":related}))
    }
    pub fn inspect(&self) -> Value {
        let mut counts = BTreeMap::new();
        for r in self.book.values() {
            *counts.entry(r.kind.clone()).or_insert(0usize) += 1;
        }
        json!({"records":self.book.len(),"types":counts,"sources":self.book.iter().filter_map(|(k,r)|(r.kind=="IdeaSource").then_some((k,r.value.clone()))).collect::<BTreeMap<_,_>>()})
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct World {
    #[serde(default)]
    objects: BTreeMap<String, BTreeMap<String, Option<String>>>,
    #[serde(default)]
    scene: Option<grounded::Scene>,
    #[serde(default)]
    complete_scene: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    complete_objects: bool,
}
fn is_false(x: &bool) -> bool {
    !*x
}

// A13: read-only byte-level passage-accounting diagnostic.
impl Store {
    pub fn a13_passage_segments(&self, text: &str) -> Res<Value> {
        Ok(a13_passage_segments::diagnose_passage_json(text))
    }
}
