use research_engine::idea::Store;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "idea-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn oracle(o: &Value, alternate: bool) -> bool {
    let ob = &o["objects"];
    let a = ob["subject"]["texture"] == ob["reference"]["texture"];
    let b = ob["subject"]["mass"] == ob["reference"]["mass"];
    if alternate { a == b } else { a != b }
}
fn teach(db: &std::path::Path, id: &str, alternate: bool) -> usize {
    let mut store = Store::open(db).unwrap();
    let mut step = store.invent(id, "dax", "texture", "mass").unwrap();
    assert_eq!(step["remaining"], 64);
    store.close().unwrap();
    let mut n = 0;
    while step["status"] == "ask" {
        let e = &step["experiment"];
        let answer = oracle(e, alternate);
        let mut store = Store::open(db).unwrap();
        step = store
            .feedback(id, e["id"].as_str().unwrap(), answer)
            .unwrap();
        n += 1;
        store.close().unwrap();
        assert!(n <= 16);
    }
    assert_eq!(step["status"], "learned");
    let mut store = Store::open(db).unwrap();
    store.activate(id).unwrap();
    store.close().unwrap();
    n
}
fn world(a: bool, b: bool) -> Value {
    json!({"objects":{"novel":{"texture":"woven","mass":"heavy"},"target":{"texture":if a{"woven"}else{"smooth"},"mass":if b{"heavy"}else{"light"}},"other":{"texture":"woven","mass":null}}})
}
#[test]
fn continuous_acquisition_revision_and_cold_graph() {
    let tmp = Temp::new();
    let db = tmp.0.join("idea.grafeo");
    let q = "Does the novel have the same texture dax mass as the target?";
    let mut s = Store::open(&db).unwrap();
    s.observe_json("first", world(true, false)).unwrap();
    assert_eq!(s.ask("first", q).unwrap()["status"], "unknown_connector");
    s.close().unwrap();
    let n = teach(&db, "discover", false);
    assert!(n < 16);
    let mut s = Store::open(&db).unwrap();
    for a in [false, true] {
        for b in [false, true] {
            let id = format!("new-{a}-{b}");
            s.observe_json(&id, world(a, b)).unwrap();
            assert_eq!(s.ask(&id, q).unwrap()["answer"], a != b);
        }
    }
    let mut incomplete = world(true, true);
    incomplete["objects"]["target"]["mass"] = Value::Null;
    s.observe_json("partial", incomplete).unwrap();
    assert_eq!(
        s.ask("partial", q).unwrap()["status"],
        "unknown_observation"
    );
    assert!(s.observe_json("first", world(false, true)).is_err());
    assert_eq!(
        s.observe_json("first", world(true, false)).unwrap()["inserted"],
        0
    );
    assert_eq!(s.ask("first", q).unwrap()["answer"], true);
    assert!(s.activate("discover").is_err());
    assert!(
        s.explain("revision:dax:00000000").unwrap()["record"]["links"]["LEARNED_FROM"]
            == "inquiry:discover"
    );
    s.close().unwrap();
    // Contradict a uniquely learned program with an unused observation.
    let mut s = Store::open(&db).unwrap();
    let used = s.inspect()["types"]["IdeaFeedback"].as_u64().unwrap();
    let mut challenged = false;
    for i in 0..16 {
        let case = format!("case-{i:02}");
        let e = s
            .explain(&format!("inquiry:discover:experiment:{case}"))
            .unwrap()["record"]["value"]
            .clone();
        if s.feedback("discover", &case, !oracle(&e, false)).is_ok() {
            challenged = true;
            break;
        }
    }
    assert!(challenged);
    assert_eq!(s.inspect()["types"]["IdeaFeedback"], used + 1);
    assert_eq!(s.ask("first", q).unwrap()["status"], "program_challenged");
    s.close().unwrap();
    assert!(teach(&db, "revise", true) < 16);
    let s = Store::open(&db).unwrap();
    assert_eq!(s.ask("first", q).unwrap()["answer"], false);
    assert_eq!(
        s.explain("revision:dax:00000001").unwrap()["record"]["links"]["SUPERSEDES"],
        "revision:dax:00000000"
    );
    assert!(s.inspect()["types"]["IdeaEvidence"].is_null());
    s.close().unwrap();
}
#[test]
fn incomplete_or_unsupported_language_does_not_guess() {
    let tmp = Temp::new();
    let db = tmp.0.join("idea.grafeo");
    let mut s = Store::open(&db).unwrap();
    s.observe_json("partial", world(true, false)).unwrap();
    assert_eq!(
        s.ask("partial", "Will the office be occupied tomorrow?")
            .unwrap()["answer"],
        Value::Null
    );
    assert!(s.observe_json("bad:id", world(true, true)).is_err());
    assert!(s.invent("bad", "dax", "texture", "texture").is_err());
    assert!(
        s.start_json(
            "bad",
            "dax",
            json!([{"id":"x","question":"hello","objects":{}}])
        )
        .is_err()
    );
    s.close().unwrap();
}

