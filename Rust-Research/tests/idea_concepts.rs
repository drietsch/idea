use research_engine::idea::Store;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "idea-concepts-{}-{}",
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
fn teach(
    s: &mut Store,
    id: &str,
    label: &str,
    world: &str,
    oracle: impl Fn(&Value) -> bool,
) -> Value {
    let mut step = s.concept_start(id, label, world).unwrap();
    let mut n = 0;
    while step["status"] == "ask" {
        let e = &step["experiment"];
        step = s
            .concept_feedback(
                id,
                e["world"].as_str().unwrap(),
                e["entity"].as_str().unwrap(),
                oracle(&e["facts"]),
                true,
            )
            .unwrap();
        n += 1;
        assert!(n <= 12);
    }
    step
}
#[test]
fn contradiction_invalidates_certificate_and_new_lesson_revises_definition() {
    let tmp = Temp::new();
    let path = tmp.0.join("idea.grafeo");
    let mut s = Store::open(&path).unwrap();
    s.observe_json("training",json!({"objects":{
  "one":{"a":"no","b":"no"},"two":{"a":"no","b":"yes"},"three":{"a":"yes","b":"no"},"four":{"a":"yes","b":"yes"}
 }})).unwrap();
    assert_eq!(
        teach(&mut s, "alpha-lesson", "alpha", "training", |f| f["a"]
            == "yes")["status"],
        "learned"
    );
    s.concept_activate("alpha-lesson").unwrap();
    assert_eq!(
        teach(&mut s, "beta-lesson", "beta", "training", |f| f["a"]
            == "yes"
            && f["b"] == "yes")["status"],
        "learned"
    );
    s.concept_activate("beta-lesson").unwrap();
    let implication = s.concept_relation("beta", "alpha").unwrap();
    assert_eq!(implication["answer"], true);
    let certificate = implication["provenance"].as_str().unwrap().to_owned();
    s.close().unwrap();
    let mut s = Store::open(&path).unwrap();
    assert_eq!(s.concept_relation("beta", "alpha").unwrap()["answer"], true);
    s.observe_json("counter", json!({"objects":{"novel":{"a":"no","b":"yes"}}}))
        .unwrap();
    assert_eq!(
        s.concept_member("counter", "novel", "beta").unwrap()["answer"],
        false
    );
    let bad = s
        .concept_feedback("beta-lesson", "counter", "novel", true, true)
        .unwrap();
    assert_eq!(bad["status"], "contradicted");
    assert_eq!(
        s.concept_relation("beta", "alpha").unwrap()["status"],
        "unknown_or_challenged_concept"
    );
    assert!(s.concept_member("counter", "novel", "beta").unwrap()["answer"].is_null());
    assert!(s.explain(&certificate).is_ok());
    assert_eq!(
        teach(&mut s, "beta-revision", "beta", "training", |f| f["b"]
            == "yes")["status"],
        "learned"
    );
    s.concept_activate("beta-revision").unwrap();
    s.close().unwrap();
    let s = Store::open(&path).unwrap();
    assert_eq!(
        s.concept_member("counter", "novel", "beta").unwrap()["answer"],
        true
    );
    assert_eq!(
        s.concept_relation("beta", "alpha").unwrap()["status"],
        "not_entailed_by_learned_definitions"
    );
    assert_eq!(
        s.explain("concept-program:beta:00000001").unwrap()["record"]["links"]["SUPERSEDES"],
        "concept-program:beta:00000000"
    );
    s.close().unwrap();
}
#[test]
fn correlated_features_cannot_identify_a_unique_concept() {
    let tmp = Temp::new();
    let path = tmp.0.join("idea.grafeo");
    let mut s = Store::open(&path).unwrap();
    s.observe_json(
        "correlated",
        json!({"objects":{"one":{"a":"no","b":"no"},"two":{"a":"yes","b":"yes"}}}),
    )
    .unwrap();
    let step = teach(&mut s, "ambiguous", "ambiguous", "correlated", |f| {
        f["a"] == "yes"
    });
    assert_eq!(step["status"], "ambiguous_or_insufficient");
    assert!(step["candidate_count"].as_u64().unwrap() > 1);
    assert!(s.concept_activate("ambiguous").is_err());
    assert_eq!(
        s.concept_member("correlated", "two", "ambiguous").unwrap()["status"],
        "unknown_concept"
    );
    s.close().unwrap();
}
