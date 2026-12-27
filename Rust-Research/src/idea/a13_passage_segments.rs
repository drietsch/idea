//! A13 passage-accounting diagnostic: every original UTF-8 byte is retained.
//! Punctuation and lexical cues produce alternative boundary/scope hypotheses;
//! they never admit a sentence, choose a reading, or establish discourse closure.
//! This is an additive read-only mechanism, not a learned sentence detector.

use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const MAX_BYTES: usize = 16_384;
const MAX_ATOMS: usize = 4_096;
const MAX_SITES: usize = 2_048;
const MAX_DEPTH: usize = 64;
const MAX_RECEIPT_BYTES: usize = 2 * 1_024 * 1_024;

type R<T> = Result<T, &'static str>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub(super) struct ByteSpan {
    pub start_byte: usize,
    pub end_byte: usize,
}
impl ByteSpan {
    fn new(start_byte: usize, end_byte: usize) -> Self {
        Self { start_byte, end_byte }
    }
    fn text<'a>(self, passage: &'a str) -> R<&'a str> {
        passage.get(self.start_byte..self.end_byte).ok_or("invalid_utf8_span")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    LexicalRun,
    Whitespace,
    TerminalRun,
    OpenDelimiter,
    CloseDelimiter,
    AmbiguousQuote,
    InlineConnector,
    AttachmentPunctuation,
    Unclassified,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Atom {
    span: ByteSpan,
    kind: Kind,
}