/// Optional local replay of actual earlier research checkpoints. The input
/// files are intentionally not distributed with the source repository.
/// This is a regression, not fresh independent held-out evidence.
#[test]
#[ignore = "requires private Phase44/45 artifacts; run with IDEA_RESEARCH_ROOT"]
fn import_research_checkpoints() {
    let root = PathBuf::from(std::env::var("IDEA_RESEARCH_ROOT").unwrap());
    let load = |p: &str| -> Value {
        serde_json::from_slice(&std::fs::read(root.join(p)).unwrap()).unwrap()
    };
    let tmp = Temp::new();
    let db = tmp.0.join("idea.grafeo");
    let inputs = load("Phase45-preflight/held-pool.json");
    let gold = load("Phase45-preflight/held-gold.json");
    let mut s = Store::open(&db).unwrap();
    let data = s
        .import(
            &root.join("Phase45-preflight/memory"),
            &root.join("Phase44-preflight/memory-v2"),
        )
        .unwrap();
    assert_eq!(data["inserted"], 3177);
    assert_eq!(data["category_proposals"], 165);
    assert_eq!(
        s.import(
            &root.join("Phase45-preflight/memory"),
            &root.join("Phase44-preflight/memory-v2")
        )
        .unwrap()["inserted"],
        0
    );
    s.close().unwrap();
    let mut s = Store::open(&db).unwrap();
    for (i, o) in inputs.as_array().unwrap().iter().enumerate() {
        let id = format!("coord-{i}");
        s.observe_json(&id, json!({"objects":o["objects"]}))
            .unwrap();
        let reply = s.ask(&id, o["question"].as_str().unwrap()).unwrap();
        assert_eq!(
            reply["answer"],
            gold[o["id"].as_str().unwrap()]["answer"],
            "{}",
            o["id"]
        );
        if !reply["answer"].is_null() {
            assert_eq!(reply["program"], gold[o["id"].as_str().unwrap()]["rule"]);
        }
    }
    let scene_data = load("Phase44-preflight/strict-val.json");
    let expected = load("Phase44-preflight/test-report.json");
    let details = expected["details"].as_array().unwrap();
    let mut answered = 0;
    for (i, r) in details.iter().enumerate().step_by(101) {
        let id = format!("grounded-{i}");
        s.observe_json(&id,json!({"scene":scene_data["scenes"][r["scene"].as_str().unwrap()],"complete_scene":true})).unwrap();
        let reply = s.ask(&id, r["question"].as_str().unwrap()).unwrap();
        assert_eq!(reply["answer"], r["prediction"], "{}", r["id"]);
        if !reply["answer"].is_null() {
            answered += 1;
        }
    }
    s.close().unwrap();
    let s = Store::open(&db).unwrap();
    assert_eq!(s.inspect()["types"]["IdeaWorld"], 1137);
    assert!(s.explain("operator:and").is_ok());
    s.close().unwrap();
    println!(
        "1004 coordination and 133 grounded earlier regression cases reproduced; {answered} grounded answers"
    );
}

