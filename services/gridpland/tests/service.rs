//! The service as a program asks it, over a folder of its own.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use gridplan_core::{RunOptions, demo};
use gridplan_events::payload::{Reason, StreetAnswered, StreetWithdrawn};
use gridplan_events::{STREET_ANSWERED, STREET_WITHDRAWN, envelope};
use gridplan_service::{Access, Token, ops};
use gridpland::{Planner, router};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tower::ServiceExt;

const HOST: &str = "127.0.0.1:8090";

struct Service {
    folder: PathBuf,
    planner: Arc<Planner>,
    router: Router,
}

/// A service over a folder with one short study.
fn service(name: &str, read_only: bool, token: Option<&str>) -> Service {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("street.json"), demo::STREET).unwrap();
    std::fs::write(folder.join("a.toml"), short()).unwrap();
    open(folder, read_only, token)
}

/// A service over a folder as it is.
fn open(folder: PathBuf, read_only: bool, token: Option<&str>) -> Service {
    let planner =
        Planner::new(folder.clone(), "urn:gridplan:test", read_only, RunOptions::default()).unwrap();
    let planner = Arc::new(planner);
    let access = Access::new(HOST.parse().unwrap(), None, token.map(Token::new)).unwrap();
    Service { folder, router: access.guard(router(planner.clone())), planner }
}

fn short() -> String {
    let study = demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2026]");
    study.split("[[fix]]").next().unwrap().to_owned()
}

impl Service {
    /// Looks at the folder until everything is answered; how many streets were.
    fn settle(&self) -> usize {
        // A file has to look the same twice, so the first look may find nothing to do.
        usize::from(self.planner.step())
            + std::iter::repeat_with(|| self.planner.step()).take_while(|worked| *worked).count()
    }

    async fn ask(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder().method(method).uri(path);
        if !headers.iter().any(|(name, _)| *name == "host") {
            request = request.header("host", HOST);
        }
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response =
            self.router.clone().oneshot(request.body(Body::from(body.to_owned())).unwrap()).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 26).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        (status, serde_json::from_str(&text).unwrap_or(Value::String(text)))
    }

    async fn get(&self, path: &str) -> (StatusCode, Value) {
        self.ask("GET", path, &[], "").await
    }
}

