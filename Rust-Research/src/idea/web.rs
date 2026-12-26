//! Loopback-only desktop application HTTP transport. Never expose this
//! development interface publicly; browser requests cannot access arbitrary
//! paths, start external processes, or use the WordNet filesystem API.
use super::{Res, Store, dispatch};
use serde_json::{Value, json};
use std::{io::Read, path::Path};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};
const PAGE: &str = include_str!("web/index.html");
const CSS: &str = include_str!("web/app.css");
const JS: &str = include_str!("web/app.js");
const MAX_BODY: usize = 4 * 1024 * 1024;
fn header(req: &Request, name: &str) -> Option<String> {
    req.headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map(|h| h.value.as_str().to_owned())
}
fn send(req: Request, status: u16, body: String, mime: &str) {
    let mut res = Response::from_string(body).with_status_code(StatusCode(status));
    for (k, v) in [
        ("Content-Type", mime),
        ("Cache-Control", "no-store"),
        ("X-Content-Type-Options", "nosniff"),
        ("Referrer-Policy", "same-origin"),
        (
            "Content-Security-Policy",
            "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
        ),
        ("X-Frame-Options", "DENY"),
        ("Cross-Origin-Resource-Policy", "same-origin"),
    ] {
        res.add_header(Header::from_bytes(k, v).expect("static header"))
    }
    if let Err(e) = req.respond(res) {
        eprintln!("client disconnected: {e}")
    }
}
fn fail(req: Request, status: u16, message: &str) {
    send(
        req,
        status,
        json!({"ok":false,"error":message}).to_string(),
        "application/json; charset=utf-8",
    );
}
fn allowed(op: &str) -> bool {
    matches!(
        op,
        "overview"
            | "inspect"
            | "world"
            | "explain"
            | "ask"
            | "observe"
            | "start"
            | "invent"
            | "next"
            | "feedback"
            | "activate"
            | "scope-invent"
            | "scope-next"
            | "scope-feedback"
            | "scope-activate"
            | "concept-start"
            | "concept-next"
            | "concept-feedback"
            | "concept-activate"
            | "concept-member"
            | "concept-relation"
            | "define"
            | "read"
            | "a9-read-evidence"
            | "a9-read-evidence-windows"
            | "a9-read-evidence-windows-attention"
            | "a9-attention-plan"
            | "a9-attention-next"
            | "a9-attention-train"
            | "a9-attention-status"
            | "a9-attention-challenge"
            | "quantifier-start"
            | "quantifier-next"
            | "quantifier-feedback"
            | "quantifier-challenge"
            | "quantifier-status"
            | "quantifier-activate"
            | "quantifier-apply"
            | "quantifier-verify"
            | "quantifier-simulate"
            | "structured-scene-propose"
            | "structured-scene-project"
            | "structured-scene-link"
            | "structured-scene-verify-link"
            | "grounded-operator-propose"
            | "grounded-operator-prepare"
            | "grounded-operator-verify"
            | "grounded-operator-record"
            | "grounded-operator-status"
            | "procedural-catalog"
            | "procedural-start"
            | "procedural-status"
            | "procedural-history"
            | "procedural-next"
            | "procedural-observe"
            | "procedural-challenge"
            | "procedural-activate"
            | "procedural-apply"
            | "procedural-verify"
            | "procedural-counterexample"
            | "procedural-simulate"
            | "grounded-procedural-start"
            | "grounded-procedural-status"
            | "grounded-procedural-next"
            | "grounded-procedural-observe"
            | "grounded-procedural-challenge"
            | "grounded-procedural-activate"
            | "grounded-procedural-apply"
            | "grounded-procedural-verify"
            | "a9r-catalog-status"
            | "a9r-compose-propose"
            | "a9r-compose-replay"
            | "a9s-catalog-status"
            | "a9s-compose-propose"
            | "a9s-compose-replay"
            | "a9u-compose-propose"
            | "a9u-compose-replay"
            | "a9t-wrapper-status"
            | "a9t-star-status"
            | "a9q-local-question-prior-status"
            | "a9q-local-question-prior-propose"
            | "a9q-local-question-prior-verify"
            | "question-grammar-status"
            | "question-grammar-propose"
            | "question-grammar-replay"
            | "a9q-morphology-catalog"
            | "a9q-question-candidate-propose"
            | "a9q-question-candidate-verify"
            | "a9q-morphology-propose"
            | "a9q-morphology-verify"
            | "opaque-count-answer-world"
            | "opaque-count-answer-status"
            | "opaque-count-answer-apply"
            | "opaque-count-answer-verify"
            | "nat-count-question-syntax-propose"
            | "nat-count-question-scene-project"
            | "nat-count-question-scene-verify"
            | "nat-count-feasibility"
            | "nat-count-feasibility-verify"
            | "nat-count-intervention-generate"
            | "nat-count-intervention-verify"
            | "nat-count-syntax-propose"
            | "nat-count-scene-project"
            | "nat-count-scene-verify"
            | "nat-count-grounded-start"
            | "nat-count-grounded-observe"
            | "nat-count-grounded-status"
            | "nat-count-grounded-verify"
            | "nat-count-catalog"
            | "nat-count-start"
            | "nat-count-status"
            | "nat-count-next"
            | "nat-count-observe"
            | "nat-count-challenge"
            | "nat-count-activate"
            | "nat-count-apply"
            | "nat-count-verify"
            | "procedure-inquiries"
            | "procedure-list"
            | "procedure-discover"
            | "procedure-promote"
            | "procedure-status"
            | "procedure-compose"
            | "procedure-apply"
            | "procedure-verify"
            | "a9e-logic-propose"
            | "a9e-logic-infer"
            | "a9e-logic-verify-english"
            | "a9e-logic-check-typed"
            | "a9e-logic-verify"
            | "discourse-observe"
            | "discourse-view"
            | "discourse-query"
            | "syntax-summary"
            | "syntax-probe"
            | "ewt-lexicon-summary"
            | "ewt-lexicon-lookup"
            | "a7b-decode"
            | "a7f-decode"
            | "a7f-semantics"
            | "role-document-observe"
            | "role-document-view"
            | "role-document-probe"
            | "role-reference-status"
            | "role-reference-next"
            | "role-reference-pair"
            | "role-reference-feedback"
            | "role-reference-verify"
            | "boundary-status"
            | "boundary-next"
            | "boundary-infer"
            | "boundary-member"
            | "boundary-ask-english"
            | "a7c-negation"
            | "a7h-scope-propose"
            | "a7h-scope-status"
            | "a7h-scope-apply"
            | "a7h-scope-acquire"
            | "role-prior-summary"
            | "role-prior-probe"
            | "roleset-metadata-summary"
            | "roleset-metadata-lookup"
            | "roleset-metadata-by-id"
            | "discourse-resolve-proposals"
            | "discourse-deduce"
            | "discourse-question"
            | "discourse-verify-witnesses"
            | "negation-scope-status"
            | "negation-scope-next"
            | "negation-scope-apply"
            | "negation-scope-simulate"
            | "context-next"
            | "context-member"
            | "discourse-observe-a7b"
            | "discourse-role-projection"
            | "evidence-view"
            | "evidence-assess"
            | "evidence-next"
            | "chart-parse"
            | "chart-compare"
            | "document-observe"
            | "document-query"
    )
}
pub fn serve_web(path: &Path, port: u16) -> Res<()> {
    if port == 0 {
        return Err("choose a nonzero loopback port".into());
    }
    // Check DB access before exposing a UI; every request subsequently
    // uses the same durable-open/commit/close path as the local protocol.
    Store::open(path)?.close()?;
    let mut secret = [0u8; 32];
    getrandom::fill(&mut secret).map_err(|e| format!("session entropy: {e}"))?;
    let token: String = secret.iter().map(|b| format!("{b:02x}")).collect();
    let host = format!("127.0.0.1:{port}");
    let origin = format!("http://{host}");
    let server = Server::http(&host).map_err(|e| format!("could not listen on {host}: {e}"))?;
    println!("IDEA local workspace: {origin} (loopback only; Ctrl-C to stop)");
    for mut req in server.incoming_requests() {
        if header(&req, "Host").as_deref() != Some(&host) {
            fail(req, 403, "invalid local host");
            continue;
        }
        match (req.method(), req.url()) {
            (Method::Get, "/") => send(
                req,
                200,
                PAGE.replace("__IDEA_TOKEN__", &token),
                "text/html; charset=utf-8",
            ),
            (Method::Get, "/app.css") => send(req, 200, CSS.into(), "text/css; charset=utf-8"),
            (Method::Get, "/app.js") => {
                send(req, 200, JS.into(), "application/javascript; charset=utf-8")
            }
            (Method::Post, "/api") => {
                if header(&req, "Origin").as_deref() != Some(&origin)
                    || header(&req, "X-IDEA-Token").as_deref() != Some(&token)
                {
                    fail(req, 403, "invalid session or origin");
                    continue;
                }
                if !header(&req, "Content-Type")
                    .is_some_and(|x| x.split(';').next() == Some("application/json"))
                {
                    fail(req, 415, "expected JSON");
                    continue;
                }
                if req.body_length().is_none_or(|n| n > MAX_BODY) {
                    fail(req, 413, "request requires a bounded Content-Length");
                    continue;
                }
                let mut raw = Vec::new();
                if req
                    .as_reader()
                    .take(MAX_BODY as u64 + 1)
                    .read_to_end(&mut raw)
                    .is_err()
                {
                    fail(req, 400, "unable to read request");
                    continue;
                }
                if raw.len() > MAX_BODY {
                    fail(req, 413, "request too large");
                    continue;
                }
                let request: Value = match serde_json::from_slice(&raw) {
                    Ok(v) => v,
                    Err(_) => {
                        fail(req, 400, "invalid JSON");
                        continue;
                    }
                };
                if !request["op"].as_str().is_some_and(allowed) {
                    fail(req, 400, "operation unavailable in browser");
                    continue;
                }
                let response = (|| -> Res<Value> {
                    let mut store = Store::open(path)?;
                    let result = dispatch(&mut store, &request);
                    store.close()?;
                    result
                })();
                match response {
                    Ok(v) => send(
                        req,
                        200,
                        json!({"ok":true,"result":v}).to_string(),
                        "application/json; charset=utf-8",
                    ),
                    Err(e) => fail(req, 400, &e.to_string()),
                }
            }
            _ => fail(req, 404, "not found"),
        }
    }
    Ok(())
}
