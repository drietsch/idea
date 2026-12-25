//! A9p authored-only opaque count-answer acquisition. This is a separate
//! partial, injective count -> exact UTF-8 token-hash program, not the A9n
//! Boolean numeral/operator learner, a numeral dictionary, or raw English
//! understanding. Full typed membership is externally supplied; no raw
//! scene/utterance/answer, human corpus, reserved pool, or label loader.
//! Source/annotation hashes are replayable constraints, NOT authentication.
use super::{Book, Record, Res, Store, rec, sha};
use super::a9n_count_grounded::{NLVR_SOURCE, NLVR_ARTIFACT, NLVR_LICENSE, NLVR_DOMAIN};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const SCHEMA: &str = "idea-a9p-opaque-count-answer-v1";
const WORLD_SCHEMA: &str = "idea-a9p-hashed-complete-count-world-v1";
const ANNOTATION_SCHEMA: &str = "idea-a9p-authored-count-answer-annotation-v1";
const OBS_SCHEMA: &str = "idea-a9p-opaque-count-answer-measurement-v1";
const POLICY_SCHEMA: &str = "idea-a9p-partial-injective-count-answer-policy-v1";
const SOURCE_KIND: &str = "authored_teacher_count_answer";
const SCOPE: &str = "whole_scene";
const MAX_COUNT: usize = 24;
const MAX_GROUPS: usize = 36;
const MAX_TOKEN_BYTES: usize = 128;
const MAX_OBJECT_ID_BYTES: usize = 128;
const MAX_REQUEST_BYTES: usize = 128 * 1024;