#[test]
fn local_service_recovers_after_bad_request() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let tmp = Temp::new();
    let db = tmp.0.join("idea.grafeo");
    let mut proc = Command::new(env!("CARGO_BIN_EXE_idea"))
        .arg(db)
        .arg("serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = proc.stdin.take().unwrap();
    writeln!(input,"{{\"op\":\"inspect\"}}\n{{not json\n{{\"op\":\"invent\",\"id\":\"test\",\"connector\":\"zor\",\"attribute1\":\"color\",\"attribute2\":\"size\"}}\n{{\"op\":\"next\",\"id\":\"test\"}}").unwrap();
    drop(input);
    let output = proc.wait_with_output().unwrap();
    assert!(output.status.success());
    let rows: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["ok"], true);
    assert_eq!(rows[1]["ok"], false);
    assert_eq!(rows[2]["ok"], true);
    assert_eq!(
        rows[3]["result"]["experiment"],
        rows[2]["result"]["experiment"]
    );
}

#[test]
fn incomplete_commit_is_invisible_and_bad_edge_is_detected() {
    use grafeo::{GrafeoDB, NodeId, Value as V};
    let tmp = Temp::new();
    let db = tmp.0.join("idea.grafeo");
    {
        let mut s = Store::open(&db).unwrap();
        s.observe_json("first", world(true, false)).unwrap();
        s.close().unwrap();
    }
    let initial = Store::open(&db).unwrap();
    let count = initial.inspect()["records"].clone();
    initial.close().unwrap();
    {
        // Simulate process interruption before the final commit edge.
        let d = GrafeoDB::open(&db).unwrap();
        let b = d
            .create_node_with_props(&["IdeaBatch"], [("digest", V::from("unfinished"))])
            .unwrap();
        let n = d
            .create_node_with_props(
                &["IdeaRecord"],
                [
                    ("key", V::from("uncommitted")),
                    ("payload", V::from("invalid")),
                ],
            )
            .unwrap();
        d.create_edge(b, n, "CONTAINS").unwrap();
        d.close().unwrap();
    }
    let reopened = Store::open(&db).unwrap();
    assert_eq!(reopened.inspect()["records"], count);
    assert!(reopened.explain("uncommitted").is_err());
    reopened.close().unwrap();
    {
        // Add an unrecorded relationship from a committed node. The
        // physical graph checker must reject rather than silently accept.
        let d = GrafeoDB::open(&db).unwrap();
        let s = d.session();
        let rows = s
            .execute("MATCH (n:IdeaWorld) RETURN id(n)")
            .unwrap()
            .into_rows();
        let id = NodeId(rows[0][0].as_int64().unwrap() as u64);
        drop(s);
        d.create_edge(id, id, "UNRECORDED").unwrap();
        d.close().unwrap();
    }
    assert!(Store::open(&db).is_err());
}

