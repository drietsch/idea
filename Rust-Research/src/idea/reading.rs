//! Span procedures with explicit byte-offset evidence. Discrete program
//! selection from answer feedback, no memorized training answers or neural weights.
use super::{Book, Res, Store, rec, sha};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{BufRead, Write};
#[derive(Default)]
struct Lex {
    senses: HashMap<String, Vec<String>>,
    types: HashMap<String, u16>,
    parents: HashMap<String, Vec<String>>,
    morph: HashMap<String, Vec<String>>,
}
const PERSON: u16 = 1;
const PLACE: u16 = 2;
const TIME: u16 = 4;
const QUANTITY: u16 = 8;
const GROUP: u16 = 16;
impl Lex {
    fn load(store: &Store) -> Res<Self> {
        let mut out = Self::default();
        let Some(db) = store.lexical_db()? else {
            return Ok(out);
        };
        let session = db.session();
        for row in session
            .execute("MATCH (n:WN3Sense) RETURN n.record")?
            .into_rows()
        {
            let v: Value = serde_json::from_str(row[0].as_str().ok_or("missing WordNet record")?)?;
            let sid = v["sid"].as_str().ok_or("missing sense")?.to_owned();
            let typ = match v["lex_file"].as_str().unwrap_or("") {
                "18" => PERSON,
                "15" => PLACE,
                "28" => TIME,
                "23" => QUANTITY,
                "14" => GROUP,
                _ => 0,
            };
            for l in v["lemmas"].as_array().ok_or("missing lemmas")? {
                let w = l[0].as_str().ok_or("missing lemma")?.to_lowercase();
                if w.contains('_') {
                    continue;
                }
                out.senses.entry(w.clone()).or_default().push(sid.clone());
                *out.types.entry(w).or_default() |= typ;
            }
        }
        for row in session
            .execute(
                "MATCH (n:WN3Sense)-[e:LEXICAL_POINTER]->(t:WN3Sense) RETURN n.sid,e.symbol,t.sid",
            )?
            .into_rows()
        {
            if matches!(row[1].as_str(), Some("@" | "@i")) {
                out.parents
                    .entry(row[0].as_str().ok_or("source")?.into())
                    .or_default()
                    .push(row[2].as_str().ok_or("target")?.into());
            }
        }
        for row in session
            .execute("MATCH (n:WN3Morph) RETURN n.word,n.base")?
            .into_rows()
        {
            let w = row[0].as_str().ok_or("morph word")?.to_owned();
            out.morph
                .entry(w)
                .or_default()
                .extend(serde_json::from_str::<Vec<String>>(
                    row[1].as_str().ok_or("morph base")?,
                )?);
        }
        drop(session);
        db.close()?;
        Ok(out)
    }
    fn forms(&self, w: &str) -> Vec<String> {
        let mut v = vec![w.to_string()];
        if let Some(forms) = self.morph.get(w) {
            v.extend(forms.iter().cloned())
        }
        for (s, r) in [
            ("ies", "y"),
            ("s", ""),
            ("es", ""),
            ("ed", ""),
            ("ed", "e"),
            ("ing", ""),
            ("ing", "e"),
        ] {
            if w.len() > s.len() + 2 && w.ends_with(s) {
                let x = format!("{}{r}", &w[..w.len() - s.len()]);
                if self.senses.contains_key(&x) {
                    v.push(x)
                }
            }
        }
        v
    }
    fn sense_set(&self, w: &str) -> HashSet<String> {
        self.forms(w)
            .iter()
            .filter_map(|x| self.senses.get(x))
            .flatten()
            .cloned()
            .collect()
    }
    fn isa(&self, w: &str, head: &HashSet<String>) -> bool {
        if head.is_empty() {
            return false;
        }
        let mut level = self.sense_set(w);
        let mut visited = level.clone();
        for _ in 0..4 {
            if !level.is_disjoint(head) {
                return true;
            }
            let next: HashSet<_> = level
                .iter()
                .filter_map(|s| self.parents.get(s))
                .flatten()
                .filter(|s| !visited.contains(*s))
                .cloned()
                .collect();
            visited.extend(next.iter().cloned());
            level = next;
            if level.is_empty() {
                break;
            }
        }
        false
    }
    fn typ(&self, w: &str) -> u16 {
        self.forms(w)
            .iter()
            .filter_map(|x| self.types.get(x))
            .fold(0, |a, b| a | *b)
    }
}
#[derive(Clone, Debug)]
struct Tok {
    start: usize,
    end: usize,
    low: String,
    cap: bool,
    num: bool,
}
fn tokens(s: &str) -> Vec<Tok> {
    let mut out = vec![];
    let mut start = None;
    for (i, c) in s.char_indices().chain(std::iter::once((s.len(), ' '))) {
        if c.is_alphanumeric() {
            if start.is_none() {
                start = Some(i)
            }
        } else if let Some(b) = start.take() {
            let w = &s[b..i];
            out.push(Tok {
                start: b,
                end: i,
                low: w.to_lowercase(),
                cap: w.chars().next().is_some_and(char::is_uppercase),
                num: w.chars().all(|c| c.is_ascii_digit()),
            })
        }
    }
    out
}
fn stop(s: &str) -> bool {
    matches!(
        s,
        "a" | "an"
            | "the"
            | "of"
            | "in"
            | "on"
            | "at"
            | "to"
            | "for"
            | "with"
            | "by"
            | "from"
            | "and"
            | "or"
            | "as"
            | "is"
            | "are"
            | "was"
            | "were"
            | "be"
            | "been"
            | "being"
            | "do"
            | "does"
            | "did"
            | "has"
            | "have"
            | "had"
            | "it"
            | "its"
            | "that"
            | "this"
            | "which"
            | "who"
            | "whom"
            | "what"
            | "where"
            | "when"
            | "why"
            | "how"
            | "many"
            | "much"
            | "some"
            | "their"
            | "his"
            | "her"
            | "they"
            | "he"
            | "she"
            | "there"
            | "than"
            | "about"
            | "into"
            | "after"
            | "before"
            | "during"
            | "would"
            | "could"
            | "can"
            | "will"
            | "not"
    )
}
fn boundary(s: &str) -> bool {
    matches!(
        s,
        "and"
            | "or"
            | "but"
            | "which"
            | "that"
            | "who"
            | "was"
            | "is"
            | "are"
            | "were"
            | "has"
            | "have"
            | "had"
            | "of"
            | "in"
            | "on"
            | "at"
            | "to"
            | "for"
            | "with"
            | "by"
            | "from"
            | "as"
    )
}
fn numword(s: &str) -> bool {
    matches!(
        s,
        "one"
            | "two"
            | "three"
            | "four"
            | "five"
            | "six"
            | "seven"
            | "eight"
            | "nine"
            | "ten"
            | "eleven"
            | "twelve"
            | "hundred"
            | "thousand"
            | "million"
            | "billion"
            | "percent"
            | "first"
            | "second"
            | "third"
    )
}
fn month(s: &str) -> bool {
    matches!(
        s,
        "january"
            | "february"
            | "march"
            | "april"
            | "may"
            | "june"
            | "july"
            | "august"
            | "september"
            | "october"
            | "november"
            | "december"
    )
}
fn stem(s: &str) -> &str {
    if s.len() > 4 && s.ends_with('s') {
        &s[..s.len() - 1]
    } else {
        s
    }
}
fn subframe(q: &[Tok], f: &str) -> String {
    let b = q.get(1).map(|t| t.low.as_str()).unwrap_or("");
    let c = q.get(2).map(|t| t.low.as_str()).unwrap_or("");
    let kind = if q.iter().any(|t| t.low == "by") && matches!(f, "who" | "what") {
        "by"
    } else if matches!(b, "is" | "are" | "was" | "were" | "be") {
        "copula"
    } else if matches!(
        b,
        "do" | "does" | "did" | "has" | "have" | "had" | "will" | "would" | "can" | "could"
    ) {
        "auxiliary"
    } else if matches!(c, "is" | "are" | "was" | "were" | "be") {
        "nominal_copula"
    } else if matches!(
        c,
        "do" | "does" | "did" | "has" | "have" | "had" | "will" | "would" | "can" | "could"
    ) {
        "nominal_auxiliary"
    } else {
        "direct"
    };
    format!("{f}:{kind}")
}
fn frame(q: &[Tok]) -> String {
    let a = q.first().map(|t| t.low.as_str()).unwrap_or("");
    let b = q.get(1).map(|t| t.low.as_str()).unwrap_or("");
    match (a, b) {
        ("how", "many" | "much") => "quantity",
        ("how", "long" | "old") => "duration",
        ("what" | "which", "year" | "date" | "month" | "day" | "time") => "when",
        ("what" | "which", "city" | "country" | "state" | "place" | "region" | "location") => {
            "where"
        }
        ("what" | "which", "person" | "man" | "woman") => "who",
        ("who" | "whom", _) => "who",
        ("when", _) => "when",
        ("where", _) => "where",
        ("why", _) => "why",
        ("how", _) => "how",
        ("what", _) => "what",
        ("which", _) => "which",
        _ => "other",
    }
    .into()
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Row {
    pub id: String,
    pub context: String,
    pub question: String,
    pub answers: Vec<String>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Program {
    lexical: bool,
    rank: u8,
    gate: u8,
    require: u8,
}
fn programs(lexical: bool) -> Vec<Program> {
    let mut p = vec![];
    for rank in 0..15 {
        for gate in [0, 1, 2, 3, 5, 6, 7] {
            p.push(Program {
                lexical,
                rank,
                gate,
                require: 0,
            });
        }
    }
    for require in 1..=8 {
        for rank in [5, 7, 9, 10, 11, 12, 13, 14] {
            for gate in [0, 5, 6] {
                p.push(Program {
                    lexical,
                    rank,
                    gate,
                    require,
                });
            }
        }
    }
    p.push(Program {
        lexical,
        rank: 0,
        gate: 4,
        require: 0,
    });
    p
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Span {
    start: usize,
    end: usize,
    sentence_start: usize,
    sentence_end: usize,
    anchors: usize,
    anchor_total: usize,
}
#[derive(Clone)]
struct Candidate {
    span: Span,
    typed: usize,
    cap: usize,
    chunk: usize,
    dist: usize,
    len: usize,
    exact: usize,
    role: usize,
    head: usize,
    purity: usize,
    rarity: usize,
    nounlike: usize,
    anchor_bound: usize,
    punct: usize,
    proper: usize,
    shape: usize,
}
fn rank(c: &Candidate, r: u8) -> [usize; 11] {
    let a = c.span.anchors;
    let d = 1000usize.saturating_sub(c.dist);
    let short = 20usize.saturating_sub(c.len);
    match r {
        0 => [
            a, c.typed, c.chunk, c.cap, d, short, c.exact, c.role, c.head, c.purity, c.rarity,
        ],
        1 => [
            a, c.typed, c.cap, c.chunk, d, c.len, c.exact, c.role, c.head, c.purity, c.rarity,
        ],
        2 => [
            a, c.chunk, d, c.typed, c.cap, c.len, c.exact, c.role, c.head, c.purity, c.rarity,
        ],
        3 => [
            a, d, c.typed, c.chunk, c.cap, short, c.exact, c.role, c.head, c.purity, c.rarity,
        ],
        4 => [
            a, c.typed, d, c.cap, c.chunk, short, c.exact, c.role, c.head, c.purity, c.rarity,
        ],
        5 => [
            c.exact, a, c.typed, c.purity, c.role, c.chunk, d, short, c.head, c.cap, c.rarity,
        ],
        6 => [
            c.exact, c.rarity, a, c.role, c.typed, c.purity, c.chunk, d, c.head, c.cap, short,
        ],
        7 => [
            c.exact, a, c.head, c.typed, c.purity, c.chunk, c.role, d, c.cap, short, c.rarity,
        ],
        8 => [
            c.exact, a, c.typed, c.purity, c.chunk, c.role, d, c.head, c.cap, c.len, c.rarity,
        ],
        9 => [
            c.exact, a, c.role, c.chunk, d, c.head, c.typed, c.purity, c.cap, c.len, c.rarity,
        ],
        10 => [
            c.exact,
            a,
            c.punct,
            c.nounlike,
            c.chunk,
            c.anchor_bound,
            c.role,
            c.typed,
            d,
            short,
            c.cap,
        ],
        11 => [
            c.exact,
            a,
            c.role,
            c.anchor_bound,
            c.nounlike,
            c.chunk,
            c.punct,
            c.typed,
            d,
            c.proper,
            short,
        ],
        12 => [
            c.exact,
            a,
            c.head,
            c.nounlike,
            c.anchor_bound,
            c.chunk,
            c.punct,
            c.role,
            d,
            c.proper,
            short,
        ],
        13 => [
            c.exact,
            a,
            c.typed,
            c.shape,
            c.proper,
            c.anchor_bound,
            c.chunk,
            c.role,
            c.punct,
            d,
            c.len,
        ],
        _ => [
            c.exact,
            a,
            c.anchor_bound,
            c.role,
            c.punct,
            c.chunk,
            c.nounlike,
            c.typed,
            d,
            c.proper,
            short,
        ],
    }
}
fn candidates(context: &str, question: &str, lex: &Lex, use_lex: bool) -> (String, Vec<Candidate>) {
    let ts = tokens(context);
    let qs = tokens(question);
    let f = frame(&qs);
    if ts.len() > 4096 || qs.len() > 128 {
        return (f, vec![]);
    }
    if ts.is_empty() {
        return (f, vec![]);
    }
    let qset: BTreeSet<_> = qs
        .iter()
        .filter(|t| !stop(&t.low))
        .map(|t| t.low.as_str())
        .collect();
    let q: Vec<_> = qset.into_iter().collect();
    let n = q.len();
    if n == 0 {
        return (f, vec![]);
    }
    let senses: Vec<_> = q
        .iter()
        .map(|s| {
            if use_lex {
                lex.sense_set(s)
            } else {
                HashSet::new()
            }
        })
        .collect();
    let mut matches = vec![];
    let mut ex = vec![];
    let mut types = vec![];
    let head = if use_lex && matches!(f.as_str(), "which" | "what") {
        qs.get(1)
            .filter(|t| !stop(&t.low))
            .map(|t| lex.sense_set(&t.low))
            .unwrap_or_default()
    } else {
        HashSet::new()
    };
    let subject = matches!(f.as_str(), "who" | "what" | "which")
        && qs.get(1).is_some_and(|t| {
            !matches!(
                t.low.as_str(),
                "is" | "are"
                    | "was"
                    | "were"
                    | "did"
                    | "does"
                    | "do"
                    | "has"
                    | "have"
                    | "can"
                    | "could"
                    | "will"
                    | "would"
            )
        });
    let mut isa_cache = HashMap::new();
    let mut nounish = vec![];
    for t in &ts {
        let forms = if use_lex {
            lex.forms(&t.low)
        } else {
            vec![t.low.clone()]
        };
        let exact: Vec<_> = q
            .iter()
            .enumerate()
            .filter(|(_, w)| stem(w) == stem(&t.low) || forms.iter().any(|a| a == **w))
            .map(|(i, _)| i)
            .collect();
        let mut m = exact.clone();
        if use_lex && !stop(&t.low) {
            let ss = lex.sense_set(&t.low);
            if !ss.is_empty() {
                for (i, other) in senses.iter().enumerate() {
                    if !m.contains(&i) && !ss.is_disjoint(other) {
                        m.push(i)
                    }
                }
            }
        }
        let nn = if use_lex {
            lex.forms(&t.low)
                .iter()
                .filter_map(|w| lex.senses.get(w))
                .flatten()
                .any(|sid| sid.starts_with("n:") || sid.starts_with("a:"))
        } else {
            !stop(&t.low)
        };
        nounish.push(nn || t.cap || t.num);
        matches.push(m);
        ex.push(exact);
        types.push(if use_lex { lex.typ(&t.low) } else { 0 });
    }
    let mut sentences = vec![];
    let mut start = 0;
    for i in 0..ts.len() {
        let end = i + 1 == ts.len() || {
            let gap = &context[ts[i].end..ts[i + 1].start];
            gap.contains(['!', '?', '\n'])
                || gap.contains('.')
                    && !(ts[i].num && ts[i + 1].num)
                    && !(ts[i].cap && ts[i].low.len() == 1)
        };
        if end {
            sentences.push((start, i + 1));
            start = i + 1;
        }
    }
    let mut out = vec![];
    let freq: Vec<_> = (0..n)
        .map(|i| ex.iter().filter(|m| m.contains(&i)).count())
        .collect();
    for (s, e) in sentences {
        let covered: HashSet<_> = matches[s..e].iter().flatten().copied().collect();
        let exact: HashSet<_> = ex[s..e].iter().flatten().copied().collect();
        if covered.is_empty() {
            continue;
        }
        let mut prev = vec![None; e - s];
        let mut last = None;
        for k in s..e {
            prev[k - s] = last;
            if !matches[k].is_empty() {
                last = Some(k)
            }
        }
        let mut next = vec![None; e - s + 1];
        let mut after = None;
        for k in (s..e).rev() {
            if !matches[k].is_empty() {
                after = Some(k)
            }
            next[k - s] = after
        }
        let rarity = exact.iter().map(|k| 1000 / (1 + freq[*k])).sum();
        for i in s..e {
            if !ex[i].is_empty() || stop(&ts[i].low) {
                continue;
            }
            for j in i + 1..=(i + 9).min(e) {
                let last = j - 1;
                let t = &ts[last];
                if !ex[last].is_empty() && last == i {
                    break;
                }
                if last > i
                    && context[ts[last - 1].end..t.start]
                        .contains([';', ':', '(', ')', '!', '?', '"'])
                {
                    break;
                }
                if stop(&t.low) {
                    if boundary(&t.low) && j > i + 3 {
                        break;
                    }
                    continue;
                }
                if ex[i..j].iter().filter(|x| !x.is_empty()).count() * 2 >= j - i {
                    continue;
                }
                let span = &ts[i..j];
                let cap = span.iter().filter(|t| t.cap).count();
                let number = span.iter().any(|t| t.num || numword(&t.low));
                let all_numeric = span.iter().all(|t| {
                    t.num
                        || numword(&t.low)
                        || month(&t.low)
                        || matches!(t.low.as_str(), "am" | "pm" | "bc" | "ad" | "ce" | "bce")
                });
                let all_proper = span.iter().all(|t| {
                    t.cap || matches!(t.low.as_str(), "of" | "the" | "de" | "van" | "von")
                });
                let date = span
                    .iter()
                    .any(|t| month(&t.low) || t.num && t.low.len() == 4);
                let kind = types[i..j].iter().fold(0, |a, b| a | *b);
                let typed = match f.as_str() {
                    "who" => {
                        if all_proper && cap > 0 {
                            3
                        } else if kind & PERSON != 0 {
                            2
                        } else if cap > 0 {
                            1
                        } else {
                            0
                        }
                    }
                    "where" => {
                        if all_proper && kind & PLACE != 0 {
                            3
                        } else if all_proper && cap > 0 {
                            2
                        } else if kind & PLACE != 0 {
                            1
                        } else {
                            0
                        }
                    }
                    "when" => {
                        if date && all_numeric {
                            4
                        } else if date {
                            3
                        } else if number {
                            2
                        } else if kind & TIME != 0 {
                            1
                        } else {
                            0
                        }
                    }
                    "quantity" | "duration" => {
                        if number && all_numeric {
                            4
                        } else if number {
                            3
                        } else if kind & QUANTITY != 0 {
                            1
                        } else {
                            0
                        }
                    }
                    _ => 0,
                };
                // Clause and anchor boundaries, not answer labels.
                let left = i == s
                    || boundary(&ts[i - 1].low)
                    || !matches[i - 1].is_empty()
                    || context[ts[i - 1].end..ts[i].start].contains([',', ':', '(', '"']);
                let right = j == e
                    || boundary(&ts[j].low)
                    || !matches[j].is_empty()
                    || context[t.end..ts[j].start].contains([',', ':', ')', '"']);
                let dist = if matches[i..j].iter().any(|m| !m.is_empty()) {
                    0
                } else {
                    prev[i - s]
                        .map(|k| i - k)
                        .unwrap_or(1000)
                        .min(next[j - s].map(|k| k - j + 1).unwrap_or(1000))
                };
                let prev = i
                    .checked_sub(1)
                    .filter(|k| *k >= s)
                    .map(|k| ts[k].low.as_str())
                    .unwrap_or("");
                let next = if j < e { ts[j].low.as_str() } else { "" };
                let role = match f.as_str() {
                    "where" => {
                        if matches!(prev, "in" | "at" | "on" | "near" | "from" | "to") {
                            3
                        } else {
                            0
                        }
                    }
                    "when" => {
                        if matches!(
                            prev,
                            "in" | "on" | "at" | "during" | "since" | "until" | "after" | "before"
                        ) {
                            3
                        } else {
                            0
                        }
                    }
                    "who" => {
                        if prev == "by" {
                            4
                        } else if subject && j < e && !ex[j].is_empty() {
                            3
                        } else if !subject && i > s && !ex[i - 1].is_empty() {
                            2
                        } else {
                            0
                        }
                    }
                    "quantity" => {
                        if j < e && !ex[j].is_empty() {
                            4
                        } else if matches!(next, "of" | "percent") {
                            3
                        } else {
                            0
                        }
                    }
                    "why" => {
                        if prev == "because" || prev == "to" {
                            4
                        } else {
                            0
                        }
                    }
                    _ => {
                        if subject && j < e && !ex[j].is_empty() {
                            3
                        } else if !subject && i > s && !ex[i - 1].is_empty() {
                            3
                        } else if matches!(prev, "is" | "was" | "are" | "were" | "called") {
                            2
                        } else {
                            0
                        }
                    }
                };
                let head_match = if head.is_empty() {
                    0
                } else {
                    span.iter()
                        .filter(|t| {
                            *isa_cache
                                .entry(t.low.clone())
                                .or_insert_with(|| lex.isa(&t.low, &head))
                        })
                        .count()
                        .min(2)
                };
                let purity = match f.as_str() {
                    "who" | "where" => {
                        if all_proper {
                            2
                        } else {
                            0
                        }
                    }
                    "quantity" | "when" | "duration" => {
                        if all_numeric {
                            2
                        } else {
                            0
                        }
                    }
                    _ => 0,
                };
                let anchor_bound = (i > s && !ex[i - 1].is_empty()) as usize
                    + (j < e && !ex[j].is_empty()) as usize;
                let punct = (i == s
                    || context[ts[i - 1].end..ts[i].start].contains([',', ':', '(', '"']))
                    as usize
                    + (j == e || context[t.end..ts[j].start].contains([',', ':', ')', '"']))
                        as usize;
                let nounlike = if (i..j).all(|k| {
                    nounish[k]
                        || matches!(
                            ts[k].low.as_str(),
                            "of" | "the" | "and" | "de" | "van" | "von"
                        )
                }) {
                    2
                } else if nounish[last] {
                    1
                } else {
                    0
                };
                let proper = if all_proper && cap > 0 {
                    2
                } else if cap > 0 {
                    1
                } else {
                    0
                };
                let shape = if all_numeric {
                    2
                } else if all_proper {
                    1
                } else {
                    0
                };
                out.push(Candidate {
                    span: Span {
                        start: ts[i].start,
                        end: t.end,
                        sentence_start: ts[s].start,
                        sentence_end: ts[e - 1].end,
                        anchors: covered.len(),
                        anchor_total: n,
                    },
                    typed,
                    cap,
                    chunk: left as usize + right as usize,
                    dist,
                    len: j - i,
                    exact: exact.len(),
                    role,
                    head: head_match,
                    purity,
                    rarity,
                    nounlike,
                    anchor_bound,
                    punct,
                    proper,
                    shape,
                });
            }
        }
    }
    (f, out)
}
fn accepts(c: &Candidate, r: u8) -> bool {
    match r {
        0 => true,
        1 => c.nounlike == 2,
        2 => c.proper == 2,
        3 => c.typed >= 2,
        4 => c.head > 0,
        5 => c.anchor_bound > 0,
        6 => c.role > 0,
        7 => c.chunk == 2,
        8 => c.len <= 3,
        _ => false,
    }
}
fn candidate_gate(best: &Candidate, p: Program) -> Option<Span> {
    let a = best.span.anchors;
    let n = best.span.anchor_total;
    let ex = best.exact;
    let pass = match p.gate {
        0 => a >= 1,
        1 => 2 * a >= n,
        2 => 4 * a >= 3 * n,
        3 => a == n,
        5 => 2 * ex >= n,
        6 => 4 * ex >= 3 * n,
        7 => ex >= 2,
        _ => false,
    };
    pass.then(|| best.span.clone())
}
fn choose(cs: &[Candidate], p: Program) -> Option<Span> {
    if p.gate == 4 {
        return None;
    }
    let best = cs
        .iter()
        .filter(|c| accepts(c, p.require))
        .max_by_key(|c| {
            (
                rank(c, p.rank),
                usize::MAX - c.span.start,
                usize::MAX - c.span.end,
            )
        })?;
    candidate_gate(best, p)
}
fn all_choices(cs: &[Candidate], ps: &[Program]) -> Vec<Option<Span>> {
    let mut best: HashMap<(u8, u8), Option<&Candidate>> = HashMap::new();
    ps.iter()
        .map(|p| {
            if p.gate == 4 {
                return None;
            }
            let c = best.entry((p.rank, p.require)).or_insert_with(|| {
                cs.iter().filter(|c| accepts(c, p.require)).max_by_key(|c| {
                    (
                        rank(c, p.rank),
                        usize::MAX - c.span.start,
                        usize::MAX - c.span.end,
                    )
                })
            });
            c.and_then(|c| candidate_gate(c, *p))
        })
        .collect()
}
fn norm(s: &str) -> Vec<String> {
    let s: String = s
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_ascii_punctuation())
        .collect();
    s.split_whitespace()
        .filter(|w| !matches!(*w, "a" | "an" | "the"))
        .map(str::to_owned)
        .collect()
}
fn feedback(p: &str, gold: &[String]) -> (u64, u64) {
    let p = norm(p);
    let empty = String::new();
    let gs: Vec<_> = if gold.is_empty() {
        vec![&empty]
    } else {
        gold.iter().collect()
    };
    let mut em = 0;
    let mut f1 = 0;
    for g in gs {
        let g = norm(g);
        em = em.max((p == g) as u64);
        let score = if p.is_empty() || g.is_empty() {
            (p == g) as u64 * 1_000_000
        } else {
            let mut counts = HashMap::new();
            for t in &g {
                *counts.entry(t).or_insert(0usize) += 1
            }
            let mut overlap = 0;
            for t in &p {
                if let Some(c) = counts.get_mut(t) {
                    if *c > 0 {
                        *c -= 1;
                        overlap += 1
                    }
                }
            }
            (2_000_000 * overlap / (p.len() + g.len())) as u64
        };
        f1 = f1.max(score);
    }
    (em, f1)
}
#[derive(Clone, Default, Serialize, Deserialize)]
struct Count {
    n: u64,
    em: u64,
    f1: u64,
    answerable: u64,
    answerable_covered: u64,
    answerable_em: u64,
    answerable_f1: u64,
}
#[derive(Clone, Serialize, Deserialize)]
struct Policy {
    programs: Vec<Program>,
    chosen: BTreeMap<String, usize>,
    counts: BTreeMap<String, Vec<Count>>,
    source: String,
    training_digest: String,
}
fn answer<'a>(ctx: &'a str, s: &Option<Span>) -> &'a str {
    s.as_ref().map(|s| &ctx[s.start..s.end]).unwrap_or("")
}
fn update(c: &mut Count, present: bool, answerable: bool, e: u64, f: u64) {
    c.n += 1;
    c.em += e;
    c.f1 += f;
    if answerable {
        c.answerable += 1;
        c.answerable_covered += present as u64;
        c.answerable_em += e;
        c.answerable_f1 += f
    }
}
fn win(cs: &[Count]) -> usize {
    // The initial development result collapsed into nearly universal
    // abstention. Revised preregistration before independent test: require
    // >=50% answerable coverage and >=72% of peak answerable F1 on acquisition,
    // then maximize overall F1/EM and answerable F1/EM. No test tuning.
    let candidates: Vec<_> = (0..cs.len())
        .filter(|i| 2 * cs[*i].answerable_covered >= cs[*i].answerable)
        .collect();
    let peak = candidates
        .iter()
        .map(|i| cs[*i].answerable_f1)
        .max()
        .unwrap_or(0);
    candidates
        .into_iter()
        .filter(|i| 100 * cs[*i].answerable_f1 >= 72 * peak)
        .max_by_key(|i| {
            (
                cs[*i].f1,
                cs[*i].em,
                cs[*i].answerable_f1,
                cs[*i].answerable_em,
                usize::MAX - *i,
            )
        })
        .unwrap_or(0)
}
impl Store {
    pub fn reading_train(&mut self, reader: impl BufRead, source: &str) -> Res<Value> {
        let lex = Lex::load(self)?;
        if lex.senses.is_empty() {
            return Err("preteach WordNet first".into());
        }
        let ps = programs(true);
        let mut counts: BTreeMap<String, Vec<Count>> = BTreeMap::new();
        let mut ids = BTreeSet::new();
        for line in reader.lines() {
            let row: Row = serde_json::from_str(&line?)?;
            if !ids.insert(row.id.clone()) {
                return Err("duplicate training id".into());
            }
            let (f, cs) = candidates(&row.context, &row.question, &lex, true);
            let extracted = all_choices(&cs, &ps);
            let mut cache = HashMap::new();
            let results: Vec<_> = extracted
                .iter()
                .map(|s| {
                    let k = s.as_ref().map(|s| (s.start, s.end));
                    *cache
                        .entry(k)
                        .or_insert_with(|| feedback(answer(&row.context, s), &row.answers))
                })
                .collect();
            let sub = subframe(&tokens(&row.question), &f);
            for key in ["*", f.as_str(), sub.as_str()] {
                let list = counts
                    .entry(key.into())
                    .or_insert_with(|| vec![Count::default(); ps.len()]);
                for (i, s) in extracted.iter().enumerate() {
                    update(
                        &mut list[i],
                        s.is_some(),
                        !row.answers.is_empty(),
                        results[i].0,
                        results[i].1,
                    )
                }
            }
        }
        if ids.is_empty() {
            return Err("no training feedback".into());
        }
        let chosen = counts
            .iter()
            .filter(|(k, c)| k.as_str() == "*" || c[0].n >= if k.contains(':') { 80 } else { 20 })
            .map(|(k, c)| (k.clone(), win(c)))
            .collect();
        let policy = Policy {
            programs: ps,
            chosen,
            counts,
            source: source.into(),
            training_digest: sha(&ids)?,
        };
        let key = "reading:span-v3";
        let val = serde_json::to_value(&policy)?;
        let mut b = Book::new();
        b.insert(
            key.into(),
            rec(
                "IdeaReadingPolicy",
                val.clone(),
                &[("LEXICAL_PRIOR", "source:wordnet3.0-full")],
            ),
        );
        self.append(b)?;
        Ok(json!({"policy":val,"records":ids.len(),"key":key}))
    }
    fn reading_policy(&self) -> Res<Policy> {
        let r = self
            .book
            .get("reading:span-v3")
            .ok_or("no acquired reading policy")?;
        Ok(serde_json::from_value(r.value.clone())?)
    }
    pub fn reading_batch(&self, reader: impl BufRead, mut writer: impl Write) -> Res<()> {
        let lex = Lex::load(self)?;
        let policy = self.reading_policy()?;
        for line in reader.lines() {
            let row: Row = serde_json::from_str(&line?)?;
            let (f, cs) = candidates(&row.context, &row.question, &lex, true);
            let sub = subframe(&tokens(&row.question), &f);
            let idx = *policy
                .chosen
                .get(&sub)
                .or_else(|| policy.chosen.get(&f))
                .unwrap_or(&policy.chosen["*"]);
            let (_, base) = candidates(&row.context, &row.question, &lex, false);
            let span = choose(&cs, policy.programs[idx]);
            let baseline = choose(
                &base,
                Program {
                    lexical: false,
                    rank: 2,
                    gate: 0,
                    require: 0,
                },
            );
            let out = json!({"id":row.id,"frame":f,"construction":sub,"program":policy.programs[idx],"span":span,"answer":answer(&row.context,&span),"baseline_span":baseline,"baseline":answer(&row.context,&baseline)});
            writeln!(writer, "{}", serde_json::to_string(&out)?)?;
        }
        Ok(())
    }
    pub fn read_question(&self, context: &str, question: &str) -> Res<Value> {
        if context.len() > 64 * 1024 || question.len() > 2048 {
            return Err("reading input exceeds bound".into());
        }
        let lex = Lex::load(self)?;
        let policy = self.reading_policy()?;
        let (f, cs) = candidates(context, question, &lex, true);
        let sub = subframe(&tokens(question), &f);
        let idx = *policy
            .chosen
            .get(&sub)
            .or_else(|| policy.chosen.get(&f))
            .unwrap_or(&policy.chosen["*"]);
        let span = choose(&cs, policy.programs[idx]);
        Ok(
            json!({"answer":span.as_ref().map(|s|&context[s.start..s.end]),"evidence":span.as_ref().map(|s|&context[s.sentence_start..s.sentence_end]),"span":span,"frame":f,"construction":sub,"program":policy.programs[idx],"status":if span.is_some(){"proposed_textual_evidence"}else{"abstained"},"provenance":"reading:span-v3","grounded_in_text_not_verified_fact":true}),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offsets_and_utf8() {
        let text = "Émile found a red stone in 1912. Another stone was blue.";
        let (_, c) = candidates(text, "When was a red stone found?", &Lex::default(), false);
        for x in &c {
            assert!(text.is_char_boundary(x.span.start) && text.is_char_boundary(x.span.end));
            assert!(x.span.start >= x.span.sentence_start && x.span.end <= x.span.sentence_end)
        }
        assert!(!c.is_empty());
    }
    #[test]
    fn empty_and_scoring() {
        assert_eq!(feedback("", &[]), (1, 1_000_000));
        assert_eq!(feedback("the cat!", &["cat".into()]), (1, 1_000_000));
        assert!(
            choose(
                &[],
                Program {
                    lexical: false,
                    rank: 0,
                    gate: 0,
                    require: 0
                }
            )
            .is_none()
        );
    }
}