fn raw_hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
// Canonical JSON Value objects use sorted keys (the application's serde_json
// build does not enable preserve_order). Array order remains significant.
fn digest<T: Serialize + ?Sized>(x: &T) -> Res<String> {
    sha(&serde_json::to_value(x)?)
}
fn hash_ok(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn id_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= 80
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}
fn bounded_request(v: &Value) -> Res<()> {
    if serde_json::to_vec(v)?.len() > MAX_REQUEST_BYTES {
        return Err("opaque answer request byte budget exceeded".into());
    }
    Ok(())
}
fn key(id: &str) -> String { format!("opaque-count-answer:{id}") }
fn observation_key(id: &str, ordinal: usize) -> String {
    format!("{}:measurement:{ordinal:03}", key(id))
}
fn policy_key(id: &str, history: &str) -> String { format!("{}:policy:{history}", key(id)) }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct SourcePin {
    source_id: String,
    source_kind: String,
    artifact_sha256: String,
    license_sha256: String,
    declared_domain_receipt_sha256: String,
}
impl SourcePin {
    fn check(&self) -> Res<()> {
        // Only authored teacher data. A caller cannot claim a human source by
        // filling in plausible hashes. A future human source must have its
        // own guarded bridge and source-kind validation, never this API.
        if !id_ok(&self.source_id)
            || !(self.source_id.starts_with("authored-") || self.source_id.starts_with("a9p-authored-"))
            || self.source_kind != SOURCE_KIND
            // A rename must not launder any exact reserved prior human-source
            // pin under the authored teacher namespace. Future CLEVR pins are
            // qualified separately; these checks do not authenticate any source.
            || self.source_id == NLVR_SOURCE
            || self.artifact_sha256 == NLVR_ARTIFACT
            || self.license_sha256 == NLVR_LICENSE
            || self.declared_domain_receipt_sha256 == NLVR_DOMAIN
            || ![&self.artifact_sha256, &self.license_sha256, &self.declared_domain_receipt_sha256]
                .into_iter().all(|s| hash_ok(s))
        {
            return Err("only explicitly pinned authored teacher source is admitted; human-kind writes refused".into());
        }
        Ok(())
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {
    opaque_construction_sha256: String,
    scope: String,
    max_count: usize,
    source: SourcePin,
    persist_inquiry: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Inquiry {
    schema: String,
    id: String,
    opaque_construction_sha256: String,
    scope: String,
    max_count: usize,
    source: SourcePin,
}
impl Inquiry {
    fn start(id: &str, spec: Start) -> Res<Self> {
        if !spec.persist_inquiry { return Err("explicit inquiry persistence permission required".into()); }
        let root = Self {
            schema: SCHEMA.into(), id: id.into(), opaque_construction_sha256: spec.opaque_construction_sha256,
            scope: spec.scope, max_count: spec.max_count, source: spec.source,
        };
        root.check(id)?;
        Ok(root)
    }
    fn check(&self, id: &str) -> Res<()> {
        if self.schema != SCHEMA || self.id != id || !id_ok(id)
            || !hash_ok(&self.opaque_construction_sha256) || self.scope != SCOPE
            || self.max_count > MAX_COUNT
        {
            return Err("invalid opaque answer construction, inquiry or finite count domain".into());
        }
        self.source.check()
    }
    fn record(&self) -> Res<Record> {
        Ok(rec("IdeaOpaqueCountAnswerInquiry", json!({
            "inquiry": self, "inquiry_sha256": digest(self)?,
            "authored_teacher_only": true, "human_source_kind_admitted": false,
            "raw_answer_token_persisted": false, "raw_object_ids_persisted": false,
            "numeric_answer_parsed": false, "human_semantics_acquired": false,
            "world_commitment": false,
        }), &[]))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct WorldInput {
    scope: String,
    complete_ids: Vec<String>,
    members: Vec<String>,
    nonmembers: Vec<String>,
    complete_membership: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct World {
    schema: String,
    scope: String,
    complete_id_sha256: Vec<String>,
    member_id_sha256: Vec<String>,
    nonmember_id_sha256: Vec<String>,
    complete_membership: bool,
}
impl World {
    fn from_input(w: &WorldInput, max_count: usize) -> Result<Self, &'static str> {
        if w.complete_ids.len() > max_count || w.members.len() > max_count || w.nonmembers.len() > max_count {
            return Err("abstain_outside_declared_count_domain");
        }
        if w.scope != SCOPE || !w.complete_membership
            || w.members.len().checked_add(w.nonmembers.len()) != Some(w.complete_ids.len())
        {
            return Err("abstain_incomplete_or_invalid_membership");
        }
        let hash_ids = |ids: &[String]| -> Result<Vec<String>, &'static str> {
            let mut raw = BTreeSet::new();
            let mut hashes = BTreeSet::new();
            for id in ids {
                if id.is_empty() || id.len() > MAX_OBJECT_ID_BYTES || id.chars().any(|c| c.is_control())
                    || !raw.insert(id.as_str()) || !hashes.insert(raw_hash(id))
                {
                    return Err("abstain_incomplete_or_invalid_membership");
                }
            }
            Ok(hashes.into_iter().collect())
        };
        let world = Self {
            schema: WORLD_SCHEMA.into(), scope: SCOPE.into(),
            complete_id_sha256: hash_ids(&w.complete_ids)?, member_id_sha256: hash_ids(&w.members)?,
            nonmember_id_sha256: hash_ids(&w.nonmembers)?, complete_membership: true,
        };
        world.check(max_count).map_err(|_| "abstain_incomplete_or_invalid_membership")?;
        Ok(world)
    }
    fn check(&self, max_count: usize) -> Res<()> {
        let sorted_unique_hashes = |s: &[String]| {
            s.iter().all(|id| hash_ok(id)) && s.windows(2).all(|p| p[0] < p[1])
        };
        if self.schema != WORLD_SCHEMA || self.scope != SCOPE || !self.complete_membership
            || self.complete_id_sha256.len() > max_count
            || self.member_id_sha256.len().checked_add(self.nonmember_id_sha256.len()) != Some(self.complete_id_sha256.len())
            || !sorted_unique_hashes(&self.complete_id_sha256)
            || !sorted_unique_hashes(&self.member_id_sha256)
            || !sorted_unique_hashes(&self.nonmember_id_sha256)
            || self.member_id_sha256.iter().chain(&self.nonmember_id_sha256).any(|id| self.complete_id_sha256.binary_search(id).is_err())
            || self.member_id_sha256.iter().any(|id| self.nonmember_id_sha256.binary_search(id).is_ok())
        {
            return Err("invalid stored full membership/world identity".into());
        }
        Ok(())
    }
    fn count(&self) -> usize { self.member_id_sha256.len() }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct MeasurementSource {
    source: SourcePin,
    row_sha256: String,
    group_sha256: String,
    scene_sha256: String,
    projection_sha256: String,
    typed_world_sha256: String,
    source_custodian_receipt_sha256: String,
    annotation_custodian_receipt_sha256: String,
    complete_scene_attested: bool,
    literal_count_membership_attested: bool,
}
impl MeasurementSource {
    fn check(&self, root: &Inquiry, world: &World) -> Res<()> {
        self.source.check()?;
        if self.source != root.source || !self.complete_scene_attested || !self.literal_count_membership_attested
            || ![&self.row_sha256, &self.group_sha256, &self.scene_sha256, &self.projection_sha256,
                &self.typed_world_sha256, &self.source_custodian_receipt_sha256, &self.annotation_custodian_receipt_sha256]
                .into_iter().all(|s| hash_ok(s))
            || self.typed_world_sha256 != digest(world)?
            || self.annotation_custodian_receipt_sha256 == self.source_custodian_receipt_sha256
            || self.annotation_custodian_receipt_sha256 == root.source.declared_domain_receipt_sha256
        {
            return Err("source, exact projected world or separate authored annotation attestation mismatch".into());
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct AnnotationPacket {
    schema: String,
    inquiry_sha256: String,
    opaque_construction_sha256: String,
    source: MeasurementSource,
    exact_input_world_sha256: String,
    typed_world_sha256: String,
    count: usize,
    answer_token_sha256: Option<String>,
    token_semantics: String,
}
impl AnnotationPacket {
    fn from_measurement(root: &Inquiry, source: &MeasurementSource, world: &World,
        exact_input_world_sha256: &str, answer_token_sha256: &Option<String>) -> Res<Self>
    {
        Ok(Self {
            schema: ANNOTATION_SCHEMA.into(), inquiry_sha256: digest(root)?,
            opaque_construction_sha256: root.opaque_construction_sha256.clone(), source: source.clone(),
            exact_input_world_sha256: exact_input_world_sha256.into(), typed_world_sha256: digest(world)?,
            count: world.count(), answer_token_sha256: answer_token_sha256.clone(),
            token_semantics: "opaque_exact_raw_utf8_sha256_or_explicit_unknown".into(),
        })
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prepare {
    world: WorldInput,
    source: MeasurementSource,
    answer_token: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observe {
    world: WorldInput,
    source: MeasurementSource,
    answer_token: Option<String>,
    annotation_packet_sha256: String,
    persist_measurement: bool,
}
fn parse_prepare(request: Value) -> Res<Prepare> {
    bounded_request(&request)?;
    if request.get("answer_token").is_none() {
        return Err("explicit answer_token raw string or null required".into());
    }
    Ok(serde_json::from_value(request)?)
}
fn parse_observe(request: Value) -> Res<Observe> {
    bounded_request(&request)?;
    if request.get("answer_token").is_none() {
        return Err("explicit answer_token raw string or null required".into());
    }
    let req: Observe = serde_json::from_value(request)?;
    if !req.persist_measurement || !hash_ok(&req.annotation_packet_sha256) {
        return Err("explicit measurement persistence permission and sealed annotation digest required".into());
    }
    Ok(req)
}
fn answer_hash(token: &Option<String>) -> Res<Option<String>> {
    match token {
        None => Ok(None),
        // Do not trim, case-fold, normalize Unicode, parse digits, or inspect
        // the token's meaning. Empty token is invalid; unknown is explicit null.
        Some(raw) if !raw.is_empty() && raw.len() <= MAX_TOKEN_BYTES => Ok(Some(raw_hash(raw))),
        Some(_) => Err("answer token must be nonempty exact UTF-8 within byte budget; use null for unknown".into()),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Measurement {
    schema: String,
    ordinal: usize,
    inquiry_sha256: String,
    previous_history_sha256: String,
    source: MeasurementSource,
    exact_input_world_sha256: String,
    world: World,
    count: usize,
    answer_token_sha256: Option<String>,
    annotation_packet_sha256: String,
}
impl Measurement {
    fn prepare(root: &Inquiry, prior: &[Measurement], world_input: &WorldInput,
        source: &MeasurementSource, token: &Option<String>) -> Res<(Self, AnnotationPacket)>
    {
        let world = World::from_input(world_input, root.max_count).map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
        let token_hash = answer_hash(token)?;
        let exact_input_world_sha256 = digest(world_input)?;
        let packet = AnnotationPacket::from_measurement(root, source, &world, &exact_input_world_sha256, &token_hash)?;
        let event = Self {
            schema: OBS_SCHEMA.into(), ordinal: prior.len(), inquiry_sha256: digest(root)?,
            previous_history_sha256: digest(prior)?, source: source.clone(),
            exact_input_world_sha256, count: world.count(), world, answer_token_sha256: token_hash,
            annotation_packet_sha256: digest(&packet)?,
        };
        event.check(root, prior)?;
        Ok((event, packet))
    }
    fn check(&self, root: &Inquiry, prior: &[Measurement]) -> Res<()> {
        self.world.check(root.max_count)?;
        self.source.check(root, &self.world)?;
        if self.schema != OBS_SCHEMA || self.ordinal != prior.len() || prior.len() >= MAX_GROUPS
            || self.inquiry_sha256 != digest(root)? || self.previous_history_sha256 != digest(prior)?
            || !hash_ok(&self.exact_input_world_sha256) || self.count != self.world.count()
            || self.answer_token_sha256.as_ref().is_some_and(|s| !hash_ok(s))
            || prior.iter().any(|p| p.source.row_sha256 == self.source.row_sha256
                || p.source.group_sha256 == self.source.group_sha256
                || p.source.scene_sha256 == self.source.scene_sha256
                || p.source.projection_sha256 == self.source.projection_sha256
                || p.source.annotation_custodian_receipt_sha256 == self.source.annotation_custodian_receipt_sha256)
        {
            return Err("invalid measurement chain, duplicate source row/group/scene/projection/annotation, or group budget".into());
        }
        let packet = AnnotationPacket::from_measurement(
            root, &self.source, &self.world, &self.exact_input_world_sha256, &self.answer_token_sha256)?;
        if self.annotation_packet_sha256 != digest(&packet)? {
            return Err("stored exact annotation packet digest mismatch".into());
        }
        Ok(())
    }
    fn record(&self, id: &str) -> Res<Record> {
        let root = key(id);
        let previous = (self.ordinal > 0).then(|| observation_key(id, self.ordinal - 1));
        let mut links = vec![("OPAQUE_COUNT_ANSWER_INQUIRY", root.as_str())];
        if let Some(p) = previous.as_ref() { links.push(("PREVIOUS_OPAQUE_COUNT_ANSWER_MEASUREMENT", p.as_str())); }
        Ok(rec("IdeaOpaqueCountAnswerMeasurement", json!({
            "measurement": self, "measurement_sha256": digest(self)?,
            "raw_answer_token_persisted": false, "raw_object_ids_persisted": false,
            "raw_scene_or_question_persisted": false,
            "source_identity_independently_verified": false, "annotation_truth_independently_verified": false,
            "numeric_answer_parsed": false, "human_semantics_acquired": false, "world_commitment": false,
        }), &links))
    }
    fn receipt(&self, id: &str) -> Res<Value> {
        Ok(json!({
            "schema": OBS_SCHEMA, "status": "opaque_count_answer_measurement_recorded", "id": id,
            "record_key": observation_key(id, self.ordinal), "measurement": self,
            "measurement_sha256": digest(self)?, "annotation_packet_sha256": self.annotation_packet_sha256,
            "records_appended": 1, "source_identity_independently_verified": false,
            "annotation_truth_independently_verified": false, "raw_answer_token_persisted": false,
            "raw_object_ids_persisted": false, "numeric_answer_parsed": false,
            "human_source_kind_admitted": false, "human_semantics_acquired": false, "world_commitment": false,
        }))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Binding {
    count: usize,
    answer_token_sha256: String,
    supporting_group_sha256: Vec<String>,
    supporting_measurement_sha256: Vec<String>,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct CountConflict { count: usize, token_sha256: Vec<String> }
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
struct TokenConflict { token_sha256: String, counts: Vec<usize> }
struct Version {
    bindings: Vec<Binding>,
    count_conflicts: Vec<CountConflict>,
    token_conflicts: Vec<TokenConflict>,
    known_measurements: usize,
    unknown_measurements: usize,
    observed_counts: Vec<usize>,
}
impl Version {
    fn conflict(&self) -> bool { !self.count_conflicts.is_empty() || !self.token_conflicts.is_empty() }
    fn ready(&self) -> bool { !self.conflict() && !self.bindings.is_empty() }
}
fn version(entries: &[Measurement]) -> Res<Version> {
    let mut by_count = BTreeMap::<usize, BTreeMap<String, Vec<&Measurement>>>::new();
    let mut by_token = BTreeMap::<String, BTreeSet<usize>>::new();
    let mut observed = BTreeSet::new();
    let mut known = 0usize;
    for m in entries {
        observed.insert(m.count);
        if let Some(token) = &m.answer_token_sha256 {
            known += 1;
            by_count.entry(m.count).or_default().entry(token.clone()).or_default().push(m);
            by_token.entry(token.clone()).or_default().insert(m.count);
        }
    }
    let count_conflicts: Vec<_> = by_count.iter().filter(|(_, tokens)| tokens.len() > 1)
        .map(|(count, tokens)| CountConflict { count: *count, token_sha256: tokens.keys().cloned().collect() }).collect();
    let token_conflicts: Vec<_> = by_token.iter().filter(|(_, counts)| counts.len() > 1)
        .map(|(token, counts)| TokenConflict { token_sha256: token.clone(), counts: counts.iter().copied().collect() }).collect();
    let mut bindings = vec![];
    // Deliberately fail closed globally on either kind of contradiction. The
    // intended mapping is injective; aliases may be a separately frozen model,
    // never silently coalesced here. Unknown outcomes create no constraint.
    if count_conflicts.is_empty() && token_conflicts.is_empty() {
        for (count, tokens) in by_count {
            let (token, measurements) = tokens.into_iter().next().ok_or("empty observed token set")?;
            let mut groups = measurements.iter().map(|m| m.source.group_sha256.clone()).collect::<Vec<_>>();
            groups.sort();
            let mut hashes = measurements.iter().map(|m| digest(*m)).collect::<Res<Vec<_>>>()?;
            hashes.sort();
            bindings.push(Binding { count, answer_token_sha256: token,
                supporting_group_sha256: groups, supporting_measurement_sha256: hashes });
        }
    }
    Ok(Version {
        bindings, count_conflicts, token_conflicts, known_measurements: known,
        unknown_measurements: entries.len() - known, observed_counts: observed.into_iter().collect(),
    })
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Policy {
    schema: String,
    inquiry_sha256: String,
    history_sha256: String,
    max_count: usize,
    through_measurements: usize,
    bindings: Vec<Binding>,
    known_measurements: usize,
    unknown_measurements: usize,
    full_count_domain_observed_and_bound: bool,
}
impl Policy {
    fn derive(root: &Inquiry, entries: &[Measurement]) -> Res<Option<Self>> {
        let v = version(entries)?;
        if !v.ready() { return Ok(None); }
        let full = v.bindings.len() == root.max_count + 1;
        Ok(Some(Self {
            schema: POLICY_SCHEMA.into(), inquiry_sha256: digest(root)?, history_sha256: digest(entries)?,
            max_count: root.max_count, through_measurements: entries.len(), bindings: v.bindings,
            known_measurements: v.known_measurements, unknown_measurements: v.unknown_measurements,
            full_count_domain_observed_and_bound: full,
        }))
    }
    fn record(&self, id: &str) -> Res<Record> {
        let root = key(id);
        let tip = observation_key(id, self.through_measurements.checked_sub(1).ok_or("empty policy")?);
        Ok(rec("IdeaOpaqueCountAnswerPolicy", json!({
            "policy": self, "policy_sha256": digest(self)?,
            "finite_partial_mapping_only": true, "weights_used": false, "unobserved_counts_inferred": false,
            "numeric_answer_parsed": false, "human_semantics_acquired": false, "world_commitment": false,
        }), &[("OPAQUE_COUNT_ANSWER_INQUIRY", &root), ("OPAQUE_COUNT_ANSWER_HISTORY_TIP", &tip)]))
    }
}
struct State { root: Inquiry, entries: Vec<Measurement>, current: Option<Policy> }

impl Store {
    pub fn opaque_count_answer_start(&mut self, id: &str, spec: Value) -> Res<Value> {
        bounded_request(&spec)?;
        if !id_ok(id) || self.book.contains_key(&key(id)) {
            return Err("new exact opaque answer inquiry ID required".into());
        }
        let root = Inquiry::start(id, serde_json::from_value(spec)?)?;
        // Do not create two inquiry IDs for the identical pinned root binding.
        // Authored-only callers may have different explicit source pins; a
        // future human bridge must additionally enforce external global groups.
        let mut binding = root.clone(); binding.id.clear();
        let same_binding = self.book.values().filter(|r| r.kind == "IdeaOpaqueCountAnswerInquiry").any(|r| {
            serde_json::from_value::<Inquiry>(r.value["inquiry"].clone())
                .map(|mut p| { p.id.clear(); p == binding }).unwrap_or(false)
        });
        if same_binding { return Err("exact opaque answer construction/domain/source binding already exists".into()); }
        self.append(Book::from([(key(id), root.record()?)]))?;
        self.opaque_count_answer_status(id)
    }
    fn opaque_count_answer_load(&self, id: &str) -> Res<State> {
        if !id_ok(id) { return Err("invalid opaque answer inquiry ID".into()); }
        let r = self.book.get(&key(id)).ok_or("unknown opaque answer inquiry")?;
        let root: Inquiry = serde_json::from_value(r.value["inquiry"].clone())?;
        root.check(id)?;
        if *r != root.record()? { return Err("stored opaque answer inquiry mismatch".into()); }
        let mut binding = root.clone(); binding.id.clear();
        for (k, r) in self.book.iter().filter(|(_, r)| r.kind == "IdeaOpaqueCountAnswerInquiry") {
            if k != &key(id) {
                let mut other: Inquiry = serde_json::from_value(r.value["inquiry"].clone())?;
                other.id.clear();
                if other == binding { return Err("duplicate exact opaque answer source binding".into()); }
            }
        }
        let mut entries = vec![];
        let p = format!("{}:measurement:", key(id));
        for (k, r) in self.book.iter().filter(|(k, _)| k.starts_with(&p)) {
            let event: Measurement = serde_json::from_value(r.value["measurement"].clone())?;
            event.check(&root, &entries)?;
            if *k != observation_key(id, event.ordinal) || *r != event.record(id)? {
                return Err("stored opaque answer measurement record mismatch".into());
            }
            entries.push(event);
        }
        let history = digest(&entries)?;
        let p = format!("{}:policy:", key(id));
        let mut current = None;
        for (k, r) in self.book.iter().filter(|(k, _)| k.starts_with(&p)) {
            let policy: Policy = serde_json::from_value(r.value["policy"].clone())?;
            if policy.through_measurements == 0 || policy.through_measurements > entries.len()
                || Policy::derive(&root, &entries[..policy.through_measurements])?.as_ref() != Some(&policy)
                || *k != policy_key(id, &policy.history_sha256) || *r != policy.record(id)?
            {
                return Err("stored historical opaque answer policy replay mismatch".into());
            }
            if policy.history_sha256 == history { current = Some(policy); }
        }
        Ok(State { root, entries, current })
    }
    /// Read-only canonical typed membership preview, including the digest that
    /// the authored source packet must explicitly attest. No label required.
    pub fn opaque_count_answer_world(&self, id: &str, world: Value) -> Res<Value> {
        bounded_request(&world)?;
        let s = self.opaque_count_answer_load(id)?;
        let input: WorldInput = serde_json::from_value(world)?;
        let input_sha = digest(&input)?;
        match World::from_input(&input, s.root.max_count) {
            Ok(w) => Ok(json!({"schema": WORLD_SCHEMA, "status": "conditional_typed_count_world",
                "exact_input_world_sha256": input_sha, "typed_world_sha256": digest(&w)?,
                "world": w, "count": w.count(), "source_identity_independently_verified": false,
                "raw_scene_verified": false, "human_semantics_acquired": false, "world_commitment": false})),
            Err(reason) => Ok(json!({"schema": WORLD_SCHEMA, "status": reason,
                "exact_input_world_sha256": input_sha, "typed_world_sha256": null, "world": null, "count": null,
                "source_identity_independently_verified": false, "raw_scene_verified": false,
                "human_semantics_acquired": false, "world_commitment": false})),
        }
    }
    pub fn opaque_count_answer_prepare(&self, id: &str, request: Value) -> Res<Value> {
        let s = self.opaque_count_answer_load(id)?;
        let req = parse_prepare(request)?;
        let (m, packet) = Measurement::prepare(&s.root, &s.entries, &req.world, &req.source, &req.answer_token)?;
        Ok(json!({
            "schema": ANNOTATION_SCHEMA, "status": "opaque_count_answer_annotation_packet_prepared",
            "annotation_packet": packet, "annotation_packet_sha256": m.annotation_packet_sha256,
            "count": m.count, "answer_token_sha256": m.answer_token_sha256, "measurement_written": false,
            "source_identity_independently_verified": false, "annotation_truth_independently_verified": false,
            "numeric_answer_parsed": false, "human_source_kind_admitted": false,
            "human_semantics_acquired": false, "world_commitment": false,
        }))
    }
    pub fn opaque_count_answer_observe(&mut self, id: &str, request: Value) -> Res<Value> {
        let s = self.opaque_count_answer_load(id)?;
        let req = parse_observe(request)?;
        let (m, _) = Measurement::prepare(&s.root, &s.entries, &req.world, &req.source, &req.answer_token)?;
        if req.annotation_packet_sha256 != m.annotation_packet_sha256 {
            return Err("exact sealed annotation packet mismatch; no measurement appended".into());
        }
        // Construct the stable historical receipt BEFORE mutation. It has no
        // unverified nested current status. One immutable event, one commit.
        let receipt = m.receipt(id)?;
        let n = self.append(Book::from([(observation_key(id, m.ordinal), m.record(id)?)]))?;
        if n != 1 { return Err("unexpected opaque answer measurement append count".into()); }
        Ok(receipt)
    }
    pub fn opaque_count_answer_verify_measurement(&self, id: &str, request: Value, receipt: Value) -> Res<Value> {
        let s = self.opaque_count_answer_load(id)?;
        bounded_request(&receipt)?;
        let req = parse_observe(request)?;
        let ordinal = receipt["measurement"]["ordinal"].as_u64().and_then(|n| usize::try_from(n).ok())
            .ok_or("historical measurement ordinal required")?;
        let stored = s.entries.get(ordinal).ok_or("unknown historical opaque answer measurement")?;
        let (m, _) = Measurement::prepare(&s.root, &s.entries[..ordinal], &req.world, &req.source, &req.answer_token)?;
        if m != *stored || req.annotation_packet_sha256 != m.annotation_packet_sha256 || receipt != m.receipt(id)? {
            return Err("exact historical opaque answer measurement receipt mismatch".into());
        }
        Ok(json!({"schema": OBS_SCHEMA, "status": "verified_exact_historical_opaque_answer_measurement",
            "measurement_sha256": digest(&m)?, "annotation_packet_sha256": m.annotation_packet_sha256,
            "recorded_source_identity_independently_verified": false, "annotation_truth_independently_verified": false,
            "exact_raw_token_hash_replayed": true, "measurement_written": false,
            "human_semantics_acquired": false, "world_commitment": false}))
    }
    pub fn opaque_count_answer_status(&self, id: &str) -> Res<Value> {
        let s = self.opaque_count_answer_load(id)?;
        let v = version(&s.entries)?;
        let status = if v.conflict() { "conflicting_opaque_answer_constraints" }
            else if s.current.is_some() { "active_partial_opaque_answer_program" }
            else if v.ready() { "ready_for_partial_activation" }
            else { "underdetermined_no_known_answers" };
        let known: BTreeSet<_> = v.bindings.iter().map(|b| b.count).collect();
        let unbound = (0..=s.root.max_count).filter(|n| !known.contains(n)).collect::<Vec<_>>();
        let current_sha = s.current.as_ref().map(digest).transpose()?;
        Ok(json!({
            "schema": SCHEMA, "id": id, "status": status, "root": s.root,
            "history_sha256": digest(&s.entries)?, "measurement_count": s.entries.len(),
            "known_measurements": v.known_measurements, "unknown_measurements": v.unknown_measurements,
            "observed_counts": v.observed_counts, "consistent_observed_bindings": v.bindings,
            "unbound_counts": unbound, "known_binding_count": known.len(),
            "count_conflicts": v.count_conflicts, "token_conflicts": v.token_conflicts,
            "active_policy": s.current, "active_policy_sha256": current_sha,
            "full_count_domain_observed_and_bound": !v.conflict() && unbound.is_empty(),
            "stored_history_replayed": true, "source_identity_independently_verified": false,
            "annotation_truth_independently_verified": false, "authored_teacher_only": true,
            "human_source_kind_admitted": false, "weights_used": false,
            "unobserved_counts_inferred": false, "numeric_answer_parsed": false,
            "raw_answer_token_persisted": false, "human_semantics_acquired": false, "world_commitment": false,
        }))
    }
    pub fn opaque_count_answer_activate(&mut self, id: &str) -> Res<Value> {
        let s = self.opaque_count_answer_load(id)?;
        let p = Policy::derive(&s.root, &s.entries)?.ok_or("known nonconflicting partial injective mapping required")?;
        self.append(Book::from([(policy_key(id, &p.history_sha256), p.record(id)?)]))?;
        self.opaque_count_answer_status(id)
    }
    pub fn opaque_count_answer_apply(&self, id: &str, world: Value) -> Res<Value> {
        bounded_request(&world)?;
        let s = self.opaque_count_answer_load(id)?;
        let v = version(&s.entries)?;
        let input: WorldInput = serde_json::from_value(world)?;
        let mut out = json!({
            "schema": POLICY_SCHEMA, "id": id, "inquiry_sha256": digest(&s.root)?,
            "history_sha256": digest(&s.entries)?, "exact_input_world_sha256": digest(&input)?,
            "typed_world_sha256": null, "count": null, "answer_token_sha256": null, "policy_sha256": null,
            "supporting_group_sha256": [], "supporting_measurement_sha256": [],
            "source_identity_independently_verified": false, "raw_scene_verified": false,
            "human_source_kind_admitted": false, "finite_partial_mapping_only": true,
            "numeric_answer_parsed": false, "unobserved_counts_inferred": false,
            "human_semantics_acquired": false, "world_commitment": false,
        });
        let w = match World::from_input(&input, s.root.max_count) {
            Ok(w) => w,
            Err(reason) => { out["status"] = json!(reason); return Ok(out); }
        };
        out["typed_world_sha256"] = json!(digest(&w)?);
        out["count"] = json!(w.count());
        if v.conflict() {
            out["status"] = json!("abstain_conflicting_opaque_answer_constraints");
            return Ok(out);
        }
        let Some(p) = s.current else {
            out["status"] = json!("abstain_no_current_opaque_answer_policy");
            return Ok(out);
        };
        out["policy_sha256"] = json!(digest(&p)?);
        let Some(b) = p.bindings.iter().find(|b| b.count == w.count()) else {
            out["status"] = json!("abstain_unmeasured_or_unknown_count_answer");
            return Ok(out);
        };
        out["status"] = json!("conditional_observed_opaque_count_answer");
        out["answer_token_sha256"] = json!(b.answer_token_sha256);
        out["supporting_group_sha256"] = json!(b.supporting_group_sha256);
        out["supporting_measurement_sha256"] = json!(b.supporting_measurement_sha256);
        Ok(out)
    }
    pub fn opaque_count_answer_verify(&self, id: &str, world: Value, receipt: Value) -> Res<Value> {
        bounded_request(&receipt)?;
        let exact = self.opaque_count_answer_apply(id, world)?;
        if exact != receipt { return Err("current exact opaque count answer receipt mismatch".into()); }
        let applied = exact["status"] == "conditional_observed_opaque_count_answer";
        Ok(json!({"schema": POLICY_SCHEMA, "status": if applied {
            "verified_exact_current_opaque_count_answer"
        } else { "verified_exact_current_opaque_count_answer_refusal" },
            "conditional_answer": applied, "refusal_is_not_false": !applied,
            "answer_token_sha256": exact["answer_token_sha256"], "stored_history_replayed": true,
            "source_identity_independently_verified": false, "numeric_answer_parsed": false,
            "human_semantics_acquired": false, "world_commitment": false}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!("idea-a9p-opaque-answer-{}-{}",
                std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
            fs::create_dir(&p).unwrap(); Self(p)
        }
    }
    impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    fn source_pin() -> Value {
        json!({"source_id":"a9p-authored-teacher-lab","source_kind":SOURCE_KIND,
            "artifact_sha256":raw_hash("a9p invented teacher artifact"),
            "license_sha256":raw_hash("a9p authored fixture terms"),
            "declared_domain_receipt_sha256":raw_hash("a9p authored complete world count 0 through 6")})
    }
    fn start_spec() -> Value {
        json!({"opaque_construction_sha256":raw_hash("a9p opaque question construction cx-zeta"),
            "scope":SCOPE,"max_count":6,"source":source_pin(),"persist_inquiry":true})
    }
    fn world(n: usize, total: usize) -> Value {
        let ids = (0..total).map(|i| format!("a9p-invented-object-{i:02}")).collect::<Vec<_>>();
        json!({"scope":SCOPE,"complete_ids":ids,"members":ids.iter().take(n).collect::<Vec<_>>(),
            "nonmembers":ids.iter().skip(n).collect::<Vec<_>>(),"complete_membership":true})
    }
    fn prepared(s: &Store, id: &str, scene: &str, group: &str, n: usize, token: Option<&str>) -> (Value, Value) {
        let w = world(n, 6);
        let projection = s.opaque_count_answer_world(id,w.clone()).unwrap();
        assert_eq!(projection["status"],"conditional_typed_count_world");
        let p = json!({"world":w,"answer_token":token,"source":{
            "source":source_pin(),"row_sha256":raw_hash(&format!("row:{scene}")),
            "group_sha256":raw_hash(group),"scene_sha256":raw_hash(&format!("scene:{scene}")),
            "projection_sha256":raw_hash(&format!("projection:{scene}")),
            "typed_world_sha256":projection["typed_world_sha256"],
            "source_custodian_receipt_sha256":raw_hash(&format!("source:{scene}")),
            "annotation_custodian_receipt_sha256":raw_hash(&format!("annotation:{scene}")),
            "complete_scene_attested":true,"literal_count_membership_attested":true
        }});
        let sealed = s.opaque_count_answer_prepare(id,p.clone()).unwrap();
        let mut req = p;
        req["annotation_packet_sha256"] = sealed["annotation_packet_sha256"].clone();
        req["persist_measurement"] = true.into();
        (req,sealed)
    }
    #[test]
    fn exact_partial_known_unknown_cold_replay_and_privacy() {
        let t=Temp::new(); let path=t.0.join("opaque-answer.grafeo");
        let id="a9p-lab-partial";
        let (last_good, first_req, first_receipt);
        {
            let mut s=Store::open(&path).unwrap();
            let started=s.opaque_count_answer_start(id,start_spec()).unwrap();
            assert_eq!(started["status"],"underdetermined_no_known_answers");
            assert!(s.opaque_count_answer_start("duplicate-binding",start_spec()).is_err());
            assert!(s.opaque_count_answer_activate(id).is_err());
            let (req0,seal0)=prepared(&s,id,"alpha","group-alpha",2,Some("méra:zu"));
            assert_eq!(seal0["answer_token_sha256"],raw_hash("méra:zu"));
            assert_eq!(s.book.len(),1); // preview is read-only
            let mut forged=req0.clone(); forged["answer_token"]=json!("MÉRA:zu");
            assert!(s.opaque_count_answer_observe(id,forged).is_err());
            let mut forged=req0.clone(); forged["source"]["typed_world_sha256"]=json!(raw_hash("wrong"));
            assert!(s.opaque_count_answer_observe(id,forged).is_err());
            let mut forged=req0.clone(); forged["source"]["source"]["source_kind"]=json!("caller_attested_human_count_answer");
            assert!(s.opaque_count_answer_observe(id,forged).is_err());
            assert_eq!(s.book.len(),1);
            first_req=req0.clone(); first_receipt=s.opaque_count_answer_observe(id,req0).unwrap();
            assert_eq!(s.book.len(),2);
            assert_eq!(s.opaque_count_answer_verify_measurement(id,first_req.clone(),first_receipt.clone()).unwrap()["status"],
                "verified_exact_historical_opaque_answer_measurement");
            let mut bad_receipt=first_receipt.clone(); bad_receipt["extraneous"]=true.into();
            assert!(s.opaque_count_answer_verify_measurement(id,first_req.clone(),bad_receipt).is_err());
            assert!(s.opaque_count_answer_observe(id,first_req.clone()).is_err());
            // Same raw token from distinct group at same count supports, not an alias.
            let (req,_)=prepared(&s,id,"beta","group-beta",2,Some("méra:zu"));
            s.opaque_count_answer_observe(id,req).unwrap();
            let (req,_)=prepared(&s,id,"gamma","group-gamma",5,Some("zûn.q"));
            s.opaque_count_answer_observe(id,req).unwrap();
            let (req,_)=prepared(&s,id,"delta","group-delta",3,None);
            s.opaque_count_answer_observe(id,req).unwrap();
            let st=s.opaque_count_answer_status(id).unwrap();
            assert_eq!(st["known_binding_count"],2); assert_eq!(st["known_measurements"],3);
            assert_eq!(st["unknown_measurements"],1); assert_eq!(st["status"],"ready_for_partial_activation");
            s.opaque_count_answer_activate(id).unwrap();
            let apply=s.opaque_count_answer_apply(id,world(2,6)).unwrap();
            assert_eq!(apply["status"],"conditional_observed_opaque_count_answer");
            assert_eq!(apply["answer_token_sha256"],raw_hash("méra:zu"));
            assert_eq!(apply["supporting_group_sha256"].as_array().unwrap().len(),2);
            assert!(s.opaque_count_answer_verify(id,world(2,6),apply.clone()).is_ok());
            for n in [0,1,3,4,6] {
                let r=s.opaque_count_answer_apply(id,world(n,6)).unwrap();
                assert_eq!(r["status"],"abstain_unmeasured_or_unknown_count_answer");
                assert!(r["answer_token_sha256"].is_null());
                assert_eq!(s.opaque_count_answer_verify(id,world(n,6),r).unwrap()["refusal_is_not_false"],true);
            }
            let outside=s.opaque_count_answer_apply(id,world(2,7)).unwrap();
            assert_eq!(outside["status"],"abstain_outside_declared_count_domain");
            let mut invalid=world(2,6); invalid["members"]=json!(["absent-member"]);
            assert_eq!(s.opaque_count_answer_apply(id,invalid).unwrap()["status"],"abstain_incomplete_or_invalid_membership");
            let mut overlap=world(2,6); overlap["nonmembers"][0]=overlap["members"][0].clone();
            assert_eq!(s.opaque_count_answer_apply(id,overlap).unwrap()["status"],"abstain_incomplete_or_invalid_membership");
            // New unknown observation invalidates the historical policy even
            // though it does not change the mathematical mapping.
            let (req,_)=prepared(&s,id,"epsilon","group-epsilon",0,None);
            s.opaque_count_answer_observe(id,req).unwrap();
            assert_eq!(s.opaque_count_answer_apply(id,world(2,6)).unwrap()["status"],"abstain_no_current_opaque_answer_policy");
            assert!(s.opaque_count_answer_verify(id,world(2,6),apply).is_err());
            s.opaque_count_answer_activate(id).unwrap();
            last_good=s.opaque_count_answer_apply(id,world(5,6)).unwrap();
            assert_eq!(last_good["answer_token_sha256"],raw_hash("zûn.q"));
            let book=serde_json::to_string(&s.book).unwrap();
            for raw in ["méra:zu","zûn.q","a9p-invented-object-","group-alpha","row:alpha"] {
                assert!(!book.contains(raw),"raw fixture data persisted");
            }
        }
        let before=fs::read(&path).unwrap();
        {
            let s=Store::open(&path).unwrap();
            assert_eq!(s.opaque_count_answer_apply(id,world(5,6)).unwrap(),last_good);
            assert!(s.opaque_count_answer_verify_measurement(id,first_req,first_receipt).is_ok());
            assert!(s.opaque_count_answer_verify(id,world(5,6),last_good).is_ok());
        }
        assert_eq!(before,fs::read(&path).unwrap());
    }
    #[test]
    fn both_contradiction_kinds_block_all_activation_and_do_not_parse_or_alias() {
        for (id,new_count,new_token,which) in [
            ("a9p-lab-count-conflict",1,"tav-", "count_conflicts"),
            ("a9p-lab-token-conflict",2,"tav", "token_conflicts"),
            ("a9p-lab-space-conflict",1,"tav ", "count_conflicts"),
        ] {
            let t=Temp::new(); let path=t.0.join("opaque-conflict.grafeo");
            {
                let mut s=Store::open(&path).unwrap();
                s.opaque_count_answer_start(id,start_spec()).unwrap();
                let (req,_)=prepared(&s,id,"one","group-one",1,Some("tav"));
                s.opaque_count_answer_observe(id,req).unwrap();
                s.opaque_count_answer_activate(id).unwrap();
                let prior=s.opaque_count_answer_apply(id,world(1,6)).unwrap();
                let (req,_)=prepared(&s,id,"two","group-two",new_count,Some(new_token));
                s.opaque_count_answer_observe(id,req).unwrap();
                let st=s.opaque_count_answer_status(id).unwrap();
                assert_eq!(st["status"],"conflicting_opaque_answer_constraints");
                assert_eq!(st[which].as_array().unwrap().len(),1);
                assert!(s.opaque_count_answer_activate(id).is_err());
                assert!(s.opaque_count_answer_verify(id,world(1,6),prior).is_err());
                let unknown=s.opaque_count_answer_apply(id,world(1,6)).unwrap();
                assert_eq!(unknown["status"],"abstain_conflicting_opaque_answer_constraints");
                assert_eq!(unknown["answer_token_sha256"],Value::Null);
                assert_eq!(s.opaque_count_answer_verify(id,world(1,6),unknown).unwrap()["refusal_is_not_false"],true);
            }
            let bytes=fs::read(&path).unwrap();
            {let s=Store::open(&path).unwrap();
                assert_eq!(s.opaque_count_answer_status(id).unwrap()["status"],"conflicting_opaque_answer_constraints");}
            assert_eq!(bytes,fs::read(&path).unwrap());
        }
    }
    #[test]
    fn separate_human_source_rejected_and_seal_bound_to_exact_receipt() {
        let t=Temp::new(); let path=t.0.join("opaque-answer-rejection.grafeo");
        let mut s=Store::open(&path).unwrap();
        for kind in ["caller_attested_human_count_answer","caller_attested_grounded_count_observation","human"] {
            let mut spec=start_spec();spec["source"]["source_kind"]=json!(kind);
            assert!(s.opaque_count_answer_start("a9p-human-refused",spec).is_err());
        }
        // A syntactically valid authored ID and kind may not launder any
        // reserved human artifact/license/domain pin, even individually.
        for (field, pin) in [("source_id", NLVR_SOURCE), ("artifact_sha256", NLVR_ARTIFACT),
            ("license_sha256", NLVR_LICENSE), ("declared_domain_receipt_sha256", NLVR_DOMAIN)] {
            let mut spec=start_spec();
            spec["source"][field]=json!(pin);
            assert!(s.opaque_count_answer_start("a9p-reserved-pin-refused",spec).is_err());
        }
        let mut renamed=start_spec();
        renamed["source"]["source_id"]=json!("a9p-authored-renamed-reserved-human-source");
        renamed["source"]["artifact_sha256"]=json!(NLVR_ARTIFACT);
        renamed["source"]["license_sha256"]=json!(NLVR_LICENSE);
        renamed["source"]["declared_domain_receipt_sha256"]=json!(NLVR_DOMAIN);
        assert!(s.opaque_count_answer_start("a9p-reserved-all-pins-refused",renamed).is_err());
        assert!(s.book.is_empty());
        let id="a9p-seal-lab";s.opaque_count_answer_start(id,start_spec()).unwrap();
        let (req,_)=prepared(&s,id,"one","sealed-group",1,None);
        let mut bad=req.clone(); bad.as_object_mut().unwrap().remove("answer_token");
        assert!(s.opaque_count_answer_observe(id,bad).is_err());
        let mut bad=req.clone();bad["answer_token"]=json!("keq"); // sealed null != token
        assert!(s.opaque_count_answer_observe(id,bad).is_err());
        let mut bad=req.clone();bad["world"]["complete_ids"].as_array_mut().unwrap().reverse();
        assert!(s.opaque_count_answer_observe(id,bad).is_err()); // same set, different exact input
        let mut bad=req.clone();bad["source"]["group_sha256"]=json!(raw_hash("wrong-group"));
        assert!(s.opaque_count_answer_observe(id,bad).is_err());
        let mut bad=req.clone();bad["source"]["complete_scene_attested"]=false.into();
        assert!(s.opaque_count_answer_observe(id,bad).is_err());
        let mut bad=req.clone();bad["unexpected_field"]=0.into();
        assert!(s.opaque_count_answer_observe(id,bad).is_err());
        assert_eq!(s.book.len(),1);
        s.opaque_count_answer_observe(id,req).unwrap();
        assert!(s.opaque_count_answer_activate(id).is_err());
        assert_eq!(s.opaque_count_answer_status(id).unwrap()["unknown_measurements"],1);
    }
    #[test]
    fn exact_utf8_raw_opaque_hash_and_empty_unknown_boundary() {
        assert_ne!(answer_hash(&Some("é".into())).unwrap(),answer_hash(&Some("e\u{301}".into())).unwrap());
        assert_ne!(answer_hash(&Some("tav".into())).unwrap(),answer_hash(&Some("tav ".into())).unwrap());
        assert_eq!(answer_hash(&Some("007".into())).unwrap(),Some(raw_hash("007")));
        assert_ne!(answer_hash(&Some("007".into())).unwrap(),answer_hash(&Some("7".into())).unwrap());
        assert!(answer_hash(&Some(String::new())).is_err());
        assert_eq!(answer_hash(&None).unwrap(),None);
        let w:WorldInput=serde_json::from_value(world(0,0)).unwrap();
        assert_eq!(World::from_input(&w,0).unwrap().count(),0);
    }
}
