//! Acquisition of the scope of a supplied English sentence frame. The
//! lexical observations, universal primitive, and two structural hypotheses
//! are explicit; feedback determines which structure a frame denotes.
use super::{Book, Res, Store, coordination, rec, valid_id};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

type Objects = BTreeMap<String, BTreeMap<String, Option<String>>>;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
enum Frame {
    Single,
    Repeated,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
enum Policy {
    PredicateScope,
    PropositionScope,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Atom {
    attribute: String,
    value: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Surface {
    frame: Frame,
    selector: Vec<String>,
    left: String,
    right: String,
    connector: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Predicate {
    Atom(Atom),
    Join {
        table: u8,
        left: Box<Predicate>,
        right: Box<Predicate>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum Program {
    All {
        selector: Vec<Atom>,
        predicate: Predicate,
    },
    Join {
        table: u8,
        left: Box<Program>,
        right: Box<Program>,
    },
}
fn parse(question: &str) -> Option<Surface> {
    let w: Vec<_> = question
        .split(|c: char| !c.is_alphanumeric())
        .filter(|x| !x.is_empty())
        .map(str::to_lowercase)
        .collect();
    if w.len() < 6 || w[0] != "is" || w[1] != "every" {
        return None;
    }
    let repeated = w[2..]
        .windows(2)
        .position(|x| x[0] == "is" && x[1] == "every")
        .map(|i| i + 2);
    if let Some(i) = repeated {
        if i < 5 || w.len() != 2 * i - 1 {
            return None;
        }
        let sel = w[2..i - 2].to_vec();
        if sel.is_empty() || w[i + 2..w.len() - 1] != sel {
            return None;
        }
        Some(Surface {
            frame: Frame::Repeated,
            selector: sel,
            left: w[i - 2].clone(),
            right: w.last()?.clone(),
            connector: w[i - 1].clone(),
        })
    } else {
        let n = w.len();
        let sel = w[2..n - 3].to_vec();
        if sel.is_empty() {
            return None;
        }
        Some(Surface {
            frame: Frame::Single,
            selector: sel,
            left: w[n - 3].clone(),
            right: w[n - 1].clone(),
            connector: w[n - 2].clone(),
        })
    }
}
/// Ground a word to a unique observed attribute dimension. If the word
/// does not occur in the supplied observations or has multiple senses
/// here, do not invent a lexical mapping.
fn atom(word: &str, objects: &Objects) -> Option<Atom> {
    let keys: BTreeSet<_> = objects
        .values()
        .flat_map(|o| o.iter())
        .filter(|(_, v)| v.as_deref() == Some(word))
        .map(|(k, _)| k.clone())
        .collect();
    if keys.len() != 1 {
        return None;
    }
    Some(Atom {
        attribute: keys.into_iter().next()?,
        value: word.into(),
    })
}
fn compile(f: &Surface, p: Policy, table: u8, o: &Objects) -> Option<Program> {
    let selector: Option<Vec<_>> = f.selector.iter().map(|w| atom(w, o)).collect();
    let selector = selector?;
    if selector
        .iter()
        .map(|a| &a.attribute)
        .collect::<BTreeSet<_>>()
        .len()
        != selector.len()
    {
        return None;
    }
    let left = Predicate::Atom(atom(&f.left, o)?);
    let right = Predicate::Atom(atom(&f.right, o)?);
    let all = |p| Program::All {
        selector: selector.clone(),
        predicate: p,
    };
    Some(match p {
        Policy::PredicateScope => all(Predicate::Join {
            table,
            left: Box::new(left),
            right: Box::new(right),
        }),
        Policy::PropositionScope => Program::Join {
            table,
            left: Box::new(all(left)),
            right: Box::new(all(right)),
        },
    })
}
/// Partial-observation semantics: truth is returned only when all
/// compatible completions of the two operands agree.
fn combine(table: u8, a: Option<bool>, b: Option<bool>) -> Option<bool> {
    let mut result = BTreeSet::new();
    for x in [false, true] {
        for y in [false, true] {
            if a.is_some_and(|p| p != x) || b.is_some_and(|p| p != y) {
                continue;
            }
            result.insert(table & (1 << (2 * u8::from(x) + u8::from(y))) != 0);
        }
    }
    if result.len() == 1 {
        result.into_iter().next()
    } else {
        None
    }
}
fn test(a: &Atom, o: &BTreeMap<String, Option<String>>) -> Option<bool> {
    Some(o.get(&a.attribute)?.as_ref()? == &a.value)
}
fn pred(p: &Predicate, o: &BTreeMap<String, Option<String>>) -> Option<bool> {
    match p {
        Predicate::Atom(a) => test(a, o),
        Predicate::Join { table, left, right } => combine(*table, pred(left, o), pred(right, o)),
    }
}
fn execute(program: &Program, objects: &Objects) -> Option<bool> {
    match program {
        Program::Join { table, left, right } => {
            combine(*table, execute(left, objects), execute(right, objects))
        }
        Program::All {
            selector,
            predicate,
        } => {
            // A complete entity inventory is required. Unknown selector
            // membership conservatively propagates through implication.
            // Empty/no definitely known restrictor is not silently vacuous.
            let mut any = false;
            let mut result = Some(true);
            for o in objects.values() {
                let member = selector
                    .iter()
                    .fold(Some(true), |a, b| combine(8, a, test(b, o)));
                if member == Some(true) {
                    any = true
                }
                let implication = combine(11, member, pred(predicate, o));
                result = combine(8, result, implication);
            }
            if any { result } else { None }
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Experiment {
    id: String,
    question: String,
    objects: Objects,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Lesson {
    connector: String,
    source: String,
    rule: coordination::Rule,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Feedback {
    id: String,
    answer: bool,
}

impl Store {
    fn active_operator(&self, k: &str) -> Res<Option<(String, coordination::Rule)>> {
        let chosen = self
            .book
            .iter()
            .filter(|(_, r)| r.kind == "IdeaRevision" && r.value["connector"] == k)
            .max_by_key(|(_, r)| r.value["revision"].as_u64().unwrap_or(0))
            .map(|(k, r)| (k.clone(), r))
            .or_else(|| {
                let key = format!("operator:{k}");
                self.book.get(&key).map(|r| (key, r))
            });
        let Some((key, r)) = chosen else {
            return Ok(None);
        };
        if let Some(iq) = r.value["inquiry"].as_str() {
            if self.next(iq)?["status"] != "learned" {
                return Ok(None);
            }
        }
        Ok(Some((
            key,
            serde_json::from_value(r.value["rule"].clone())?,
        )))
    }
    /// Generate two distinguishable sentence frames over small counterfactual
    /// scene inventories. The active connector meaning is frozen by graph
    /// provenance. No scope answers or preferred policies are supplied.
    pub fn scope_invent(&mut self, id: &str, connector: &str) -> Res<Value> {
        valid_id(id)?;
        valid_id(connector)?;
        if !connector.chars().all(|c| c.is_ascii_lowercase())
            || matches!(
                connector,
                "is" | "every" | "red" | "cube" | "metal" | "small"
            )
        {
            return Err("unsupported connector spelling".into());
        }
        let key = format!("scope-inquiry:{id}");
        if self.book.contains_key(&key) {
            return Err("scope inquiry already exists".into());
        }
        let (source, rule) = self
            .active_operator(connector)?
            .ok_or("learn the connector first")?;
        if rule.bindings != [false, false] {
            return Err("nonlocal connective binding requires its own semantics".into());
        }
        let lesson = Lesson {
            connector: connector.into(),
            source: source.clone(),
            rule,
        };
        let mut b = Book::new();
        b.insert(
            key.clone(),
            rec(
                "IdeaScopeInquiry",
                json!(lesson),
                &[("USES_OPERATOR", &source)],
            ),
        );
        for mask in 0..16 {
            let mut objects = Objects::new();
            for (i, n) in ["one", "two"].iter().enumerate() {
                objects.insert(
                    n.to_string(),
                    BTreeMap::from([
                        ("color".into(), Some("red".into())),
                        ("shape".into(), Some("cube".into())),
                        (
                            "material".into(),
                            Some(
                                if mask & (1 << (i * 2)) != 0 {
                                    "metal"
                                } else {
                                    "wood"
                                }
                                .into(),
                            ),
                        ),
                        (
                            "size".into(),
                            Some(
                                if mask & (1 << (i * 2 + 1)) != 0 {
                                    "small"
                                } else {
                                    "large"
                                }
                                .into(),
                            ),
                        ),
                    ]),
                );
            }
            // Out-of-domain positive labels make lexical grounding explicit
            // even if neither restricted object has the property.
            objects.insert(
                "outside".into(),
                BTreeMap::from([
                    ("color".into(), Some("blue".into())),
                    ("shape".into(), Some("sphere".into())),
                    ("material".into(), Some("metal".into())),
                    ("size".into(), Some("small".into())),
                ]),
            );
            for frame in [Frame::Single, Frame::Repeated] {
                let name = if frame == Frame::Single {
                    "single"
                } else {
                    "repeated"
                };
                let eid = format!("{name}-{mask:02}");
                let q = if frame == Frame::Single {
                    format!("Is every red cube metal {connector} small?")
                } else {
                    format!("Is every red cube metal {connector} is every red cube small?")
                };
                let e = Experiment {
                    id: eid.clone(),
                    question: q,
                    objects: objects.clone(),
                };
                b.insert(
                    format!("{key}:experiment:{eid}"),
                    rec(
                        "IdeaScopeExperiment",
                        json!(e),
                        &[("IN_SCOPE_INQUIRY", &key)],
                    ),
                );
            }
        }
        self.append(b)?;
        self.scope_next(id)
    }
    fn scope_data(&self, id: &str) -> Res<(Lesson, Vec<Experiment>, Vec<Feedback>)> {
        let key = format!("scope-inquiry:{id}");
        let l: Lesson = serde_json::from_value(
            self.book
                .get(&key)
                .ok_or("unknown scope inquiry")?
                .value
                .clone(),
        )?;
        let mut cases = vec![];
        let mut feedback = vec![];
        for r in self
            .book
            .values()
            .filter(|r| r.links.get("IN_SCOPE_INQUIRY") == Some(&key))
        {
            match r.kind.as_str() {
                "IdeaScopeExperiment" => cases.push(serde_json::from_value(r.value.clone())?),
                "IdeaScopeFeedback" => feedback.push(serde_json::from_value(r.value.clone())?),
                _ => {}
            }
        }
        Ok((l, cases, feedback))
    }
    fn scope_candidates(
        &self,
        id: &str,
    ) -> Res<(
        Lesson,
        Vec<Experiment>,
        Vec<Feedback>,
        BTreeMap<Frame, Vec<Policy>>,
    )> {
        let (l, cases, feedback) = self.scope_data(id)?;
        let mut remaining = BTreeMap::from([
            (
                Frame::Single,
                vec![Policy::PredicateScope, Policy::PropositionScope],
            ),
            (
                Frame::Repeated,
                vec![Policy::PredicateScope, Policy::PropositionScope],
            ),
        ]);
        for f in &feedback {
            let e = cases
                .iter()
                .find(|e| e.id == f.id)
                .ok_or("missing scope experiment")?;
            let frame = parse(&e.question).ok_or("invalid scope frame")?;
            remaining.get_mut(&frame.frame).unwrap().retain(|p| {
                compile(&frame, *p, l.rule.table, &e.objects)
                    .and_then(|prog| execute(&prog, &e.objects))
                    == Some(f.answer)
            });
        }
        Ok((l, cases, feedback, remaining))
    }
    pub fn scope_next(&self, id: &str) -> Res<Value> {
        let (l, cases, feedback, remaining) = self.scope_candidates(id)?;
        let mut pick = None;
        let mut best = 0;
        for e in &cases {
            if feedback.iter().any(|f| f.id == e.id) {
                continue;
            }
            let frame = parse(&e.question).ok_or("invalid scope frame")?;
            let candidates = &remaining[&frame.frame];
            let yes = candidates
                .iter()
                .filter(|p| {
                    compile(&frame, **p, l.rule.table, &e.objects)
                        .and_then(|x| execute(&x, &e.objects))
                        == Some(true)
                })
                .count();
            let no = candidates
                .iter()
                .filter(|p| {
                    compile(&frame, **p, l.rule.table, &e.objects)
                        .and_then(|x| execute(&x, &e.objects))
                        == Some(false)
                })
                .count();
            if yes.min(no) > best {
                best = yes.min(no);
                pick = Some(e)
            }
        }
        let status = if remaining.values().any(Vec::is_empty) {
            "contradicted"
        } else if remaining.values().all(|p| p.len() == 1) {
            "learned"
        } else if pick.is_some() {
            "ask"
        } else {
            "indistinguishable_or_insufficient"
        };
        Ok(
            json!({"inquiry":id,"operator":l.source,"status":status,"remaining":remaining,"experiment":if status=="ask"{pick}else{None}}),
        )
    }
    pub fn scope_feedback(&mut self, id: &str, experiment: &str, answer: bool) -> Res<Value> {
        let (_, cases, feedback) = self.scope_data(id)?;
        if !cases.iter().any(|e| e.id == experiment) || feedback.iter().any(|f| f.id == experiment)
        {
            return Err("unknown or answered scope experiment".into());
        }
        let key = format!("scope-inquiry:{id}");
        let target = format!("{key}:experiment:{experiment}");
        let mut b = Book::new();
        b.insert(
            format!("{key}:feedback:{experiment}"),
            rec(
                "IdeaScopeFeedback",
                json!(Feedback {
                    id: experiment.into(),
                    answer
                }),
                &[("IN_SCOPE_INQUIRY", &key), ("ANSWERS", &target)],
            ),
        );
        self.append(b)?;
        self.scope_next(id)
    }
    pub fn scope_activate(&mut self, id: &str) -> Res<Value> {
        let (l, _, feedback, remaining) = self.scope_candidates(id)?;
        if remaining.values().any(|v| v.len() != 1) {
            return Err("scope not uniquely learned".into());
        }
        if self.active_operator(&l.connector)?.map(|(k, _)| k) != Some(l.source.clone()) {
            return Err("connector changed during inquiry".into());
        }
        let mut b = Book::new();
        let inquiry = format!("scope-inquiry:{id}");
        if self
            .book
            .values()
            .any(|r| r.kind == "IdeaScopeProgram" && r.value["inquiry"] == id)
        {
            return Err("scope already activated".into());
        }
        let version = self
            .book
            .values()
            .filter(|r| r.kind == "IdeaScopeProgram" && r.value["connector"] == l.connector)
            .count();
        let key = format!("scope-program:{}:{version:08}", l.connector);
        let mut links = vec![
            ("LEARNED_FROM", inquiry.as_str()),
            ("USES_OPERATOR", l.source.as_str()),
        ];
        let old = format!(
            "scope-program:{}:{:08}",
            l.connector,
            version.saturating_sub(1)
        );
        if version > 0 {
            links.push(("SUPERSEDES", &old))
        }
        b.insert(key.clone(),rec("IdeaScopeProgram",json!({"connector":l.connector,"inquiry":id,"operator":l.source,"policies":remaining.iter().map(|(f,p)|(*f,p[0])).collect::<BTreeMap<_,_>>(),"version":version,"feedback_count":feedback.len()}),&links));
        self.append(b)?;
        Ok(json!({"activated":key,"scope":remaining}))
    }
    pub(super) fn scope_ask(
        &self,
        q: &str,
        objects: &Objects,
        complete: bool,
    ) -> Res<Option<Value>> {
        let Some(frame) = parse(q) else {
            return Ok(None);
        };
        if !complete {
            return Ok(Some(
                json!({"answer":null,"status":"incomplete_entity_inventory","frame":frame}),
            ));
        }
        let Some((source, rule)) = self.active_operator(&frame.connector)? else {
            return Ok(Some(
                json!({"answer":null,"status":"unknown_or_challenged_scope_connector","frame":frame}),
            ));
        };
        if rule.bindings != [false, false] {
            return Ok(Some(
                json!({"answer":null,"status":"unsupported_scope_binding","frame":frame}),
            ));
        }
        let selected = self
            .book
            .iter()
            .filter(|(_, r)| {
                r.kind == "IdeaScopeProgram" && r.value["connector"] == frame.connector
            })
            .max_by_key(|(_, r)| r.value["version"].as_u64().unwrap_or(0));
        let policies = if let Some((key, r)) = selected {
            if r.value["operator"] != source
                || self.scope_next(r.value["inquiry"].as_str().ok_or("missing inquiry")?)?["status"]
                    != "learned"
            {
                return Ok(Some(
                    json!({"answer":null,"status":"scope_program_challenged_or_stale","provenance":key}),
                ));
            }
            let p: BTreeMap<Frame, Policy> = serde_json::from_value(r.value["policies"].clone())?;
            vec![p[&frame.frame]]
        } else {
            vec![Policy::PredicateScope, Policy::PropositionScope]
        };
        let programs: Option<Vec<_>> = policies
            .iter()
            .map(|p| compile(&frame, *p, rule.table, objects))
            .collect();
        let Some(programs) = programs else {
            return Ok(Some(
                json!({"answer":null,"status":"unknown_or_ambiguous_lexical_grounding","frame":frame}),
            ));
        };
        let readings: Vec<_> = programs.iter().map(|p| execute(p, objects)).collect();
        let answer = if readings.iter().all(|a| *a == readings[0]) {
            readings[0]
        } else {
            None
        };
        let status = if policies.len() == 1 {
            if answer.is_some() {
                "answered"
            } else {
                "unknown_observation"
            }
        } else if answer.is_some() {
            "scope_invariant_unlearned"
        } else {
            "scope_ambiguous_or_unknown"
        };
        Ok(Some(
            json!({"answer":answer,"status":status,"frame":frame,"policies":policies,"programs":programs,"readings":readings,"operator":source,"scope_provenance":selected.map(|(k,_)|k)}),
        ))
    }
}
