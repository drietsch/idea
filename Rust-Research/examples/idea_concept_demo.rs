//! Controlled A3 acquisition and independent behavioral diagnostics.
//! The teacher is outside the engine. A label-specific answer is sent
//! only after a learner asks for an observation; held data are generated
//! after acquisition. Run on a disposable or explicitly chosen database.
use research_engine::idea::{Res, Store};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};
const LABELS: [&str; 7] = [
    "building",
    "house",
    "cabin",
    "office",
    "small house",
    "small office",
    "small structure",
];
fn facts(enclosed: &str, use_: &str, material: &str, area: i64, color: &str) -> Value {
    json!({"enclosure":enclosed,"purpose":use_,"material":material,"area":area.to_string(),"color":color})
}
fn training() -> Value {
    let mut objects = serde_json::Map::new();
    let mut i = 0;
    for enclosed in ["no", "yes"] {
        for use_ in ["other", "home", "work"] {
            for material in ["brick", "timber"] {
                for area in [30, 60, 90, 120, 180] {
                    for color in ["amber", "blue"] {
                        objects.insert(
                            format!("learn-{i:03}"),
                            facts(enclosed, use_, material, area, color),
                        );
                        i += 1;
                    }
                }
            }
        }
    }
    json!({"objects":objects,"complete_objects":true})
}
// Separate synthetic observation oracle: no generated program is
// passed into this function.
fn teacher(label: &str, f: &Value) -> bool {
    let building = f["enclosure"] == "yes";
    let house = building && f["purpose"] == "home";
    let office = building && f["purpose"] == "work";
    let size = f["area"].as_str().unwrap().parse::<i64>().unwrap();
    match label {
        "building" => building,
        "house" => house,
        "cabin" => house && f["material"] == "timber",
        "office" => office,
        "small house" => house && size <= 60,
        "small office" => office && size <= 120,
        "small structure" => building && size <= 120,
        _ => panic!("teacher has no such label"),
    }
}
fn teach(
    s: &mut Store,
    id: &str,
    label: &str,
    world: &str,
    active: bool,
    transcript: &mut Vec<Value>,
) -> Res<Value> {
    let mut step = s.concept_start(id, label, world)?;
    if !active {
        step = s.concept_next(id, false)?
    }
    let mut count = 0;
    while step["status"] == "ask" {
        let e = step["experiment"].clone();
        let answer = teacher(label, &e["facts"]);
        transcript.push(json!({"lesson":id,"asked":e,"answer":answer,"before":step["candidate_count"],"active":active}));
        step = s.concept_feedback(
            id,
            e["world"].as_str().unwrap(),
            e["entity"].as_str().unwrap(),
            answer,
            active,
        )?;
        count += 1;
        if count > 120 {
            return Err("training did not terminate".into());
        }
    }
    if step["status"] != "learned" {
        return Err(format!("lesson unresolved {label} {step}").into());
    }
    Ok(step)
}
fn main() -> Res<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let db = args.get(0).ok_or("database path")?;
    let out = args.get(1).ok_or("result path")?;
    let mut s = Store::open(Path::new(db))?;
    let true_world = training();
    s.observe_json("a3-training", true_world.clone())?;
    let mut report = vec![];
    let mut transcript = vec![];
    for (i, label) in LABELS.iter().enumerate() {
        let active = teach(
            &mut s,
            &format!("a3-active-{i}"),
            label,
            "a3-training",
            true,
            &mut transcript,
        )?;
        let passive = teach(
            &mut s,
            &format!("a3-passive-{i}"),
            label,
            "a3-training",
            false,
            &mut transcript,
        )?;
        assert_eq!(active["definition"], passive["definition"]);
        let activated = s.concept_activate(&format!("a3-active-{i}"))?;
        println!(
            "{label}: active {} passive {}, definition {}",
            active["feedback_count"], passive["feedback_count"], active["definition"]
        );
        report
            .push(json!({"label":label,"active":active,"passive":passive,"activation":activated}));
    }
    s.close()?;
    // Independent held diagnostic generated after learning. New IDs and
    // color value, new numeric values either side of observed cutpoints,
    // explicit boundary controls. No held entity was in the candidate pool.
    let mut held = serde_json::Map::new();
    let mut i = 0;
    for enclosed in ["no", "yes"] {
        for use_ in ["other", "home", "work"] {
            for material in ["brick", "timber"] {
                for area in [15, 59, 60, 61, 119, 120, 121, 201] {
                    held.insert(
                        format!("unseen-{i:03}"),
                        facts(enclosed, use_, material, area, "violet"),
                    );
                    i += 1;
                }
            }
        }
    }
    let mut s = Store::open(Path::new(db))?;
    s.observe_json("a3-held", json!({"objects":held,"complete_objects":true}))?;
    let mut checks = vec![];
    for (entity, f) in &held {
        for label in LABELS {
            let expected = teacher(label, f);
            let got = s.concept_member("a3-held", entity, label)?;
            assert_eq!(got["answer"], expected, "{entity} {label}");
            checks.push(
                json!({"entity":entity,"label":label,"expected":expected,"actual":got["answer"]}),
            );
        }
    }
    let relations = [
        ("cabin", "house", true),
        ("house", "building", true),
        ("cabin", "building", true),
        ("office", "building", true),
        ("small house", "house", true),
        ("small office", "office", true),
        ("small house", "small structure", true),
        ("small office", "small structure", true),
        ("building", "house", false),
        ("house", "cabin", false),
        ("small office", "small house", false),
    ];
    let mut edges = vec![];
    for (child, parent, yes) in relations {
        let r = s.concept_relation(child, parent)?;
        if yes {
            assert_eq!(r["answer"], true);
            assert_eq!(r["status"], "conditional_implication")
        } else {
            assert!(r["answer"].is_null());
            assert_eq!(r["status"], "not_entailed_by_learned_definitions")
        }
        // Check each learned structural implication on every complete held configuration
        // with the independent teacher rather than interpreting the engine certificate.
        if yes {
            assert!(
                held.values()
                    .all(|f| !teacher(child, f) || teacher(parent, f))
            )
        }
        edges.push(r);
    }
    // Unknown property must not turn into a false learned membership.
    s.observe_json(
        "a3-unavailable",
        json!({"objects":{
         "partial":{"enclosure":"yes","purpose":"home","material":null,"area":null},
         "refuted":{"enclosure":"no","purpose":"home","material":null,"area":null},
         "size":{"enclosure":"yes","purpose":"work","material":"timber","area":"100"}
        }}),
    )?;
    let tests = [
        ("partial", "Is the partial a cabin?", Value::Null),
        ("partial", "Is the partial a house?", json!(true)),
        ("partial", "Is the partial a small house?", Value::Null),
        ("refuted", "Is the refuted a cabin?", json!(false)),
        ("size", "Is the size a small office?", json!(true)),
        ("size", "Is the size a small house?", json!(false)),
        ("size", "Is every cabin a house?", json!(true)),
        ("partial", "Is a house a cabin?", Value::Null),
        ("partial", "Is the missing a cabin?", Value::Null),
    ];
    let mut language = vec![];
    for (_, q, expected) in tests {
        let got = s.ask("a3-unavailable", q)?;
        assert_eq!(got["answer"], expected, "{q}");
        language.push(json!({"question":q,"expected":expected,"actual":got}));
    }
    if let Some(dir) = args.get(2) {
        let meta = s.wordnet_register(Path::new(dir))?;
        assert_eq!(meta["prior"]["synsets"], 117659);
        let candidate = s.wordnet_candidates(Path::new(dir), "cabin", "house")?;
        assert_eq!(candidate["status"], "lexical_prior_only");
        assert!(candidate["answer"].is_null());
        // A dictionary entry does not spontaneously become an acquired class.
        let absent = s.concept_relation("dog", "animal")?;
        assert!(absent["answer"].is_null());
        fs::write(
            format!("{out}.wordnet.json"),
            serde_json::to_string_pretty(
                &json!({"registration":meta,"proposal":candidate,"unlearned_relation":absent}),
            )?,
        )?;
    }
    let memory = s.inspect();
    s.close()?;
    // Preserve exact controlled synthetic exposure, not raw external corpora.
    let mut counts = BTreeMap::new();
    counts.insert("held_memberships", checks.len());
    counts.insert("language_cases", language.len());
    counts.insert("relation_cases", edges.len());
    fs::write(
        out,
        serde_json::to_string_pretty(
            &json!({"counts":counts,"lessons":report,"training_feedback":transcript,"training_world":true_world,"held_world":{"objects":held},"held_results":checks,"relations":edges,"language":language,"memory":memory}),
        )?,
    )?;
    println!("PASS {counts:?}; persisted graph {memory}");
    Ok(())
}