// A physical partition is only byte accounting. It makes no claim that an
// orthographic atom is a linguistic token, lexical entry, or sentence.
fn previous(text: &str, at: usize) -> Option<char> {
    text.get(..at)?.chars().next_back()
}
fn next(text: &str, end: usize) -> Option<char> {
    text.get(end..)?.chars().next()
}
fn kind_at(text: &str, at: usize, c: char) -> Kind {
    let both_word = previous(text, at).is_some_and(char::is_alphanumeric)
        && next(text, at + c.len_utf8()).is_some_and(char::is_alphanumeric);
    if c.is_whitespace() { return Kind::Whitespace; }
    if c.is_alphanumeric() { return Kind::LexicalRun; }
    if matches!(c, '\'' | '’' | '-' | '‐' | '‑') && both_word {
        return Kind::InlineConnector;
    }
    match c {
        '.' | '!' | '?' | '…' => Kind::TerminalRun,
        '(' | '[' | '{' | '“' | '‘' => Kind::OpenDelimiter,
        ')' | ']' | '}' | '”' | '’' => Kind::CloseDelimiter,
        // Straight quotes do not themselves choose opening/closing semantics.
        '"' | '\'' => Kind::AmbiguousQuote,
        ',' | ';' | ':' | '—' | '–' | '-' | '‐' | '‑' | '/' | '\\' => Kind::AttachmentPunctuation,
        _ => Kind::Unclassified,
    }
}
fn atoms(text: &str) -> R<Vec<Atom>> {
    let mut out: Vec<Atom> = Vec::new();
    for (at, c) in text.char_indices() {
        let kind = kind_at(text, at, c);
        let end = at + c.len_utf8();
        let grouped = matches!(kind, Kind::LexicalRun | Kind::Whitespace | Kind::TerminalRun);
        if grouped && out.last().is_some_and(|a| a.kind == kind) {
            out.last_mut().expect("last atom checked").span.end_byte = end;
        } else {
            if out.len() >= MAX_ATOMS {
                return Err("atom_limit_no_partial_diagnostic");
            }
            out.push(Atom { span: ByteSpan::new(at, end), kind });
        }
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Geometry {
    bytes: usize,
    unicode_scalars: usize,
    atom_count: usize,
    whitespace_bytes: usize,
    lexical_bytes: usize,
    other_bytes: usize,
}

// Independently check the partition geometry against the original UTF-8.
// The verifier enumerates source bytes/ranges; it does not call kind_at or atoms.
// Classification and candidate-site replay are not a linguistic correctness proof.
fn verify_geometry(passage: &str, partition: &[Atom]) -> R<Geometry> {
    let mut expected = 0;
    let mut scalars = 0;
    let mut whitespace_bytes = 0;
    let mut lexical_bytes = 0;
    let mut other_bytes = 0;
    for atom in partition {
        let s = atom.span;
        if s.start_byte != expected || s.end_byte <= s.start_byte {
            return Err("partition_gap_overlap_empty_or_reordered");
        }
        let raw = s.text(passage)?;
        // Count complete original scalars, independently of producer grouping.
        for c in raw.chars() {
            scalars += 1;
            if c.is_whitespace() { whitespace_bytes += c.len_utf8(); }
            else if c.is_alphanumeric() { lexical_bytes += c.len_utf8(); }
            else { other_bytes += c.len_utf8(); }
        }
        expected = s.end_byte;
    }
    if expected != passage.len()
        || scalars != passage.chars().count()
        || whitespace_bytes + lexical_bytes + other_bytes != passage.len()
    {
        return Err("incomplete_partition");
    }
    Ok(Geometry {
        bytes: expected, unicode_scalars: scalars, atom_count: partition.len(),
        whitespace_bytes, lexical_bytes, other_bytes,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum BarrierKind {
    UnclassifiedSourceScalar,
    PossibleClauseListOrAttachmentPunctuation,
    PossibleLexicalAttachmentOrScopeCue,
    AmbiguousQuoteDirection,
    UnmatchedOrCrossedDelimiter,
    UnclosedDelimiter,
    InlineConnectorNotTokenization,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Barrier {
    span: ByteSpan,
    kind: BarrierKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ScopeKind {
    OrthographicOpen,
    OrthographicMatchedClose,
    TentativeStraightQuoteOpen,
    TentativeStraightQuoteClose,
    UnmatchedOrCrossedClose,
    UnclosedAtEnd,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct ScopeMark {
    span: ByteSpan,
    kind: ScopeKind,
    paired_open: Option<ByteSpan>,
}
#[derive(Clone, Copy, Debug)]
struct Open {
    span: ByteSpan,
    expected: char,
}
fn closing(open: char) -> Option<char> {
    match open {
        '(' => Some(')'), '[' => Some(']'), '{' => Some('}'),
        '“' => Some('”'), '‘' => Some('’'), _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum SiteKind { TerminalPunctuation, ParagraphWhitespace, EndOfInput }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Cue {
    PunctuationDoesNotDetermineSentenceMeaning,
    PossibleAbbreviationOrInitial,
    NumericInternalPeriod,
    AdjacentNonWhitespace,
    WithinTentativeOrthographicScope,
    FollowingCloser,
    EarlierUnresolvedOrthographicFault,
    ParagraphDoesNotProveIndependence,
    MissingTerminalMark,
    UnclosedDelimiterAtEnd,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Choice {
    ContinueWithoutCut,
    CandidateCut { at_byte: usize },
    EndOfInput { at_byte: usize },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Site {
    anchor: ByteSpan,
    kind: SiteKind,
    choices: Vec<Choice>,
    cues: Vec<Cue>,
    tentative_scope_depth: usize,
}

fn paragraph_gap(raw: &str) -> bool {
    // Count CRLF once (also accepts explicit standalone CR/LF and Unicode
    // line/paragraph separators); whitespace remains one exact raw atom.
    let mut breaks = 0usize;
    let mut was_cr = false;
    for c in raw.chars() {
        match c {
            '\r' => { breaks += 1; was_cr = true; }
            '\n' => { if !was_cr { breaks += 1; } was_cr = false; }
            '\u{2028}' => { breaks += 1; was_cr = false; }
            '\u{2029}' => { return true; }
            _ => was_cr = false,
        }
    }
    breaks >= 2
}

fn possible_scope_cue(raw: &str) -> bool {
    // Small explicitly authored diagnostic inventory, not learned grammar.
    // These are merely possible attachment/scope cues, never semantic mappings.
    matches!(raw.to_ascii_lowercase().as_str(),
        "and" | "or" | "but" | "nor" | "yet" | "so" | "because" | "if" | "unless"
        | "although" | "though" | "while" | "when" | "since" | "that" | "which"
        | "who" | "whom" | "where" | "not" | "never" | "no" | "neither" | "either"
        | "all" | "every" | "some" | "may" | "might" | "can" | "could" | "must")
}

fn push_site(sites: &mut Vec<Site>, site: Site) -> R<()> {
    if sites.len() >= MAX_SITES { return Err("boundary_site_limit_no_partial_diagnostic"); }
    sites.push(site);
    Ok(())
}
fn push_open(stack: &mut Vec<Open>, value: Open) -> R<()> {
    if stack.len() >= MAX_DEPTH { return Err("orthographic_depth_limit_no_partial_diagnostic"); }
    stack.push(value);
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Report {
    geometry: Geometry,
    atoms: Vec<Atom>,
    boundary_sites: Vec<Site>,
    barriers: Vec<Barrier>,
    orthographic_scope_marks: Vec<ScopeMark>,
}

// Scan all physical atoms in order. Never delete or split away a suffix in an
// unsupported quote/clause. Boundary alternatives are LOCAL diagnostic sites,
// not a complete set of globally valid segmentations, and are not selected.
fn diagnose(text: &str) -> R<Report> {
    if text.len() > MAX_BYTES { return Err("passage_byte_limit_no_partial_diagnostic"); }
    let atoms = atoms(text)?;
    let geometry = verify_geometry(text, &atoms)?;
    let mut stack = Vec::<Open>::new();
    let mut sites = Vec::new();
    let mut barriers = Vec::new();
    let mut marks = Vec::new();
    let mut fault = false;
    let mut terminal_at_end = false;
    for (i, atom) in atoms.iter().enumerate() {
        let span = atom.span;
        let raw = span.text(text)?;
        let c = raw.chars().next().ok_or("empty_accounted_atom")?;
        match atom.kind {
            Kind::LexicalRun => {
                terminal_at_end = false;
                if possible_scope_cue(raw) {
                    barriers.push(Barrier { span, kind: BarrierKind::PossibleLexicalAttachmentOrScopeCue });
                }
            }
            Kind::Whitespace => {
                if paragraph_gap(raw) {
                    let mut cues = vec![Cue::ParagraphDoesNotProveIndependence];
                    if !stack.is_empty() { cues.push(Cue::WithinTentativeOrthographicScope); }
                    if fault { cues.push(Cue::EarlierUnresolvedOrthographicFault); }
                    push_site(&mut sites, Site {
                        anchor: span, kind: SiteKind::ParagraphWhitespace,
                        choices: vec![Choice::ContinueWithoutCut, Choice::CandidateCut { at_byte: span.end_byte }],
                        tentative_scope_depth: stack.len(), cues,
                    })?;
                }
            }
            Kind::TerminalRun => {
                terminal_at_end = true;
                let mut choices = vec![Choice::ContinueWithoutCut, Choice::CandidateCut { at_byte: span.end_byte }];
                let mut cues = vec![Cue::PunctuationDoesNotDetermineSentenceMeaning];
                if raw == "." {
                    if previous(text, span.start_byte).is_some_and(|v| v.is_ascii_digit())
                        && next(text, span.end_byte).is_some_and(|v| v.is_ascii_digit())
                    { cues.push(Cue::NumericInternalPeriod); }
                    if i.checked_sub(1).and_then(|j| atoms.get(j)).is_some_and(|a|
                        a.kind == Kind::LexicalRun && a.span.text(text).is_ok_and(|r|
                            r.chars().all(char::is_alphabetic) && r.chars().count() <= 3))
                    { cues.push(Cue::PossibleAbbreviationOrInitial); }
                }
                if next(text, span.end_byte).is_some_and(|v| !v.is_whitespace()) {
                    cues.push(Cue::AdjacentNonWhitespace);
                }
                if !stack.is_empty() { cues.push(Cue::WithinTentativeOrthographicScope); }
                if fault { cues.push(Cue::EarlierUnresolvedOrthographicFault); }
                // A possible cut can also follow adjacent closers. All closer
                // bytes still belong to separate exact atoms; this is only an
                // alternative coordinate, even with no matched open.
                let mut after = span.end_byte;
                for a in atoms.iter().skip(i + 1).take_while(|a|
                    matches!(a.kind, Kind::CloseDelimiter | Kind::AmbiguousQuote))
                { after = a.span.end_byte; }
                if after != span.end_byte {
                    cues.push(Cue::FollowingCloser);
                    choices.push(Choice::CandidateCut { at_byte: after });
                }
                push_site(&mut sites, Site {
                    anchor: span, kind: SiteKind::TerminalPunctuation,
                    choices, tentative_scope_depth: stack.len(), cues,
                })?;
            }
            Kind::OpenDelimiter => {
                terminal_at_end = false;
                push_open(&mut stack, Open { span, expected: closing(c).ok_or("invalid_open_delimiter")? })?;
                marks.push(ScopeMark { span, kind: ScopeKind::OrthographicOpen, paired_open: None });
            }
            Kind::CloseDelimiter => {
                if stack.last().is_some_and(|v| v.expected == c) {
                    let before = stack.pop().expect("matched stack top");
                    marks.push(ScopeMark { span, kind: ScopeKind::OrthographicMatchedClose, paired_open: Some(before.span) });
                } else {
                    fault = true;
                    // Do not guess crossed nesting, possessive apostrophe, or
                    // missing opener. Preserve all earlier scope evidence.
                    barriers.push(Barrier { span, kind: BarrierKind::UnmatchedOrCrossedDelimiter });
                    marks.push(ScopeMark { span, kind: ScopeKind::UnmatchedOrCrossedClose, paired_open: None });
                }
            }
            Kind::AmbiguousQuote => {
                barriers.push(Barrier { span, kind: BarrierKind::AmbiguousQuoteDirection });
                if stack.last().is_some_and(|v| v.expected == c) {
                    let before = stack.pop().expect("tentative matching quote");
                    marks.push(ScopeMark { span, kind: ScopeKind::TentativeStraightQuoteClose, paired_open: Some(before.span) });
                } else {
                    // This is a tentative orthographic trace only. An open vs
                    // close meaning for a straight quote was not determined.
                    terminal_at_end = false;
                    fault = true;
                    push_open(&mut stack, Open { span, expected: c })?;
                    marks.push(ScopeMark { span, kind: ScopeKind::TentativeStraightQuoteOpen, paired_open: None });
                }
            }
            Kind::InlineConnector => {
                terminal_at_end = false;
                barriers.push(Barrier { span, kind: BarrierKind::InlineConnectorNotTokenization });
            }
            Kind::AttachmentPunctuation => {
                terminal_at_end = false;
                barriers.push(Barrier { span, kind: BarrierKind::PossibleClauseListOrAttachmentPunctuation });
            }
            Kind::Unclassified => {
                terminal_at_end = false;
                fault = true;
                barriers.push(Barrier { span, kind: BarrierKind::UnclassifiedSourceScalar });
            }
        }
    }
    for open in &stack {
        marks.push(ScopeMark { span: open.span, kind: ScopeKind::UnclosedAtEnd, paired_open: None });
        barriers.push(Barrier { span: open.span, kind: BarrierKind::UnclosedDelimiter });
    }
    let end = text.len();
    let mut cues = Vec::new();
    if !terminal_at_end { cues.push(Cue::MissingTerminalMark); }
    if !stack.is_empty() { cues.push(Cue::UnclosedDelimiterAtEnd); }
    if fault { cues.push(Cue::EarlierUnresolvedOrthographicFault); }
    push_site(&mut sites, Site {
        anchor: ByteSpan::new(end, end), kind: SiteKind::EndOfInput,
        choices: vec![Choice::EndOfInput { at_byte: end }],
        tentative_scope_depth: stack.len(), cues,
    })?;
    // Verify every diagnostic offset independently of the source classifier.
    // No zero-width anchor except the physical end marker; every cut is exact.
    for site in &sites {
        let s = site.anchor;
        if s.start_byte == s.end_byte && (site.kind != SiteKind::EndOfInput || s.start_byte != end) {
            return Err("empty_non_end_site");
        }
        s.text(text)?;
        for choice in &site.choices {
            match choice {
                Choice::ContinueWithoutCut => (),
                Choice::CandidateCut { at_byte } | Choice::EndOfInput { at_byte } => {
                    if !text.is_char_boundary(*at_byte) || *at_byte < s.end_byte {
                        return Err("invalid_candidate_cut");
                    }
                }
            }
        }
    }
    for b in &barriers { if b.span.text(text)?.is_empty() { return Err("empty_barrier"); } }
    for m in &marks {
        if m.span.text(text)?.is_empty() { return Err("empty_scope_mark"); }
        if let Some(s) = m.paired_open {
            if s.text(text)?.is_empty() || s.end_byte > m.span.start_byte {
                return Err("invalid_scope_pair_geometry");
            }
        }
    }
    Ok(Report {
        geometry, atoms, boundary_sites: sites, barriers, orthographic_scope_marks: marks,
    })
}

fn digest(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }

/// Direct, read-only application entry. Receipts contain source coordinates,
/// not source text; the input itself is not persisted. A refusal emits no
/// partial partition or selected parse.
pub(super) fn diagnose_passage_json(text: &str) -> Value {
    let source_sha256 = (text.len() <= MAX_BYTES).then(|| digest(text.as_bytes()));
    let base = |status: &str| json!({
        "schema": "idea-a13-passage-accounting-v1",
        "status": status, "source_sha256": source_sha256,
        "source_bytes": text.len(),
        "complete_byte_accounting_verified": false,
        "linguistic_segmentation_complete": false,
        "selected_segmentation": null, "admitted_sentence_count": 0,
        "world_commitment": false, "human_semantics_acquired": false,
        "raw_text_persisted": false,
    });
    let report = match diagnose(text) {
        Ok(v) => v,
        Err(reason) => {
            let mut out = base("refused_no_partial_accounting");
            out["reason"] = json!(reason);
            return out;
        }
    };
    let mut out = base("exact_byte_accounting_diagnostic_only");
    out["complete_byte_accounting_verified"] = json!(true);
    out["diagnostic"] = json!(report);
    let Ok(bytes) = serde_json::to_vec(&out) else {
        return base("refused_no_partial_accounting");
    };
    if bytes.len() + 100 > MAX_RECEIPT_BYTES {
        let mut out = base("refused_no_partial_accounting");
        out["reason"] = json!("receipt_byte_limit_no_partial_diagnostic");
        return out;
    }
    out["receipt_sha256"] = json!(digest(&bytes));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn own(text: &str) -> Report { diagnose(text).unwrap() }
    fn site_at<'a>(r: &'a Report, text: &str, token: &str, nth: usize) -> &'a Site {
        r.boundary_sites.iter().filter(|s| s.anchor.text(text).unwrap() == token).nth(nth).unwrap()
    }
    fn barrier_at(r: &Report, text: &str, token: &str, kind: BarrierKind) -> bool {
        r.barriers.iter().any(|b| b.kind == kind && b.span.text(text).unwrap() == token)
    }
    fn check(text: &str, r: &Report) {
        assert_eq!(r.atoms.iter().map(|a| a.span.text(text).unwrap()).collect::<String>(), text);
        assert_eq!(verify_geometry(text, &r.atoms).unwrap(), r.geometry);
    }

    #[test]
    fn exact_utf8_whitespace_and_repeated_occurrences() {
        let text = "  Néva\r\n\r\nNéva — café!  ";
        let r = own(text);
        check(text, &r);
        let same: Vec<_> = r.atoms.iter().filter(|a| a.span.text(text).unwrap() == "Néva").map(|a| a.span).collect();
        assert_eq!(same.len(), 2);
        assert_ne!(same[0], same[1]);
        assert!(r.boundary_sites.iter().any(|s| s.kind == SiteKind::ParagraphWhitespace));
        assert_eq!(r.geometry.bytes, text.len());
        assert_eq!(r.geometry.unicode_scalars, text.chars().count());
    }

    #[test]
    fn abbreviations_and_numeric_periods_keep_both_alternatives() {
        let text = "Dr. Ada wrote 3.14. A. B. spoke.";
        let r = own(text);
        check(text, &r);
        let dr = site_at(&r, text, ".", 0);
        let numeric = site_at(&r, text, ".", 1);
        assert!(dr.cues.contains(&Cue::PossibleAbbreviationOrInitial));
        assert!(numeric.cues.contains(&Cue::NumericInternalPeriod));
        for s in [&dr, &numeric] {
            assert!(s.choices.contains(&Choice::ContinueWithoutCut));
            assert!(s.choices.contains(&Choice::CandidateCut { at_byte: s.anchor.end_byte }));
        }
        assert_eq!(r.boundary_sites.iter().filter(|s| s.kind == SiteKind::TerminalPunctuation).count(), 6);
    }

    #[test]
    fn quotes_parentheses_and_closer_alternatives_are_not_semantic_admission() {
        let text = "Mira said “What?!” (not now.) Then left.";
        let r = own(text); check(text, &r);
        let q = site_at(&r, text, "?!", 0);
        assert!(q.cues.contains(&Cue::WithinTentativeOrthographicScope));
        assert!(q.cues.contains(&Cue::FollowingCloser));
        let close_end = q.anchor.end_byte + '”'.len_utf8();
        assert!(q.choices.contains(&Choice::CandidateCut { at_byte: close_end }));
        assert!(r.orthographic_scope_marks.iter().any(|m| m.kind == ScopeKind::OrthographicMatchedClose));
        assert!(barrier_at(&r, text, "not", BarrierKind::PossibleLexicalAttachmentOrScopeCue));
        let response = diagnose_passage_json(text);
        assert_eq!(response["selected_segmentation"], Value::Null);
        assert_eq!(response["admitted_sentence_count"], 0);
        assert_eq!(response["world_commitment"], false);
        assert_eq!(response["linguistic_segmentation_complete"], false);
    }

    #[test]
    fn unmatched_crossing_and_straight_quote_uncertainty_retained() {
        let text = "( [ x ) ] \"Open. Still here!";
        let r = own(text); check(text, &r);
        assert!(barrier_at(&r, text, ")", BarrierKind::UnmatchedOrCrossedDelimiter));
        assert!(barrier_at(&r, text, "\"",
            BarrierKind::AmbiguousQuoteDirection));
        assert!(r.barriers.iter().any(|b| b.kind == BarrierKind::UnclosedDelimiter));
        assert!(site_at(&r, text, ".", 0).cues.contains(&Cue::EarlierUnresolvedOrthographicFault));
        assert!(r.boundary_sites.last().unwrap().cues.contains(&Cue::UnclosedDelimiterAtEnd));
    }

    #[test]
    fn punctuation_and_conjunction_not_dropped() {
        let text = "If Nia stays, Oru leaves; Zed waits: or not!";
        let r = own(text); check(text, &r);
        for word in ["If", "or", "not"] {
            assert!(barrier_at(&r, text, word, BarrierKind::PossibleLexicalAttachmentOrScopeCue));
        }
        for mark in [",", ";", ":"] {
            assert!(barrier_at(&r, text, mark, BarrierKind::PossibleClauseListOrAttachmentPunctuation));
        }
        assert_eq!(r.boundary_sites.iter().filter(|s| s.kind == SiteKind::TerminalPunctuation).count(), 1);
    }

    #[test]
    fn internal_connectors_and_unsupported_gaps_preserved() {
        let text = "It’s co-op \u{200d}\u{0000} !";
        let r = own(text); check(text, &r);
        for t in ["’", "-"] {
            assert!(barrier_at(&r, text, t, BarrierKind::InlineConnectorNotTokenization));
        }
        for t in ["\u{200d}", "\u{0000}"] {
            assert!(barrier_at(&r, text, t, BarrierKind::UnclassifiedSourceScalar));
        }
        assert!(site_at(&r, text, "!", 0).cues.contains(&Cue::EarlierUnresolvedOrthographicFault));
    }

    #[test]
    fn independent_geometry_rejects_overlap_gap_invalid_utf8_and_missing_tail() {
        let text = "A é!";
        let orig = own(text).atoms;
        let mut p = orig.clone(); p[1].span.start_byte = 0;
        assert!(verify_geometry(text, &p).is_err());
        let mut p = orig.clone(); p[1].span.start_byte += 1;
        assert!(verify_geometry(text, &p).is_err());
        let mut p = orig.clone(); p[2].span.end_byte -= 1;
        assert!(verify_geometry(text, &p).is_err());
        let mut p = orig.clone(); p.pop();
        assert!(verify_geometry(text, &p).is_err());
        let mut p = orig.clone(); p.swap(0, 1);
        assert!(verify_geometry(text, &p).is_err());
    }

    #[test]
    fn limits_fail_closed_and_empty_input_has_only_eof() {
        let too_long = "x".repeat(MAX_BYTES + 1);
        assert_eq!(diagnose_passage_json(&too_long)["status"], "refused_no_partial_accounting");
        assert_eq!(diagnose_passage_json(&too_long)["diagnostic"], Value::Null);
        assert_eq!(diagnose_passage_json(&too_long)["source_sha256"], Value::Null);
        let too_many = "x ".repeat(MAX_ATOMS);
        assert_eq!(diagnose(&too_many).unwrap_err(), "atom_limit_no_partial_diagnostic");
        let too_many_sites = ". ".repeat(MAX_SITES);
        assert_eq!(diagnose(&too_many_sites).unwrap_err(), "boundary_site_limit_no_partial_diagnostic");
        let deep = "(".repeat(MAX_DEPTH + 1);
        assert_eq!(diagnose(&deep).unwrap_err(), "orthographic_depth_limit_no_partial_diagnostic");
        let eof = own("");
        assert_eq!(eof.geometry.bytes, 0);
        assert!(eof.atoms.is_empty());
        assert_eq!(eof.boundary_sites.len(), 1);
        assert_eq!(eof.boundary_sites[0].kind, SiteKind::EndOfInput);
    }

    #[test]
    fn exhaustive_short_orthographic_partition_oracle() {
        // Exhaustively enumerate 30,941 strings of length zero through four
        // over these 13 authored scalars. The independent invariant only
        // concerns physical bytes; no parser correctness or corpus result.
        let alphabet = ['a', 'é', ' ', '\r', '\n', '.', '?', '(', ')', '“', '”', '’', '\u{200d}'];
        let mut count = 0usize;
        for len in 0..=4usize {
            let total = alphabet.len().pow(len as u32);
            for mut n in 0..total {
                let mut text = String::new();
                for _ in 0..len {
                    text.push(alphabet[n % alphabet.len()]); n /= alphabet.len();
                }
                let r = own(&text); check(&text, &r);
                let mut independent_bytes = vec![0u8; text.len()];
                for atom in r.atoms {
                    for at in atom.span.start_byte..atom.span.end_byte { independent_bytes[at] += 1; }
                }
                assert!(independent_bytes.iter().all(|&n| n == 1));
                count += 1;
            }
        }
        assert_eq!(count, 30_941);
    }

    #[test]
    fn deterministic_receipt_and_source_digest() {
        let text = "One. Two? É.\n\nThree.";
        let response = diagnose_passage_json(text);
        assert_eq!(response, diagnose_passage_json(text));
        let mut copy = response.clone();
        let hash = copy.as_object_mut().unwrap().remove("receipt_sha256").unwrap();
        assert_eq!(hash, digest(&serde_json::to_vec(&copy).unwrap()));
        assert_ne!(response["source_sha256"], diagnose_passage_json("One. Two? E.\n\nThree.")["source_sha256"]);
        assert_eq!(response["complete_byte_accounting_verified"], true);
    }
}
