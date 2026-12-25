//! Grounded acquisition of executable class definitions, versioned logical
//! implications and context-sensitive numeric cutpoints. No label-specific
//! rule, lexical lookup or neural parameter is used by the learner.
use super::{Book, Record, Res, Store, rec, valid_id};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

type Facts = BTreeMap<String, Option<String>>;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
enum Atom {
    Eq { field: String, value: String },
    AtMost { field: String, bound: i64 },
    Greater { field: String, bound: i64 },
}
type Definition = Vec<Atom>;
impl Atom {
    fn field(&self) -> &str {
        match self {
            Self::Eq { field, .. } | Self::AtMost { field, .. } | Self::Greater { field, .. } => {
                field
            }
        }
    }
    fn evaluate(&self, facts: &Facts) -> Option<bool> {
        let v = facts.get(self.field())?.as_ref()?;
        Some(match self {
            Self::Eq { value, .. } => value == v,
            Self::AtMost { bound, .. } => v.parse::<i64>().ok()? <= *bound,
            Self::Greater { bound, .. } => v.parse::<i64>().ok()? > *bound,
        })
    }
    fn entails(&self, target: &Self) -> bool {
        if self.field() != target.field() {
            return false;
        }
        match (self, target) {
            (Self::Eq { value: a, .. }, Self::Eq { value: b, .. }) => a == b,
            (Self::AtMost { bound: a, .. }, Self::AtMost { bound: b, .. }) => a <= b,
            (Self::Greater { bound: a, .. }, Self::Greater { bound: b, .. }) => a >= b,
            _ => false,
        }
    }
}
fn evaluate(p: &Definition, facts: &Facts) -> Option<bool> {
    let mut unknown = false;
    for a in p {
        match a.evaluate(facts) {
            Some(false) => return Some(false),
            None => unknown = true,
            Some(true) => {}
        }
    }
    if unknown { None } else { Some(true) }
}
fn certificate(child: &Definition, parent: &Definition) -> Option<Vec<(Atom, Atom)>> {
    parent
        .iter()
        .map(|p| {
            child
                .iter()
                .find(|c| c.entails(p))
                .map(|c| (c.clone(), p.clone()))
        })
        .collect()
}
fn hypotheses(objects: &BTreeMap<String, Facts>) -> Res<Vec<Definition>> {
    if objects.is_empty() || objects.len() > 2048 {
        return Err("concept lesson requires 1..2048 observed entities".into());
    }
    let mut columns: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for f in objects.values() {
        for (k, v) in f {
            if let Some(v) = v {
                columns.entry(k.clone()).or_default().insert(v.clone());
            }
        }
    }
    if columns.len() > 16 {
        return Err("concept lesson supports at most 16 observed fields".into());
    }
    let mut groups = Vec::new();
    for (field, values) in columns {
        if values.len() > 32 {
            return Err(
                "concept lesson supports at most 32 distinct known values per field".into(),
            );
        }
        let numeric: Option<BTreeSet<i64>> = values.iter().map(|v| v.parse::<i64>().ok()).collect();
        let atoms = if let Some(n) = numeric {
            // Adjacent observed integer values define distinguishable cuts.
            let high = n.iter().next_back().copied();
            n.into_iter()
                .filter(|x| Some(*x) != high)
                .flat_map(|x| {
                    [
                        Atom::AtMost {
                            field: field.clone(),
                            bound: x,
                        },
                        Atom::Greater {
                            field: field.clone(),
                            bound: x,
                        },
                    ]
                })
                .collect::<Vec<_>>()
        } else {
            values
                .into_iter()
                .map(|value| Atom::Eq {
                    field: field.clone(),
                    value,
                })
                .collect()
        };
        if !atoms.is_empty() {
            groups.push(atoms)
        }
    }
    fn expand(
        groups: &[Vec<Atom>],
        i: usize,
        p: &mut Definition,
        out: &mut Vec<Definition>,
    ) -> Res<()> {
        if out.len() >= 20000 {
            return Err("candidate budget exceeded".into());
        }
        out.push(p.clone());
        if p.len() == 3 {
            return Ok(());
        }
        for g in i..groups.len() {
            for a in &groups[g] {
                p.push(a.clone());
                expand(groups, g + 1, p, out)?;
                p.pop();
            }
        }
        Ok(())
    }
    let mut out = vec![];
    expand(&groups, 0, &mut vec![], &mut out)?;
    Ok(out)
}
fn normalize_label(s: &str) -> Res<String> {
    let label = s
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ");
    valid_id(&label)?;
    if !label
        .chars()
        .all(|c| c.is_alphanumeric() || c == ' ' || c == '-' || c == '_')
    {
        return Err("unsupported concept label".into());
    }
    Ok(label)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Lesson {
    label: String,
    world: String,
    candidates: Vec<Definition>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Feedback {
    world: String,
    entity: String,
    answer: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Active {
    label: String,
    inquiry: String,
    version: usize,
    definition: Definition,
}
impl Store {
    pub fn concept_start(&mut self, id: &str, label: &str, world: &str) -> Res<Value> {
        valid_id(id)?;
        valid_id(world)?;
        let label = normalize_label(label)?;
        let key = format!("concept-inquiry:{id}");
        if self.book.contains_key(&key) {
            return Err("concept lesson already exists".into());
        }
        let w = self.world(world)?;
        let candidates = hypotheses(&w.objects)?;
        let lesson = Lesson {
            label,
            world: world.into(),
            candidates,
        };
        let link = format!("world:{world}");
        let mut b = Book::new();
        b.insert(
            key,
            rec(
                "IdeaConceptInquiry",
                json!(lesson),
                &[("GROUNDED_IN", &link)],
            ),
        );
        self.append(b)?;
        self.concept_next(id, true)
    }
    fn concept_data(&self, id: &str) -> Res<(Lesson, Vec<Feedback>)> {
        let key = format!("concept-inquiry:{id}");
        let l: Lesson = serde_json::from_value(
            self.book
                .get(&key)
                .ok_or("unknown concept lesson")?
                .value
                .clone(),
        )?;
        let mut f = vec![];
        for r in self.book.values().filter(|r| {
            r.kind == "IdeaConceptFeedback" && r.links.get("IN_CONCEPT_INQUIRY") == Some(&key)
        }) {
            f.push(serde_json::from_value(r.value.clone())?)
        }
        Ok((l, f))
    }
    fn concept_candidates(&self, id: &str) -> Res<(Lesson, Vec<Feedback>, Vec<Definition>, bool)> {
        let (l, fb) = self.concept_data(id)?;
        let mut facts = Vec::with_capacity(fb.len());
        let mut cache = BTreeMap::new();
        for f in &fb {
            if !cache.contains_key(&f.world) {
                cache.insert(f.world.clone(), self.world(&f.world)?.objects);
            }
            facts.push((
                cache[&f.world]
                    .get(&f.entity)
                    .ok_or("feedback entity no longer in immutable world")?
                    .clone(),
                f.answer,
            ));
        }
        let remaining: Vec<_> = l
            .candidates
            .iter()
            .filter(|p| {
                facts
                    .iter()
                    .all(|(f, a)| evaluate(p, f).is_none_or(|x| x == *a))
            })
            .cloned()
            .collect();
        let licensed = remaining.len() == 1
            && fb.iter().any(|f| f.answer)
            && facts
                .iter()
                .all(|(f, a)| evaluate(&remaining[0], f) == Some(*a));
        Ok((l, fb, remaining, licensed))
    }
    pub fn concept_next(&self, id: &str, active: bool) -> Res<Value> {
        let (l, fb, r, licensed) = self.concept_candidates(id)?;
        let w = self.world(&l.world)?;
        let used: BTreeSet<_> = fb
            .iter()
            .filter(|f| f.world == l.world)
            .map(|f| f.entity.clone())
            .collect();
        let mut best: Option<((usize, usize), String, usize, usize, usize)> = None;
        if !licensed && !r.is_empty() {
            for (entity, facts) in &w.objects {
                if used.contains(entity) {
                    continue;
                }
                let mut yes = 0;
                let mut no = 0;
                let mut unknown = 0;
                for p in &r {
                    match evaluate(p, facts) {
                        Some(true) => yes += 1,
                        Some(false) => no += 1,
                        None => unknown += 1,
                    }
                }
                let score = (yes.min(no), yes + no);
                if !active {
                    best = Some((score, entity.clone(), yes, no, unknown));
                    break;
                }
                // An undetermined sole candidate may still need a positive exact
                // witness. Otherwise ask only a discriminating question.
                if score.0 == 0 && !(r.len() == 1 && yes == 1 && !fb.iter().any(|f| f.answer)) {
                    continue;
                }
                if best.as_ref().is_none_or(|(b, ..)| score > *b) {
                    best = Some((score, entity.clone(), yes, no, unknown))
                }
            }
        }
        let status = if r.is_empty() {
            "contradicted"
        } else if licensed {
            "learned"
        } else if best.is_some() {
            "ask"
        } else {
            "ambiguous_or_insufficient"
        };
        let question=best.map(|(_,entity,yes,no,unknown)|json!({"world":l.world,"entity":entity,"facts":w.objects[&entity],"candidate_true":yes,"candidate_false":no,"candidate_unknown":unknown}));
        Ok(
            json!({"inquiry":id,"label":l.label,"status":status,"candidate_count":r.len(),"initial_candidates":l.candidates.len(),"feedback_count":fb.len(),"experiment":question,"definition":if licensed{Some(&r[0])}else{None}}),
        )
    }
    /// Feedback can come from an observed training entity or a novel
    /// immutable observation. It is an external label, never self-approval.
    pub fn concept_feedback(
        &mut self,
        id: &str,
        world: &str,
        entity: &str,
        answer: bool,
        active: bool,
    ) -> Res<Value> {
        valid_id(world)?;
        valid_id(entity)?;
        let (_, fb) = self.concept_data(id)?;
        if !self.world(world)?.objects.contains_key(entity) {
            return Err("unknown feedback entity".into());
        }
        if fb.iter().any(|f| f.world == world && f.entity == entity) {
            return Err("feedback already recorded for immutable entity".into());
        }
        let key = format!("concept-inquiry:{id}");
        let target = format!("world:{world}:entity:{entity}");
        let mut b = Book::new();
        b.insert(
            format!("{key}:feedback:{world}:{entity}"),
            rec(
                "IdeaConceptFeedback",
                json!(Feedback {
                    world: world.into(),
                    entity: entity.into(),
                    answer
                }),
                &[
                    ("IN_CONCEPT_INQUIRY", &key),
                    ("LABELS_OBSERVATION", &target),
                ],
            ),
        );
        self.append(b)?;
        self.concept_next(id, active)
    }
    fn latest_concept(&self, label: &str) -> Option<(&String, &Record)> {
        self.book
            .iter()
            .filter(|(_, r)| r.kind == "IdeaConceptProgram" && r.value["label"] == label)
            .max_by_key(|(_, r)| r.value["version"].as_u64().unwrap_or(0))
    }
    fn resolved_concept(&self, label: &str) -> Res<Option<(String, Active)>> {
        let Some((key, r)) = self.latest_concept(label) else {
            return Ok(None);
        };
        let a: Active = serde_json::from_value(r.value.clone())?;
        let (_, _, current, licensed) = self.concept_candidates(&a.inquiry)?;
        if !licensed || current[0] != a.definition {
            return Ok(None);
        }
        Ok(Some((key.clone(), a)))
    }
    pub fn concept_activate(&mut self, id: &str) -> Res<Value> {
        let (l, _, r, licensed) = self.concept_candidates(id)?;
        if !licensed {
            return Err("concept definition is not uniquely evidenced".into());
        }
        if self
            .book
            .values()
            .any(|p| p.kind == "IdeaConceptProgram" && p.value["inquiry"] == id)
        {
            return Err("concept lesson already activated".into());
        }
        let prior = self.latest_concept(&l.label).map(|(k, r)| {
            (
                k.clone(),
                r.value["version"].as_u64().unwrap_or(0) as usize + 1,
            )
        });
        let version = prior.as_ref().map(|(_, n)| *n).unwrap_or(0);
        let key = format!("concept-program:{}:{version:08}", l.label);
        let inquiry = format!("concept-inquiry:{id}");
        let a = Active {
            label: l.label.clone(),
            inquiry: id.into(),
            version,
            definition: r[0].clone(),
        };
        let mut links = vec![("LEARNED_FROM", inquiry.as_str())];
        if let Some((p, _)) = &prior {
            links.push(("SUPERSEDES", p))
        }
        let mut b = Book::new();
        b.insert(key.clone(), rec("IdeaConceptProgram", json!(a), &links));
        let labels: BTreeSet<_> = self
            .book
            .values()
            .filter(|p| p.kind == "IdeaConceptProgram")
            .filter_map(|p| p.value["label"].as_str())
            .filter(|s| *s != l.label)
            .map(str::to_owned)
            .collect();
        let mut new_edges = 0;
        for other in labels {
            if let Some((other_key, o)) = self.resolved_concept(&other)? {
                for (child, c, parent, p) in
                    [(&key, &a, &other_key, &o), (&other_key, &o, &key, &a)]
                {
                    if let Some(cert) = certificate(&c.definition, &p.definition) {
                        let edge = format!("concept-implication:{}", super::sha(&(child, parent))?);
                        b.insert(edge,rec("IdeaConceptImplication",json!({"child":c.label,"parent":p.label,"certificate":cert,"logic":"conjunction_atom_implication","conditional":true}),&[("CHILD_PROGRAM",child),("PARENT_PROGRAM",parent)]));
                        new_edges += 1;
                    }
                }
            }
        }
        self.append(b)?;
        Ok(json!({"activated":key,"definition":a.definition,"new_conditional_edges":new_edges}))
    }
    pub fn concept_member(&self, world: &str, entity: &str, label: &str) -> Res<Value> {
        let label = normalize_label(label)?;
        let w = self.world(world)?;
        let Some(facts) = w.objects.get(entity) else {
            return Ok(
                json!({"answer":null,"status":"unknown_entity","label":label,"entity":entity}),
            );
        };
        let Some((key, a)) = self.resolved_concept(&label)? else {
            return Ok(
                json!({"answer":null,"status":if self.latest_concept(&label).is_some(){"concept_challenged"}else{"unknown_concept"},"label":label}),
            );
        };
        let answer = evaluate(&a.definition, facts);
        Ok(
            json!({"answer":answer,"status":if answer.is_some(){"answered_within_learned_model"}else{"unknown_observation"},"label":label,"definition":a.definition,"provenance":key,"conditional":true}),
        )
    }
    pub fn concept_relation(&self, child: &str, parent: &str) -> Res<Value> {
        let child = normalize_label(child)?;
        let parent = normalize_label(parent)?;
        let Some((ck, c)) = self.resolved_concept(&child)? else {
            return Ok(
                json!({"answer":null,"status":"unknown_or_challenged_concept","label":child}),
            );
        };
        let Some((pk, p)) = self.resolved_concept(&parent)? else {
            return Ok(
                json!({"answer":null,"status":"unknown_or_challenged_concept","label":parent}),
            );
        };
        let Some(cert) = certificate(&c.definition, &p.definition) else {
            return Ok(
                json!({"answer":null,"status":"not_entailed_by_learned_definitions","child":child,"parent":parent,"conditional":true}),
            );
        };
        let edge = format!("concept-implication:{}", super::sha(&(&ck, &pk))?);
        if ck != pk {
            let r = self
                .book
                .get(&edge)
                .ok_or("missing committed implication certificate")?;
            if r.value["certificate"] != json!(cert)
                || r.links.get("CHILD_PROGRAM") != Some(&ck)
                || r.links.get("PARENT_PROGRAM") != Some(&pk)
            {
                return Err("invalid implication certificate".into());
            }
        }
        Ok(
            json!({"answer":true,"status":"conditional_implication","child":child,"parent":parent,"certificate":cert,"provenance":if ck==pk{ck}else{edge},"conditional":true}),
        )
    }
    pub(super) fn concept_ask(&self, world: &str, q: &str) -> Res<Option<Value>> {
        let words: Vec<_> = q
            .trim()
            .trim_end_matches('?')
            .split_whitespace()
            .map(str::to_lowercase)
            .collect();
        if words.first().map(String::as_str) != Some("is") {
            return Ok(None);
        }
        // Supplied, bounded nominal membership and class-implication frames.
        if words.len() >= 5 && matches!(words[1].as_str(), "a" | "an" | "every") {
            if let Some(split) = words[2..]
                .iter()
                .position(|w| matches!(w.as_str(), "a" | "an"))
                .map(|n| n + 2)
            {
                if split > 2 && split + 1 < words.len() {
                    let child = words[2..split].join(" ");
                    let parent = words[split + 1..].join(" ");
                    if self.latest_concept(&child).is_some()
                        || self.latest_concept(&parent).is_some()
                    {
                        return Ok(Some(self.concept_relation(&child, &parent)?));
                    }
                }
            }
        }
        let (e, i) = if words.len() >= 5 && words[1] == "the" {
            (&words[2], 3)
        } else if words.len() >= 4 {
            (&words[1], 2)
        } else {
            return Ok(None);
        };
        if matches!(words[i].as_str(), "a" | "an") && i + 1 < words.len() {
            let label = words[i + 1..].join(" ");
            if self.latest_concept(&label).is_some() || self.world(world)?.objects.contains_key(e) {
                return Ok(Some(self.concept_member(world, e, &label)?));
            }
        }
        Ok(None)
    }
}

impl Store {
    /// Bounded, live display projection. Provisional lexical relations
    /// and stale certificates never become active graph arrows.
    pub fn workspace_view(&self) -> Res<Value> {
        let mut worlds = Vec::new();
        let mut counts = BTreeMap::<String, usize>::new();
        let mut concept_labels = BTreeSet::new();
        let mut lessons = Vec::new();
        for r in self.book.values() {
            if r.kind == "IdeaEntity" {
                if let Some(w) = r.links.get("OBSERVED_IN") {
                    *counts.entry(w.clone()).or_default() += 1
                }
            }
            if r.kind == "IdeaConceptProgram" {
                if let Some(l) = r.value["label"].as_str() {
                    concept_labels.insert(l.to_owned());
                }
            }
        }
        for (k, r) in &self.book {
            if r.kind == "IdeaWorld" {
                worlds.push(json!({"id":r.value["id"],"entities":counts.get(k).copied().unwrap_or(0),"complete_objects":r.value["complete_objects"].as_bool().unwrap_or(false),"key":k}));
            }
            if r.kind == "IdeaConceptInquiry" {
                let id = k.strip_prefix("concept-inquiry:").ok_or("lesson key")?;
                let feedback = self
                    .book
                    .values()
                    .filter(|x| {
                        x.kind == "IdeaConceptFeedback"
                            && x.links.get("IN_CONCEPT_INQUIRY") == Some(k)
                    })
                    .count();
                let activated = self
                    .book
                    .values()
                    .any(|x| x.kind == "IdeaConceptProgram" && x.value["inquiry"] == id);
                lessons.push(json!({"id":id,"label":r.value["label"],"world":r.value["world"],"feedback_count":feedback,"activated":activated}));
            }
        }
        let mut concepts = Vec::new();
        let mut active = BTreeMap::new();
        for label in concept_labels {
            if let Some((key, a)) = self.resolved_concept(&label)? {
                active.insert(key.clone(), a.clone());
                concepts.push(json!({"label":a.label,"key":key,"definition":a.definition,"inquiry":a.inquiry,"version":a.version,"status":"active"}));
            } else if let Some((k, r)) = self.latest_concept(&label) {
                concepts.push(json!({"label":label,"key":k,"definition":r.value["definition"],"status":"challenged"}));
            }
        }
        let mut edges = Vec::new();
        for (k, r) in &self.book {
            if r.kind != "IdeaConceptImplication" {
                continue;
            }
            let Some(c) = r.links.get("CHILD_PROGRAM").and_then(|k| active.get(k)) else {
                continue;
            };
            let Some(p) = r.links.get("PARENT_PROGRAM").and_then(|k| active.get(k)) else {
                continue;
            };
            let Some(cert) = certificate(&c.definition, &p.definition) else {
                return Err("invalid active hierarchy certificate".into());
            };
            if r.value["certificate"] != json!(cert) {
                return Err("hierarchy certificate mismatch".into());
            }
            edges.push(json!({"child":c.label,"parent":p.label,"key":k,"conditional":true}));
        }
        Ok(
            json!({"memory":self.inspect(),"worlds":worlds,"concepts":concepts,"edges":edges,"lessons":lessons,"lexical_corpus":self.book.get("source:wordnet3.0-full").map(|r|&r.value),"lexical_prior":self.book.get("source:wordnet3.0").map(|r|&r.value)}),
        )
    }
}
