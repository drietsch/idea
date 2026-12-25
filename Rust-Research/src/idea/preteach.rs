//! Full licensed WordNet 3.0 lexical seed. The source defines proposed
//! senses and semantic/lexical pointers, not grounded truth or neural
//! parameters. Keep its immutable graph separate from learned observations.
use super::{Book, Res, Store, rec, sha};
use grafeo::{GrafeoDB, NodeId, Value as V, database::BatchEdge};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Sense {
    sid: String,
    pos: String,
    lex_file: String,
    lemmas: Vec<(String, String)>,
    gloss: String,
    frames: Vec<(String, String)>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
struct Link {
    source: String,
    target: String,
    symbol: String,
    word_indices: String,
}
#[derive(Default)]
struct Corpus {
    senses: BTreeMap<String, Sense>,
    links: Vec<Link>,
    words: BTreeMap<String, BTreeSet<String>>,
    morph: BTreeMap<(String, String), Vec<String>>,
    source_files: BTreeMap<String, String>,
    license: String,
}
fn file_sha(p: &Path) -> Res<String> {
    let mut f = fs::File::open(p)?;
    let mut h = Sha256::new();
    let mut b = [0u8; 65536];
    loop {
        let n = f.read(&mut b)?;
        if n == 0 {
            break;
        }
        h.update(&b[..n])
    }
    Ok(format!("{:x}", h.finalize()))
}
fn norm(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
}
fn pos_id(s: &str) -> &str {
    if s == "s" { "a" } else { s }
}
fn read_corpus(root: &Path) -> Res<Corpus> {
    let mut c = Corpus::default();
    let dict = root.join("dict");
    c.license = fs::read_to_string(root.join("LICENSE"))?;
    if !c
        .license
        .contains("WordNet 3.0 Copyright 2006 by Princeton University")
    {
        return Err("expected original WordNet 3.0 license".into());
    }
    c.source_files
        .insert("LICENSE".into(), file_sha(&root.join("LICENSE"))?);
    for (pos, name) in [("n", "noun"), ("v", "verb"), ("a", "adj"), ("r", "adv")] {
        let f = dict.join(format!("data.{name}"));
        c.source_files.insert(format!("data.{name}"), file_sha(&f)?);
        for line in fs::read_to_string(&f)?.lines() {
            if !line.as_bytes().first().is_some_and(|b| b.is_ascii_digit()) {
                continue;
            }
            let (fields, gloss) = line
                .split_once('|')
                .ok_or("missing WordNet gloss delimiter")?;
            let t: Vec<_> = fields.split_whitespace().collect();
            if t.len() < 5 {
                return Err("short WordNet data line".into());
            }
            let sid = format!("{pos}:{}", t[0]);
            let n = usize::from_str_radix(t[3], 16)?;
            let mut lemmas = vec![];
            for j in 0..n {
                let word = t.get(4 + 2 * j).ok_or("missing lemma")?.to_string();
                let lex = t.get(5 + 2 * j).ok_or("missing lex id")?.to_string();
                c.words.entry(norm(&word)).or_default().insert(sid.clone());
                lemmas.push((word, lex));
            }
            let start = 4 + 2 * n;
            let p: usize = t.get(start).ok_or("missing pointer count")?.parse()?;
            for j in 0..p {
                let i = start + 1 + 4 * j;
                let symbol = t.get(i).ok_or("missing pointer symbol")?.to_string();
                let target = format!(
                    "{}:{}",
                    pos_id(t.get(i + 2).ok_or("pointer pos")?),
                    t.get(i + 1).ok_or("target offset")?
                );
                let word_indices = t.get(i + 3).ok_or("pointer source/target")?.to_string();
                c.links.push(Link {
                    source: sid.clone(),
                    target,
                    symbol,
                    word_indices,
                });
            }
            let mut frames = vec![];
            let end = start + 1 + 4 * p;
            if pos == "v" {
                let n: usize = t.get(end).ok_or("verb frame count")?.parse()?;
                for j in 0..n {
                    let i = end + 1 + 3 * j;
                    if t.get(i) != Some(&"+") {
                        return Err("invalid verb frame".into());
                    }
                    frames.push((t[i + 1].into(), t[i + 2].into()));
                }
            }
            let s = Sense {
                sid: sid.clone(),
                pos: t[2].into(),
                lex_file: t[1].into(),
                lemmas,
                gloss: gloss.trim().into(),
                frames,
            };
            if c.senses.insert(sid, s).is_some() {
                return Err("duplicate WordNet sense".into());
            }
        }
        let f = dict.join(format!("{name}.exc"));
        c.source_files.insert(format!("{name}.exc"), file_sha(&f)?);
        for line in fs::read_to_string(f)?.lines() {
            let t: Vec<_> = line.split_whitespace().collect();
            if t.len() < 2 {
                continue;
            }
            c.morph
                .entry((pos.into(), norm(t[0])))
                .or_default()
                .extend(t[1..].iter().map(|s| norm(s)));
        }
    }
    for v in c.morph.values_mut() {
        v.sort();
        v.dedup();
    }
    c.links.sort();
    if c.links
        .iter()
        .any(|e| !c.senses.contains_key(&e.source) || !c.senses.contains_key(&e.target))
    {
        return Err("unresolved WordNet target".into());
    }
    Ok(c)
}
fn props(p: &[(&str, String)]) -> HashMap<grafeo::store::PropertyKey, V> {
    p.iter()
        .map(|(k, v)| ((*k).into(), V::from(v.as_str())))
        .collect()
}
fn meta(c: &Corpus) -> Res<Value> {
    Ok(
        json!({"source":"Princeton WordNet 3.0","status":"pre_taught_lexical_prior_not_empirical_entailment","source_files":c.source_files,"synsets":c.senses.len(),"glosses":c.senses.values().filter(|s|!s.gloss.is_empty()).count(),"lexemes":c.words.len(),"sense_memberships":c.words.values().map(BTreeSet::len).sum::<usize>(),"typed_pointers":c.links.len(),"morphological_exceptions":c.morph.len(),"verb_frames":c.senses.values().map(|s|s.frames.len()).sum::<usize>(),"semantic_sha":sha(&(&c.senses,&c.links,&c.words,c.morph.iter().collect::<Vec<_>>()))?}),
    )
}
fn build(c: &Corpus, path: &Path) -> Res<Value> {
    let db = GrafeoDB::open(path)?;
    let mut sid = BTreeMap::<String, NodeId>::new();
    let mut wid = BTreeMap::<String, NodeId>::new();
    let sense_rows: Vec<_> = c.senses.iter().collect();
    for chunk in sense_rows.chunks(4000) {
        let rows = chunk
            .iter()
            .map(|(k, s)| {
                props(&[
                    ("sid", (*k).clone()),
                    ("record", serde_json::to_string(s).unwrap()),
                ])
            })
            .collect();
        let ids = db.batch_create_nodes_with_props("WN3Sense", rows)?;
        for ((k, _), id) in chunk.iter().zip(ids) {
            sid.insert((*k).clone(), id);
        }
    }
    let word_rows: Vec<_> = c.words.iter().collect();
    for chunk in word_rows.chunks(4000) {
        let ids = db.batch_create_nodes_with_props(
            "WN3Word",
            chunk
                .iter()
                .map(|(w, _)| props(&[("word", (*w).clone())]))
                .collect(),
        )?;
        for ((k, _), id) in chunk.iter().zip(ids) {
            wid.insert((*k).clone(), id);
        }
    }
    let mut edges = Vec::new();
    for (w, ss) in &c.words {
        for s in ss {
            edges.push(BatchEdge::new(wid[w], sid[s], "HAS_SENSE"));
            if edges.len() == 8000 {
                db.batch_create_edges(std::mem::take(&mut edges))?;
            }
        }
    }
    if !edges.is_empty() {
        db.batch_create_edges(std::mem::take(&mut edges))?;
    }
    for e in &c.links {
        edges.push(
            BatchEdge::new(sid[&e.source], sid[&e.target], "LEXICAL_POINTER").with_properties([
                ("symbol", V::from(e.symbol.as_str())),
                ("word_indices", V::from(e.word_indices.as_str())),
            ]),
        );
        if edges.len() == 8000 {
            db.batch_create_edges(std::mem::take(&mut edges))?;
        }
    }
    if !edges.is_empty() {
        db.batch_create_edges(edges)?;
    }
    let morph: Vec<_> = c.morph.iter().collect();
    for chunk in morph.chunks(4000) {
        db.batch_create_nodes_with_props(
            "WN3Morph",
            chunk
                .iter()
                .map(|((pos, w), base)| {
                    props(&[
                        ("word", w.clone()),
                        ("pos", pos.clone()),
                        ("base", serde_json::to_string(base).unwrap()),
                    ])
                })
                .collect(),
        )?;
    }
    let m = meta(c)?;
    db.create_node_with_props(
        &["WN3Manifest"],
        [("record", V::from(serde_json::to_string(&m)?.as_str()))],
    )?;
    db.close()?;
    Ok(m)
}
/// Compare every cold graph sense record, lexical link and typed pointer
/// to the original independently parsed corpus. No selected-match shortcut.
fn verify(c: &Corpus, path: &Path) -> Res<()> {
    let db = GrafeoDB::open_read_only(path)?;
    let s = db.session();
    let mut got = BTreeMap::new();
    for row in s
        .execute("MATCH (n:WN3Sense) RETURN n.sid,n.record")?
        .into_rows()
    {
        let sid = row[0].as_str().ok_or("sense id")?.to_owned();
        let v: Sense = serde_json::from_str(row[1].as_str().ok_or("sense record")?)?;
        if got.insert(sid, v).is_some() {
            return Err("duplicate cold sense".into());
        }
    }
    if got != c.senses {
        return Err("cold WordNet sense mismatch".into());
    }
    drop(got);
    let mut words = BTreeMap::<String, BTreeSet<String>>::new();
    let mut n = 0;
    for row in s
        .execute("MATCH (w:WN3Word)-[:HAS_SENSE]->(n:WN3Sense) RETURN w.word,n.sid")?
        .into_rows()
    {
        if !words
            .entry(row[0].as_str().ok_or("lexeme")?.into())
            .or_default()
            .insert(row[1].as_str().ok_or("linked sense")?.into())
        {
            return Err("duplicate sense membership".into());
        }
        n += 1
    }
    if words != c.words || n != c.words.values().map(BTreeSet::len).sum::<usize>() {
        return Err("cold WordNet memberships mismatch".into());
    }
    drop(words);
    let mut links = vec![];
    for row in s.execute("MATCH (a:WN3Sense)-[e:LEXICAL_POINTER]->(b:WN3Sense) RETURN a.sid,b.sid,e.symbol,e.word_indices")?.into_rows(){
  links.push(Link{source:row[0].as_str().ok_or("source")?.into(),target:row[1].as_str().ok_or("target")?.into(),symbol:row[2].as_str().ok_or("symbol")?.into(),word_indices:row[3].as_str().ok_or("word indices")?.into()});
 }
    links.sort();
    if links != c.links {
        return Err("cold WordNet typed pointers mismatch".into());
    }
    drop(links);
    let mut morph = BTreeMap::new();
    for row in s
        .execute("MATCH (n:WN3Morph) RETURN n.pos,n.word,n.base")?
        .into_rows()
    {
        let k = (
            row[0].as_str().ok_or("pos")?.to_owned(),
            row[1].as_str().ok_or("word")?.to_owned(),
        );
        if morph
            .insert(
                k,
                serde_json::from_str::<Vec<String>>(row[2].as_str().ok_or("base")?)?,
            )
            .is_some()
        {
            return Err("duplicate morphology".into());
        }
    }
    if morph != c.morph {
        return Err("cold morphology mismatch".into());
    }
    let manifests = s
        .execute("MATCH (n:WN3Manifest) RETURN n.record")?
        .into_rows();
    if manifests.len() != 1
        || serde_json::from_str::<Value>(manifests[0][0].as_str().ok_or("manifest")?)? != meta(c)?
    {
        return Err("cold manifest mismatch".into());
    }
    drop(s);
    db.close()?;
    Ok(())
}
impl Store {
    fn lexical_file(&self) -> PathBuf {
        self.db_path.with_extension("wordnet.grafeo")
    }
    pub fn wordnet_preteach(&mut self, root: &Path) -> Res<Value> {
        let c = read_corpus(root)?;
        let dest = self.lexical_file();
        if dest.exists() {
            verify(&c, &dest)?;
        } else {
            let tmp = dest.with_extension(format!("build-{}.grafeo", std::process::id()));
            if tmp.exists() {
                return Err(
                    "prehistoric incomplete lexical build exists; use a clean workspace".into(),
                );
            }
            build(&c, &tmp)?;
            verify(&c, &tmp)?;
            fs::rename(tmp, &dest)?;
        }
        let license_path = dest.with_extension("LICENSE.txt");
        fs::write(&license_path, c.license.as_bytes())?;
        let mut m = meta(&c)?;
        m["graph_file_sha"] = json!(file_sha(&dest)?);
        m["license_sha"] = json!(file_sha(&license_path)?);
        let mut b = Book::new();
        b.insert(
            "source:wordnet3.0-full".into(),
            rec("IdeaLexicalCorpus", m.clone(), &[]),
        );
        let inserted = self.append(b)?;
        Ok(json!({"inserted":inserted,"preteach":m,"verified":true}))
    }
    pub(super) fn lexical_db(&self) -> Res<Option<GrafeoDB>> {
        let Some(r) = self.book.get("source:wordnet3.0-full") else {
            return Ok(None);
        };
        let p = self.lexical_file();
        if file_sha(&p)?
            != r.value["graph_file_sha"]
                .as_str()
                .ok_or("missing lexical fingerprint")?
            || file_sha(&p.with_extension("LICENSE.txt"))?
                != r.value["license_sha"]
                    .as_str()
                    .ok_or("missing license fingerprint")?
        {
            return Err("lexical corpus file or license fingerprint mismatch".into());
        }
        Ok(Some(GrafeoDB::open_read_only(p)?))
    }
    pub fn define(&self, word: &str) -> Res<Value> {
        let word = norm(word);
        if word.is_empty() || word.len() > 160 {
            return Err("invalid dictionary word".into());
        }
        let Some(db) = self.lexical_db()? else {
            return Ok(json!({"answer":null,"status":"lexical_corpus_not_pre_taught","term":word}));
        };
        let s = db.session();
        let mut forms = BTreeSet::from([word.clone()]);
        let params = |w: &str| HashMap::from([("word".into(), V::from(w))]);
        let mut senses = BTreeMap::<String, Sense>::new();
        for row in s
            .execute_with_params(
                "MATCH (m:WN3Morph {word:$word}) RETURN m.base",
                params(&word),
            )?
            .into_rows()
        {
            forms.extend(serde_json::from_str::<Vec<String>>(
                row[0].as_str().ok_or("morph base")?,
            )?)
        }
        let mut matched = BTreeMap::<String, BTreeSet<String>>::new();
        let query_forms = |forms: &BTreeSet<String>,
                           senses: &mut BTreeMap<String, Sense>,
                           matched: &mut BTreeMap<String, BTreeSet<String>>|
         -> Res<()> {
            for w in forms {
                for row in s
                    .execute_with_params(
                        "MATCH (w:WN3Word {word:$word})-[:HAS_SENSE]->(n:WN3Sense) RETURN n.record",
                        params(w),
                    )?
                    .into_rows()
                {
                    let v: Sense = serde_json::from_str(row[0].as_str().ok_or("sense record")?)?;
                    matched.entry(v.sid.clone()).or_default().insert(w.clone());
                    senses.insert(v.sid.clone(), v);
                }
            }
            Ok(())
        };
        query_forms(&forms, &mut senses, &mut matched)?;
        // Only fall back to regular orthographic candidates when exact and
        // source exception lookups are empty. Never pick an arbitrary sense.
        if senses.is_empty() {
            let mut fallback = BTreeSet::new();
            for (old, new) in [
                ("s", ""),
                ("es", ""),
                ("ies", "y"),
                ("ing", ""),
                ("ing", "e"),
                ("ed", ""),
                ("ed", "e"),
            ] {
                if word.len() > old.len() + 1 && word.ends_with(old) {
                    fallback.insert(format!("{}{}", &word[..word.len() - old.len()], new));
                }
            }
            query_forms(&fallback, &mut senses, &mut matched)?;
        }
        let total = senses.len();
        let mut output = vec![];
        for (sid, x) in senses.into_iter().take(48) {
            let params = HashMap::from([("sid".into(), V::from(sid.as_str()))]);
            let mut pointers = vec![];
            for row in s.execute_with_params("MATCH (n:WN3Sense {sid:$sid})-[e:LEXICAL_POINTER]->(t:WN3Sense) RETURN e.symbol,e.word_indices,t.record",params)?.into_rows(){
    let t:Sense=serde_json::from_str(row[2].as_str().ok_or("target")?)?;
    pointers.push(json!({"symbol":row[0].as_str(),"word_indices":row[1].as_str(),"target":t.sid,"lemmas":t.lemmas.iter().map(|(w,_)|w).collect::<Vec<_>>() }));
   }
            let count = pointers.len();
            pointers.truncate(30);
            output.push(json!({"id":x.sid,"matched_forms":matched[&x.sid],"part_of_speech":x.pos,"lemmas":x.lemmas,"gloss":x.gloss,"verb_frames":x.frames,"pointers":pointers,"pointer_count":count}));
        }
        drop(s);
        db.close()?;
        Ok(
            json!({"answer":null,"status":if total==0{"unknown_lexeme"}else if total==1{"lexical_sense_prior"}else{"multiple_lexical_senses"},"term":word,"sense_count":total,"senses":output,"source":"Princeton WordNet 3.0","provenance":"source:wordnet3.0-full","grounded":false,"note":"Dictionary senses are candidates. Context and observation must justify any grounded claim."}),
        )
    }
    pub(super) fn lexical_question(&self, q: &str) -> Res<Option<Value>> {
        let q = q.trim().trim_end_matches('?').trim();
        let lower = q.to_lowercase();
        let term = if let Some(s) = lower
            .strip_prefix("what does ")
            .and_then(|s| s.strip_suffix(" mean"))
        {
            Some(s)
        } else if let Some(s) = lower.strip_prefix("define ") {
            Some(s)
        } else if let Some(t) = lower.strip_prefix("what is the meaning of ") {
            Some(t)
        } else if self.book.contains_key("source:wordnet3.0-full") {
            lower
                .strip_prefix("what is a ")
                .or_else(|| lower.strip_prefix("what is an "))
                .filter(|t| t.split_whitespace().count() == 1)
        } else {
            None
        };
        if let Some(t) = term {
            return Ok(Some(self.define(t.trim_matches(['"', '\'']))?));
        }
        Ok(None)
    }
}