#[tokio::test]
async fn what_changes_is_answered_again_and_nothing_else() {
    let at = service("current", false, None);
    assert_eq!(at.settle(), 1);
    assert_eq!(at.settle(), 0);
    let (_, now) = at.get("/api/v1/area").await;
    assert_eq!(now["waiting"], 0);
    assert_eq!(now["streets"][0]["verdict"]["until"], 2026);

    // The answer is the command line's, and so are the files.
    let (street, study, ..) = gridplan::files::open(&at.folder.join("a.toml")).unwrap();
    let outcome = gridplan_core::run(&street, &study, &RunOptions::default()).unwrap();
    assert_eq!(now["streets"][0]["verdict"], json!(outcome.verdict));
    assert!(["a.html", "area.html", "area.csv"].iter().all(|file| at.folder.join(file).is_file()));

    // A new grid is a change, a new study too, and a study that is gone is gone.
    std::fs::write(at.folder.join("street.json"), format!("{}\n", demo::STREET)).unwrap();
    at.planner.step();
    assert_eq!(at.get("/api/v1/streets/a.toml").await.1["current"], false);
    assert_eq!(at.settle(), 1);
    std::fs::write(at.folder.join("b.toml"), "years = 7").unwrap();
    assert_eq!(at.settle(), 1);
    let (_, now) = at.get("/api/v1/area").await;
    assert_eq!(now["refused"][0]["file"], "b.toml");
    std::fs::remove_file(at.folder.join("a.toml")).unwrap();
    at.settle();
    assert_eq!(at.get("/api/v1/area").await.1["streets"], json!([]));

    let ready = async || {
        let planner = at.planner.clone();
        let ops = ops::router("gridplan", "0", move || planner.health());
        ops.oneshot(Request::get("/readyz").body(Body::empty()).unwrap()).await.unwrap().status()
    };
    assert_eq!(ready().await, StatusCode::OK);
    std::fs::remove_dir_all(&at.folder).unwrap();
    at.planner.step();
    assert_eq!(ready().await, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(at.get("/readyz").await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_event_says_what_changed_and_nothing_twice() {
    let at = service("events", false, None);
    let study = at.folder.join("a.toml");
    let news = async |at: &Service, cursor: &str| {
        at.settle();
        at.settle();
        let (status, page) = at.get(&format!("/api/v1/events?cursor={cursor}")).await;
        assert_eq!(status, StatusCode::OK, "{page}");
        let items = page["items"].as_array().unwrap().iter().map(|e| e.to_string().into_bytes()).collect();
        (items, page["next_cursor"].as_str().unwrap().to_owned())
    };
    let (events, cursor): (Vec<Vec<u8>>, _) = news(&at, "0").await;
    let (event, first) = envelope::open::<StreetAnswered>(&STREET_ANSWERED, &events[0]).unwrap();
    assert_eq!((events.len(), event.subject(), first.until), (1, Some("a.toml"), Some(2026)));
    assert!(!String::from_utf8_lossy(&events[0]).contains("r_ohm"));

    // Another text with the same answer is no news, and neither is a restart.
    std::fs::write(&study, format!("{}# changed\n", short())).unwrap();
    assert!(news(&at, &cursor).await.0.is_empty());
    let at = open(at.folder, false, None);
    assert!(news(&at, &cursor).await.0.is_empty());

    std::fs::write(&study, short().replace("accept = 0.10", "accept = 0.11")).unwrap();
    let (events, cursor) = news(&at, &cursor).await;
    let changed = envelope::open::<StreetAnswered>(&STREET_ANSWERED, &events[0]).unwrap().1;
    assert_eq!((events.len(), changed.accept), (1, 0.11));

    std::fs::write(&study, "years = 7").unwrap();
    let (events, cursor) = news(&at, &cursor).await;
    let refused = envelope::open::<StreetWithdrawn>(&STREET_WITHDRAWN, &events[0]).unwrap().1;
    assert_eq!((events.len(), refused.reason), (1, Reason::Refused));
    std::fs::write(&study, short()).unwrap();
    let (events, cursor) = news(&at, &cursor).await;
    assert_eq!(events.len(), 1);

    // Gone while the service was off.
    std::fs::remove_file(&study).unwrap();
    let at = open(at.folder, false, None);
    let (events, cursor) = news(&at, &cursor).await;
    let removed = envelope::open::<StreetWithdrawn>(&STREET_WITHDRAWN, &events[0]).unwrap().1;
    assert_eq!((events.len(), removed.reason), (1, Reason::Removed));
    assert!(news(&at, &cursor).await.0.is_empty());
    assert_eq!(at.get("/api/v1/events?cursor=3").await.0, StatusCode::BAD_REQUEST);
    assert_eq!(at.get("/api/v1/events?limit=2").await.1["items"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn an_event_that_could_not_be_written_is_written_later() {
    let at = service("late-event", false, None);
    let journal = at.folder.join("events.jsonl");
    // A folder in the place of the file: nothing can be added to it.
    std::fs::create_dir(&journal).unwrap();
    at.settle();
    assert_eq!(at.get("/api/v1/area").await.1["total"], 1);
    std::fs::remove_dir(&journal).unwrap();
    assert_eq!(at.settle(), 0);
    let events = at.get("/api/v1/events").await.1;
    assert_eq!(events["items"].as_array().unwrap().len(), 1, "{events}");
    at.settle();
    assert_eq!(at.get("/api/v1/events").await.1, events);

    std::fs::write(&journal, "<<<<<<< HEAD\n").unwrap();
    let again = Planner::new(at.folder.clone(), "urn:gridplan:test", false, RunOptions::default());
    assert!(again.unwrap_err().starts_with("events.jsonl: line 1 is no event"));
}

#[tokio::test]
async fn a_file_taken_away_for_a_moment_loses_nothing() {
    let at = service("moment", false, None);
    at.settle();
    let (study, aside) = (at.folder.join("a.toml"), at.folder.join("a.toml~"));
    std::fs::rename(&study, &aside).unwrap();
    at.planner.step();
    assert_eq!(at.get("/api/v1/area").await.1["total"], 1);
    std::fs::rename(&aside, &study).unwrap();
    assert_eq!(at.settle(), 0);
    assert_eq!(at.get("/api/v1/events").await.1["items"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn a_refusal_is_a_problem_and_keeps_the_place_of_the_folder_to_itself() {
    let at = service("refusals", false, Some("s3cret"));
    at.settle();
    let token = ("authorization", "Bearer s3cret");
    for (method, path, headers, status) in [
        ("GET", "/api/v1/area?year=soon", vec![token], StatusCode::BAD_REQUEST),
        ("GET", "/api/v1/nothing", vec![token], StatusCode::NOT_FOUND),
        ("DELETE", "/api/v1/area", vec![token], StatusCode::METHOD_NOT_ALLOWED),
        ("POST", "/api/v1/studies", vec![token], StatusCode::UNSUPPORTED_MEDIA_TYPE),
        ("GET", "/api/v1/area", vec![], StatusCode::UNAUTHORIZED),
        ("GET", "/api/v1/area", vec![token, ("host", "evil.example")], StatusCode::FORBIDDEN),
    ] {
        let (found, problem) = at.ask(method, path, &headers, "{}").await;
        assert_eq!((found, &problem["status"]), (status, &json!(status.as_u16())), "{method} {path}");
        assert!(problem["detail"].as_str().is_some_and(|why| !why.is_empty()), "{problem}");
    }
    // The study it follows is no text: the refusal names the file, not where the folder lies.
    std::fs::write(at.folder.join("base.toml"), b"\xff").unwrap();
    let etag = at.ask("GET", "/api/v1/streets/a.toml", &[token], "").await.1["etag"].clone();
    let follower = "like = \"base.toml\"\ngrid = \"street.json\"\n";
    let headers = [token, ("if-match", etag.as_str().unwrap())];
    let (status, refusal) = at.ask("PUT", "/api/v1/streets/a.toml/study", &headers, follower).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(refusal["problems"][0]["place"]["en"], "base.toml", "{refusal}");
    std::fs::remove_dir_all(&at.folder).unwrap();
    at.planner.step();
    let trouble = at.ask("GET", "/api/v1/area", &[token], "").await.1["trouble"].to_string();
    assert!(trouble.contains("refusals: not found"), "{trouble}");
    assert!(!trouble.contains(&*at.folder.to_string_lossy()), "{trouble}");
}

#[cfg(unix)]
#[tokio::test]
async fn a_saved_study_keeps_its_place_and_who_may_write_it() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let at = service("permissions", false, None);
    let real = at.folder.join("real");
    std::fs::rename(at.folder.join("a.toml"), &real).unwrap();
    symlink("real", at.folder.join("a.toml")).unwrap();
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o664)).unwrap();
    at.settle();
    let etag = at.get("/api/v1/streets/a.toml").await.1["etag"].as_str().unwrap().to_owned();
    let changed = format!("{}# changed\n", short());
    let path = "/api/v1/streets/a.toml/study";
    assert_eq!(at.ask("PUT", path, &[("if-match", &etag)], &changed).await.0, StatusCode::OK);
    assert!(at.folder.join("a.toml").is_symlink());
    assert_eq!(std::fs::read_to_string(&real).unwrap(), changed);
    assert_eq!(std::fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o664);
}

#[tokio::test]
async fn a_study_is_saved_only_if_it_is_accepted_and_current() {
    let at = service("save", false, None);
    at.settle();
    let path = "/api/v1/streets/a.toml/study";
    let (_, street) = at.get("/api/v1/streets/a.toml").await;
    let etag = street["etag"].as_str().unwrap().to_owned();
    let save = async |etag: &str, text: &str| at.ask("PUT", path, &[("if-match", etag)], text).await;
    let on_disk = || std::fs::read_to_string(at.folder.join("a.toml")).unwrap();

    assert_eq!(at.ask("PUT", path, &[], "x").await.0, StatusCode::PRECONDITION_REQUIRED);
    let (status, refusal) = save(&etag, &short().replace("accept = 0.10", "accept = 9")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(refusal["problems"][0]["place"]["en"], "accept");
    for outside in ["../street.json", "/etc/hosts", "..", "sub\\\\street.json", "sub/street.json"] {
        let (status, refusal) = save(&etag, &short().replace("street.json", outside)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{outside}");
        assert_eq!(refusal["problems"][0]["place"]["en"], "grid", "{refusal}");
    }
    // A folder that is no grid says why, at the grid's name, without the server's path.
    std::fs::create_dir(at.folder.join("lines")).unwrap();
    let (status, refusal) = save(&etag, &short().replace("street.json", "lines")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(refusal["problems"][0]["place"]["en"], "lines", "{refusal}");
    assert!(refusal.to_string().contains("Node.csv"), "{refusal}");
    assert!(!refusal.to_string().contains(&*at.folder.to_string_lossy()), "{refusal}");
    assert_eq!(on_disk(), short());

    let changed = format!("{}# changed\n", short());
    let (status, saved) = save(&format!("\"{etag}\""), &changed).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(on_disk(), changed);
    assert_eq!(save(&etag, &short()).await.0, StatusCode::PRECONDITION_FAILED);
    assert_eq!(on_disk(), changed);
    let large = "x".repeat((1 << 20) + 1);
    assert_eq!(save(saved["etag"].as_str().unwrap(), &large).await.0, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(at.settle(), 1);

    let read_only = service("read-only", true, None);
    read_only.settle();
    assert_eq!(read_only.ask("PUT", path, &[("if-match", &etag)], &short()).await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn followers_change_with_the_study_they_follow_and_a_restart_calculates_nothing() {
    let at = service("follow", false, None);
    let follower =
        |accept: &str| format!("{accept}like = \"a.toml\"\nname = \"Follower\"\ngrid = \"street.json\"\n");
    std::fs::write(at.folder.join("b.toml"), follower("")).unwrap();
    std::fs::write(at.folder.join("own.toml"), follower("accept = 0.3\n")).unwrap();
    std::fs::write(at.folder.join("chain.toml"), follower("").replace("a.toml", "b.toml")).unwrap();
    std::fs::write(at.folder.join("lost.toml"), follower("").replace("a.toml", "../a.toml")).unwrap();
    assert_eq!(at.settle(), 5);
    let accept = async |at: &Service, file: &str| {
        at.get(&format!("/api/v1/streets/{file}")).await.1["outcome"]["study"]["accept"].clone()
    };
    assert_eq!((accept(&at, "b.toml").await, accept(&at, "own.toml").await), (json!(0.1), json!(0.3)));
    let (_, base) = at.get("/api/v1/streets/a.toml").await;
    assert_eq!(base["followers"], 2);
    let (_, now) = at.get("/api/v1/area").await;
    assert_eq!(now["refused_total"], 2);
    assert_eq!(now["refused"][0]["problems"][0]["place"]["en"], "like", "{now}");

    // Everything is still known after a restart, a damaged answer is calculated again.
    let report = |name: &str| std::fs::metadata(at.folder.join(name)).unwrap().modified().unwrap();
    std::fs::write(at.folder.join(".gridplan/own.toml.json"), "{").unwrap();
    let (kept, damaged) = (report("b.html"), report("own.html"));
    let again = open(at.folder.clone(), false, None);
    assert_eq!(again.settle(), 5);
    assert_eq!(again.get("/api/v1/area").await.1["streets"], now["streets"]);
    assert_eq!(report("b.html"), kept);
    assert!(report("own.html") > damaged);

    let changed = short().replace("accept = 0.10", "accept = 0.2");
    std::fs::write(at.folder.join("a.toml"), changed).unwrap();
    // The two that follow it, the one that says so itself included, and the one like a follower.
    assert_eq!(again.settle(), 3);
    assert_eq!((accept(&again, "b.toml").await, accept(&again, "own.toml").await), (json!(0.2), json!(0.3)));
}

#[tokio::test]
async fn a_choice_is_found_paged_and_walked_through() {
    let at = service("choice", false, None);
    for name in ["Bergstraße", "Talstraße", "Am Berg"] {
        let study = format!("like = \"a.toml\"\nname = \"{name}\"\ngrid = \"street.json\"\n");
        std::fs::write(at.folder.join(format!("{name}.toml")), study).unwrap();
    }
    at.settle();
    let names = async |query: &str| {
        let (status, now) = at.get(&format!("/api/v1/area?{query}")).await;
        assert_eq!(status, StatusCode::OK, "{now}");
        let names: Vec<_> = now["streets"].as_array().unwrap().iter().map(|s| s["name"].clone()).collect();
        (now["found"].as_u64().unwrap(), names)
    };
    assert_eq!(names("find=BERG").await, (2, vec![json!("Am Berg"), json!("Bergstraße")]));
    assert_eq!(names("limit=1&from=1").await, (4, vec![json!("Bergstraße")]));
    assert_eq!(names("year=0").await.0, 4);
    assert_eq!(names("year=2026").await.0, 0);
    assert_eq!(names("unsolved=true").await.0, 0);
    let (_, street) = at.get("/api/v1/streets/Am%20Berg.toml?find=berg").await;
    assert_eq!((&street["place"], &street["found"]), (&json!(1), &json!(2)));
    assert_eq!((&street["before"], &street["after"]["name"]), (&Value::Null, &json!("Bergstraße")));
    let (_, table) = at.get("/api/v1/area.csv").await;
    assert_eq!(table.as_str().unwrap().lines().count(), 5);
    // Refused studies are in the table of all and where a search finds them, in no other choice.
    std::fs::write(at.folder.join("bad.toml"), "x").unwrap();
    at.settle();
    for (query, lines) in [("", 6), ("?find=bad", 2), ("?find=berg", 3), ("?year=0", 5)] {
        let (_, table) = at.get(&format!("/api/v1/area.csv{query}")).await;
        assert_eq!(table.as_str().unwrap().lines().count(), lines, "{query}");
    }
}

#[tokio::test]
async fn nothing_outside_the_folder_is_read() {
    let at = service("outside", false, None);
    std::fs::write(at.folder.join("c.toml"), short().replace("street.json", "../outside/street.json"))
        .unwrap();
    std::fs::write(at.folder.join("d.toml"), "grid = \"street.json\"\nlike = \"../outside/a.toml\"\n")
        .unwrap();
    at.settle();
    let (_, now) = at.get("/api/v1/area").await;
    assert_eq!(now["refused"][0]["problems"][0]["place"]["en"], "grid", "{now}");
    assert_eq!(now["refused"][1]["problems"][0]["place"]["en"], "like", "{now}");
    for path in ["street.json", "..%2Foutside%2Fa.toml", "%2Fetc%2Fhosts", "area.csv"] {
        assert_eq!(at.get(&format!("/api/v1/streets/{path}")).await.0, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(
            at.get(&format!("/api/v1/streets/{path}/report")).await.0,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
}

#[tokio::test]
async fn foreign_hosts_origins_and_wrong_tokens_get_nothing() {
    let at = service("access", false, Some("s3cret"));
    at.settle();
    let status = async |headers: &[(&str, &str)]| at.ask("GET", "/api/v1/area", headers, "").await.0;
    let right = ("authorization", "Bearer s3cret");
    assert_eq!(status(&[right]).await, StatusCode::OK);
    // A browser sends what its user typed: any name, and the token.
    assert_eq!(status(&[("authorization", "Basic YW55OnMzY3JldA==")]).await, StatusCode::OK);
    assert_eq!(status(&[right, ("origin", "http://127.0.0.1:8090")]).await, StatusCode::OK);
    assert_eq!(status(&[]).await, StatusCode::UNAUTHORIZED);
    assert_eq!(status(&[("authorization", "Bearer s3creT")]).await, StatusCode::UNAUTHORIZED);
    assert_eq!(status(&[right, ("host", "evil.example")]).await, StatusCode::FORBIDDEN);
    assert_eq!(status(&[right, ("origin", "https://evil.example")]).await, StatusCode::FORBIDDEN);
    assert_eq!(status(&[right, ("origin", "null")]).await, StatusCode::FORBIDDEN);
    assert_eq!(at.ask("POST", "/mcp", &[], "{}").await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(format!("{:?}", Token::new("s3cret")), "Token(…)");

    let everywhere: SocketAddr = "0.0.0.0:8090".parse().unwrap();
    assert!(Access::new(everywhere, None, Some(Token::new("x"))).is_err());
    assert!(Access::new(everywhere, Some("https://plan.example"), None).is_err());
    assert!(Access::new(everywhere, Some("https://plan.example/x"), Some(Token::new("x"))).is_err());
    assert!(Access::new(everywhere, Some("https://plan.example"), Some(Token::new("x"))).is_ok());
}

#[tokio::test]
async fn an_agent_reads_the_same_and_changes_nothing() {
    let at = service("agent", false, None);
    at.settle();
    let headers = [
        ("content-type", "application/json"),
        ("accept", "application/json, text/event-stream"),
        ("mcp-protocol-version", "2025-11-25"),
    ];
    let call = async |method: &str, params: Value| {
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        let (status, answer) = at.ask("POST", "/mcp", &headers, &body.to_string()).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        answer["result"].clone()
    };
    let tools = call("tools/list", json!({})).await;
    let tools = tools["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 2);
    assert!(tools.iter().all(|tool| tool["annotations"]["readOnlyHint"] == true), "{tools:?}");
    let before = std::fs::read(at.folder.join("a.toml")).unwrap();
    let all = call("tools/call", json!({ "name": "list_streets", "arguments": {} })).await;
    assert_eq!(all["structuredContent"], at.get("/api/v1/area").await.1);
    let one = call("tools/call", json!({ "name": "get_street", "arguments": { "file": "a.toml" } })).await;
    assert_eq!(one["structuredContent"]["outcome"]["verdict"]["until"], 2026);
    assert_eq!(std::fs::read(at.folder.join("a.toml")).unwrap(), before);
}

const DECISION: &str = "[decision]\nfix = \"Regelbarer Trafo\"\nyear = 2029\n\
                        reason = \"Im Zug der Straße\"\nby = \"A. Muster\"\ndate = \"2026-12\"\n";

#[tokio::test]
async fn a_rate_or_a_decision_reaches_everything_and_calculates_nothing() {
    let at = service("decided", false, None);
    let full = demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2030, 2035]");
    std::fs::write(at.folder.join("a.toml"), &full).unwrap();
    // It has the fixes of a.toml, but its own in place of the one of the same name.
    let follower = "name = \"B\"\ngrid = \"street.json\"\nlike = \"a.toml\"\n\
                    [homes]\ncount = { 2124 = 6 }\n[[fix]]\nname = \"Zweites Kabel\"\nsecond_cable_to = 120\ntransformer_kva = 400\n";
    std::fs::write(at.folder.join("b.toml"), follower).unwrap();
    at.settle();
    let calculated = std::cell::RefCell::new(at.planner.calculated());
    let untouched = || calculated.replace(at.planner.calculated()) == at.planner.calculated();
    let streets = async |query: &str| at.get(&format!("/api/v1/area?{query}")).await.1;
    let open = streets("decided=false").await;
    assert_eq!((&open["found"], &streets("decided=true").await["found"]), (&json!(2), &json!(0)), "{open}");

    std::fs::write(at.folder.join("a.toml"), full.replace("400 = 30000", "400 = 20000")).unwrap();
    assert_eq!(at.settle(), 2);
    let now = streets("").await;
    let eur = |now: &Value, file: &str| {
        let street = now["streets"].as_array().unwrap().iter().find(|s| s["file"] == file).unwrap().clone();
        street["plan"]["price"]["transformer_eur"].clone()
    };
    assert_eq!((eur(&now, "a.toml"), eur(&now, "b.toml")), (Value::Null, json!(20_000.0)), "{now}");
    assert!(untouched());

    // The desk saves a decision as it saves a study.
    let text = full.clone() + DECISION;
    let etag = at.get("/api/v1/streets/a.toml").await.1["etag"].as_str().unwrap().to_owned();
    let save = async |etag: &str, text: &str| {
        at.ask("PUT", "/api/v1/streets/a.toml/study", &[("if-match", etag)], text).await
    };
    assert_eq!(save(&etag, &text).await.0, StatusCode::OK);
    assert_eq!(at.get("/api/v1/streets/a.toml").await.1["current"], false);
    assert_eq!(save(&etag, &full).await.0, StatusCode::PRECONDITION_FAILED);
    at.settle();
    assert!(untouched());
    let (_, street) = at.get("/api/v1/streets/a.toml").await;
    assert_eq!((&street["plan"]["decided"], &street["plan"]["year"]), (&json!(true), &json!(2029)));
    assert_eq!(street["outcome"]["study"]["decision"]["reason"], "Im Zug der Straße");
    assert_eq!(streets("decided=true").await["streets"][0]["file"], "a.toml");
    assert_eq!(streets("decided=false").await["streets"][0]["file"], "b.toml");
    assert_eq!(streets("build=2030").await["streets"][0]["file"], "a.toml");
    assert_eq!(streets("build=2035").await["streets"][0]["file"], "b.toml");
    assert_eq!(streets("build=0").await["found"], 0);

    // Whoever reads the events learns what, not who and why.
    let events = at.get("/api/v1/events?cursor=0").await.1;
    let of_a = |event: &&Value| event["subject"] == "a.toml";
    let last = events["items"].as_array().unwrap().iter().rfind(of_a).unwrap();
    assert_eq!(last["data"]["decided"], json!({"name": "Regelbarer Trafo", "year": 2029, "eur": 37_500.0}));
    assert!(!events.to_string().contains("Muster\"") && !events.to_string().contains("Im Zug"), "{events}");
}

#[tokio::test]
async fn a_choice_combines_its_counters_hold_and_a_decided_street_keeps_its_way_on() {
    let at = service("combined", false, None);
    let study = demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2030, 2035]");
    for name in ["Nord 1", "Nord 2", "Nord 3", "Süd 1"] {
        std::fs::write(at.folder.join(format!("{name}.toml")), study.replace("Musterstraße", name)).unwrap();
    }
    at.settle();
    let get = async |query: &str| at.get(&format!("/api/v1/area?{query}")).await.1;
    // A search is the scope: every total is of the streets it finds.
    let north = get("find=nord").await;
    assert_eq!((&north["total"], &north["all"], &north["found"]), (&json!(3), &json!(5), &json!(3)));
    assert_eq!(north["build"][1]["streets"], 3);
    assert_eq!(north["years"][1]["broken"], 3);
    let table = at.ask("GET", "/api/v1/area.csv?find=s%C3%BCd", &[], "").await.1;
    assert_eq!(table.as_str().unwrap().lines().count(), 2, "{table}");

    let path = "/api/v1/streets/Nord%202.toml";
    let street = at.get(path).await.1;
    let body = street["study"].as_str().unwrap().to_owned() + DECISION;
    let etag = street["etag"].as_str().unwrap();
    assert_eq!(at.ask("PUT", &format!("{path}/study"), &[("if-match", etag)], &body).await.0, StatusCode::OK);
    at.settle();
    let now = get("find=nord&build=2030").await;
    assert_eq!(
        now["counts"],
        json!({"any": 1, "undecided": 0, "decided": 1, "short": 1, "unsolved": 0, "holding": 0})
    );
    // Every counter is what its choice gives.
    for (state, query) in
        [("any", ""), ("undecided", "&decided=false"), ("decided", "&decided=true"), ("short", "&short=true")]
    {
        for time in ["", "&build=2030", "&build=2035", "&year=2035"] {
            let count = get(&format!("find=nord{time}")).await["counts"][state].clone();
            assert_eq!(count, get(&format!("find=nord{time}{query}")).await["found"], "{state} {time}");
        }
    }
    let street = at.get(&format!("{path}?decided=false")).await.1;
    assert_eq!((&street["place"], &street["found"]), (&Value::Null, &json!(3)));
    assert_eq!((&street["before"]["name"], &street["after"]["name"]), (&json!("Nord 1"), &json!("Nord 3")));
}

#[tokio::test]
async fn grids_without_a_study_are_named_and_get_one_and_nothing_is_replaced() {
    let at = service("grids", false, None);
    let study = demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2035]");
    std::fs::write(at.folder.join("first.toml"), study).unwrap();
    for name in ["new.json", "taken.json"] {
        std::fs::write(at.folder.join(name), demo::STREET).unwrap();
    }
    std::fs::write(at.folder.join("other.json"), "{}").unwrap();
    std::fs::write(at.folder.join("taken.toml"), "mine").unwrap();
    at.settle();
    let now = at.get("/api/v1/area").await.1;
    assert_eq!(now["grids"], json!(["new.json", "other.json", "taken.json"]));
    assert_eq!(now["leaders"][0]["file"], "first.toml");
    let ask = async |like: &str| {
        let body = json!({ "like": like }).to_string();
        at.ask("POST", "/api/v1/studies", &[("content-type", "application/json")], &body).await
    };
    assert_eq!(ask("../first.toml").await.0, StatusCode::NOT_FOUND);
    let (status, answer) = ask("first.toml").await;
    assert_eq!((status, &answer["written"]), (StatusCode::OK, &json!(1)), "{answer}");
    assert_eq!(
        answer["refused"][1]["problems"][0]["message"]["en"],
        "taken.toml: exists already; nothing is overwritten"
    );
    assert_eq!(std::fs::read_to_string(at.folder.join("taken.toml")).unwrap(), "mine");
    at.settle();
    assert_eq!(at.get("/api/v1/area").await.1["total"], 3);

    let still = service("grids-read-only", true, None);
    std::fs::write(still.folder.join("first.toml"), demo::STUDY).unwrap();
    still.planner.step();
    let headers = [("content-type", "application/json")];
    let refused = still.ask("POST", "/api/v1/studies", &headers, "{\"like\": \"first.toml\"}").await;
    assert_eq!(refused.0, StatusCode::FORBIDDEN);
}

/// Every field of a value is described, and every field described as required is there.
fn described(value: &Value, schema: &Value, all: &Value, at: &str) {
    if let Some(name) = schema["$ref"].as_str() {
        return described(value, &all[name.rsplit('/').next().unwrap()], all, at);
    }
    if let Some(choices) = schema["anyOf"].as_array() {
        if !value.is_null() {
            described(value, &choices[0], all, at);
        }
        return;
    }
    match value {
        Value::Array(items) => items.iter().for_each(|item| described(item, &schema["items"], all, at)),
        Value::Object(fields) if schema["properties"].is_object() => {
            for required in schema["required"].as_array().into_iter().flatten() {
                assert!(fields.contains_key(required.as_str().unwrap()), "{at} lacks {required}");
            }
            for (name, field) in fields {
                let known = &schema["properties"][name];
                assert!(known.is_object(), "{at}.{name} is not described");
                described(field, known, all, &format!("{at}.{name}"));
            }
        }
        _ => {}
    }
}

#[tokio::test]
async fn the_interface_is_as_described() {
    let at = service("described", false, None);
    std::fs::write(at.folder.join("full.toml"), format!("{}{DECISION}", demo::STUDY)).unwrap();
    std::fs::write(at.folder.join("wrong.toml"), "x").unwrap();
    at.settle();
    let (_, api) = at.get("/openapi.json").await;
    let all = &api["components"]["schemas"];
    for (path, name) in [
        ("/api/v1/area", "Now"),
        ("/api/v1/streets/full.toml", "Street"),
        ("/api/v1/streets/wrong.toml", "Street"),
    ] {
        let (status, value) = at.get(path).await;
        assert_eq!(status, StatusCode::OK);
        described(&value, &all[name], all, name);
    }
    let reads = api["paths"].as_object().unwrap().iter().filter(|(_, ways)| ways.get("get").is_some());
    for (path, _) in reads {
        assert_eq!(at.get(&path.replace("{file}", "full.toml")).await.0, StatusCode::OK, "{path}");
    }
}

#[tokio::test]
async fn a_folder_of_simbench_tables_is_a_grid_and_a_changed_table_a_change() {
    let at = service("simbench", false, None);
    let tables = concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/gridplan/tests/exports/street");
    std::fs::create_dir(at.folder.join("lv")).unwrap();
    for table in std::fs::read_dir(tables).unwrap() {
        let table = table.unwrap().path();
        std::fs::copy(&table, at.folder.join("lv").join(table.file_name().unwrap())).unwrap();
    }
    std::fs::create_dir(at.folder.join("photos")).unwrap();
    at.settle();
    assert_eq!(at.get("/api/v1/area").await.1["grids"], json!(["lv"]));

    let grid = gridplan::files::grid(&at.folder.join("lv")).unwrap().json().unwrap();
    let study = gridplan_core::starter(&grid, "lv", &[2026])
        .unwrap()
        .replace("accept = 0.0", "accept = 0.1")
        .replace("source = \"\"", "source = \"invented\"")
        .replace("date = \"\"", "date = \"2026-12\"")
        .replace("share = { }", "share = { 2026 = 0.1 }");
    std::fs::write(at.folder.join("lv.toml"), study).unwrap();
    at.settle();
    let now = at.get("/api/v1/area").await.1;
    assert_eq!(now["grids"], json!([]));
    assert_eq!(now["streets"].as_array().unwrap().len(), 2, "{now}");
    assert_eq!(at.settle(), 0);

    let loads = at.folder.join("lv/Load.csv");
    let changed = std::fs::read_to_string(&loads).unwrap().replacen("0.002", "0.003", 1);
    std::fs::write(loads, changed).unwrap();
    at.planner.step();
    assert_eq!(at.get("/api/v1/streets/lv.toml").await.1["current"], false);
    assert_eq!(at.settle(), 1);

    // What the tables hold and gridflow cannot represent is named by table, row and field, in both languages.
    let lines = at.folder.join("lv/Line.csv");
    let changed = std::fs::read_to_string(&lines).unwrap().replacen("NAYY 4x50 SE", "unheard of", 1);
    std::fs::write(lines, changed).unwrap();
    at.settle();
    let refused = &at.get("/api/v1/area").await.1["refused"][0];
    assert_eq!(refused["file"], "lv.toml");
    let problem = &refused["problems"][0];
    assert_eq!(problem["place"], json!({ "en": "grid, Line 0, type", "de": "Netz, Line 0, type" }));
    assert!(problem["message"]["de"].as_str().unwrap().starts_with("Verweist auf einen Typ"), "{problem}");
}

#[tokio::test]
async fn streets_are_chosen_by_start_and_by_what_is_missing() {
    let at = service("starts", true, None);
    // The leader states no surcharge, so its follower lacks it too; a third states all of its own.
    let study = demo::STUDY.replace("years = [2026, 2030, 2035, 2040, 2045]", "years = [2026, 2045]");
    let decided = |fix: &str| {
        format!(
            "\n[decision]\nfix = \"{fix}\"\nyear = 2040\nreason = \"r\"\nby = \"b\"\ndate = \"2026-12\"\n"
        )
    };
    let without: String =
        study.lines().filter(|l| !l.starts_with("regulated = ")).flat_map(|l| [l, "\n"]).collect();
    let write = |file: &str, text: String| std::fs::write(at.folder.join(file), text).unwrap();
    write("a.toml", without + &decided("Regelbarer Trafo"));
    write("b.toml", format!("grid = \"street.json\"\nlike = \"a.toml\"\n{}", decided("Regelbarer Trafo")));
    write("c.toml", study + &decided("Zweites Kabel"));
    at.settle();
    let (_, now) = at.get("/api/v1/area").await;
    let starts: Vec<_> =
        now["starts"].as_array().unwrap().iter().map(|s| (&s["year"], &s["streets"])).collect();
    // January 2040 less 24 and less 18 months.
    assert_eq!(starts, [(&json!(2038), &json!(3))], "{now}");
    let gap = &now["missing"][0];
    assert_eq!(
        (&gap["entry"], &gap["streets"], &gap["study"]),
        (&json!("prices.regulated"), &json!(2), &json!("a.toml"))
    );
    for (query, files) in [
        ("missing=prices.regulated", vec!["a.toml", "b.toml"]),
        ("missing=%3Cimg%20src%3Dx%3E", vec![]),
        ("start=2038&missing=prices.regulated&find=b", vec!["b.toml"]),
        ("start=2038", vec!["a.toml", "b.toml", "c.toml"]),
        ("start=0", vec![]),
    ] {
        let (_, now) = at.get(&format!("/api/v1/area?{query}")).await;
        let mut found: Vec<_> =
            now["streets"].as_array().unwrap().iter().map(|s| s["file"].as_str().unwrap()).collect();
        found.sort_unstable();
        assert_eq!(found, files, "{query}");
        assert_eq!(now["counts"]["any"], files.len(), "{query}");
        let (_, table) = at.get(&format!("/api/v1/area.csv?{query}")).await;
        assert_eq!(table.as_str().unwrap().lines().count(), files.len() + 1, "{query}");
    }
}