#[test]
fn learns_quantifier_scope_using_previously_acquired_connective() {
    let tmp = Temp::new();
    let db = tmp.0.join("idea.grafeo");
    let mut s = Store::open(&db).unwrap();
    // Independently teach inclusive OR; the scope learner cannot use an
    // operator unless it has an active program grounded in evidence.
    let mut step = s.invent("learn-or", "or", "texture", "mass").unwrap();
    while step["status"] == "ask" {
        let e = &step["experiment"];
        let o = &e["objects"];
        let a = o["subject"]["texture"] == o["reference"]["texture"];
        let b = o["subject"]["mass"] == o["reference"]["mass"];
        step = s
            .feedback("learn-or", e["id"].as_str().unwrap(), a || b)
            .unwrap();
    }
    assert_eq!(step["status"], "learned");
    s.activate("learn-or").unwrap();
    let test_world = |bits: u8| {
        let mut objects = serde_json::Map::new();
        for (i, key) in ["a", "b"].iter().enumerate() {
            objects.insert(
                key.to_string(),
                json!({
                    "hue":"green","form":"pyramid",
                    "finish":if bits&(1<<(i*2))!=0{"polished"}else{"rough"},
                    "weight":if bits&(1<<(i*2+1))!=0{"light"}else{"heavy"}
                }),
            );
        }
        objects.insert(
            "outside".into(),
            json!({"hue":"purple","form":"ball","finish":"polished","weight":"light"}),
        );
        json!({"objects":objects,"complete_objects":true})
    };
    let q1 = "Is every green pyramid polished or light?";
    let q2 = "Is every green pyramid polished or is every green pyramid light?";
    s.observe_json("split", test_world(9)).unwrap();
    // Both readings possible, truth differs.
    let pre = s.ask("split", q1).unwrap();
    assert_eq!(pre["status"], "scope_ambiguous_or_unknown");
    assert_eq!(pre["readings"], json!([true, false]));
    assert_eq!(s.ask("split", q2).unwrap()["answer"], Value::Null);
    let mut lesson = s.scope_invent("scope-or", "or").unwrap();
    s.close().unwrap();
    let mut turns = 0;
    while lesson["status"] == "ask" {
        let e = &lesson["experiment"];
        let o = &e["objects"];
        let one = (o["one"]["material"] == "metal", o["one"]["size"] == "small");
        let two = (o["two"]["material"] == "metal", o["two"]["size"] == "small");
        let repeated = e["question"].as_str().unwrap().matches("is every").count() > 0;
        // The first "Is every" is capitalized, so the lowercase second
        // occurrence marks the repeated-frame input only.
        let answer = if repeated {
            (one.0 && two.0) || (one.1 && two.1)
        } else {
            (one.0 || one.1) && (two.0 || two.1)
        };
        let mut s = Store::open(&db).unwrap();
        lesson = s
            .scope_feedback("scope-or", e["id"].as_str().unwrap(), answer)
            .unwrap();
        s.close().unwrap();
        turns += 1;
        assert!(turns <= 4);
    }
    assert_eq!(turns, 2);
    assert_eq!(lesson["status"], "learned");
    let mut s = Store::open(&db).unwrap();
    s.scope_activate("scope-or").unwrap();
    for bits in 0..16 {
        let id = format!("new-scope-{bits}");
        s.observe_json(&id, test_world(bits)).unwrap();
        let (a, b, c, d) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, bits & 8 != 0);
        let x = s.ask(&id, q1).unwrap();
        let y = s.ask(&id, q2).unwrap();
        assert_eq!(x["answer"], (a || b) && (c || d));
        assert_eq!(y["answer"], (a && c) || (b && d));
        assert_eq!(x["policies"], json!(["PredicateScope"]));
        assert_eq!(y["policies"], json!(["PropositionScope"]));
        assert!(x["programs"][0]["All"].is_object());
        assert!(y["programs"][0]["Join"].is_object());
    }
    let mut missing = test_world(8);
    missing["objects"]["a"]["finish"] = Value::Null;
    s.observe_json("scope-partial", missing).unwrap();
    assert_eq!(
        s.ask("scope-partial", q1).unwrap()["status"],
        "unknown_observation"
    );
    let mut unbounded = test_world(9);
    unbounded["complete_objects"] = json!(false);
    s.observe_json("scope-incomplete", unbounded).unwrap();
    assert_eq!(
        s.ask("scope-incomplete", q1).unwrap()["status"],
        "incomplete_entity_inventory"
    );
    assert_eq!(
        s.ask("split", "Is every green pyramid transparent or light?")
            .unwrap()["status"],
        "unknown_or_ambiguous_lexical_grounding"
    );
    assert!(
        s.explain("scope-program:or:00000000").unwrap()["record"]["links"]["USES_OPERATOR"]
            == "revision:or:00000000"
    );
    s.close().unwrap();
    let s = Store::open(&db).unwrap();
    assert_eq!(s.ask("split", q1).unwrap()["answer"], true);
    assert_eq!(s.ask("split", q2).unwrap()["answer"], false);
    s.close().unwrap();
    // An independently contradictory answer to a remaining experiment
    // invalidates the previously activated grammar policy.
    let mut s = Store::open(&db).unwrap();
    let evidence = s
        .explain("scope-inquiry:scope-or:experiment:single-00")
        .unwrap();
    assert!(evidence["record"]["value"]["objects"].is_object());
    assert_eq!(
        s.scope_feedback("scope-or", "single-00", true).unwrap()["status"],
        "contradicted"
    );
    assert_eq!(
        s.ask("split", q1).unwrap()["status"],
        "scope_program_challenged_or_stale"
    );
    s.close().unwrap();
}
