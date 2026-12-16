use axum::{
    Json, Router,
    body::{Body, to_bytes},
    http::Request,
    routing::{get, post},
};
use base64::Engine;
use receipt_backend_api::{State, application, config::Config};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tower::ServiceExt;
const KEY: &str = "synthetic-test-key-not-a-real-secret";
const OCR_KEY: &str = "synthetic-ocr-service-key-for-tests";
const JOB_COMPLETION_TIMEOUT: Duration = Duration::from_secs(120);
fn configured_template() -> String {
    include_str!("../../docker/defaults/backend_api.toml")
        .replacen("jwt_secret = \"\"", &format!("jwt_secret = \"{KEY}\""), 1)
        .replacen("api_key = \"\"", &format!("api_key = \"{OCR_KEY}\""), 1)
}
#[test]
fn base_url_startup_updates_only_the_mount_and_preserves_existing_config() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    let template = configured_template();
    std::fs::write(&file, &template).unwrap();
    Config::load(&file, Some("/receipts/")).unwrap();
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        template.replacen("base_url = \"\"", "base_url = \"/receipts\"", 1)
    );
    let original = template.replacen("base_url = \"\"\n", "", 1);
    std::fs::write(&file, &original).unwrap();
    let config = Config::load(&file, None).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), original);
    let mounted = Config::load(&file, Some("/receipts/")).unwrap();
    assert_eq!(mounted.general.base_url, "/receipts");
    assert_eq!(mounted.inference.base_url, config.inference.base_url);
    assert_eq!(mounted.general.jwt_secret, config.general.jwt_secret);
    let saved = std::fs::read_to_string(&file).unwrap();
    assert_eq!(saved.matches("base_url = \"/receipts\"").count(), 1);
    assert_eq!(
        Config::load(&file, None).unwrap().general.base_url,
        "/receipts"
    );
    for invalid in ["https://example.test", "/../x", "//host", "/a\nb"] {
        assert!(Config::load(&file, Some(invalid)).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), saved);
    }
    Config::load(&file, Some("/receipts")).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), saved);
    for root in ["/", ""] {
        Config::load(&file, Some("/new")).unwrap();
        assert_eq!(
            Config::load(&file, Some(root)).unwrap().general.base_url,
            ""
        );
        assert_eq!(Config::load(&file, None).unwrap().general.base_url, "");
    }
}

#[tokio::test]
async fn base_url_mounts_the_entire_service() {
    let template = configured_template();
    let config = |path: &str| {
        Config::parse(&template.replacen("base_url = \"\"", &format!("base_url = \"{path}\""), 1))
    };
    for path in ["//host", "/../auth", "/a//b", "abc", "/x?y", "/x;Path="] {
        assert!(config(path).is_err());
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("prompt.toml"),
        include_str!("../../docker/defaults/prompt.toml"),
    )
    .unwrap();
    receipt_backend_api::db::Store::initialize(dir.path()).unwrap();
    let app = application(
        State::new(config("/tools/receipts/").unwrap(), dir.path().to_owned()).unwrap(),
    );
    for (path, status) in [
        ("/tools/receipts", 308),
        ("/health", 404),
        ("/tools/receipts/health", 200),
        ("/tools/receipts/api/auth/me", 401),
        ("/tools/receipts/receipt_master.apk", 401),
    ] {
        let response = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), status, "{path}");
    }
}
fn schema() -> Value {
    serde_json::from_str(include_str!("receipt_schema.json")).unwrap()
}
fn body() -> Value {
    use base64::Engine;
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(16, 16)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    json!({"model":"receipt-master","store":false,"messages":[{"role":"user","content":[{"type":"image_url","image_url":{"url":format!("data:image/png;base64,{}",base64::engine::general_purpose::STANDARD.encode(bytes.into_inner()))}}]}],"response_format":{"type":"json_schema","json_schema":{"name":"receipt","strict":true,"schema":schema()}}})
}
#[derive(Default)]
struct Mock {
    calls: Vec<Value>,
    events: Vec<String>,
    bad_json: bool,
    invalid_responses: usize,
    finish: bool,
    receipt_schema_error: bool,
    arithmetic_failures: usize,
    fail: bool,
    logo_id: Option<String>,
    welcome_text: Option<String>,
    restaurant_text: Option<String>,
    expanded_restaurant_text: Option<String>,
    header_box: Option<Value>,
    logo_delay_ms: u64,
    delay_ms: u64,
    first_response_gate: Option<Arc<tokio::sync::Notify>>,
}
struct Fixture {
    app: Router,
    token: String,
    mock: Arc<Mutex<Mock>>,
    dir: tempfile::TempDir,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn fixture(repair_attempts: usize) -> Fixture {
    let mock = Arc::new(Mutex::new(Mock::default()));
    let m = mock.clone();
    let h = mock.clone();
    let engine=Router::new().route("/v1/models",get(move||{let h=h.clone();async move{if h.lock().unwrap().fail{axum::http::StatusCode::SERVICE_UNAVAILABLE}else{axum::http::StatusCode::OK}}})).route("/v1/chat/completions",post(move|headers:axum::http::HeaderMap,Json(v):Json<Value>|{let m=m.clone();async move{
        if !headers.get("authorization").is_some_and(|v|v==format!("Bearer {OCR_KEY}").as_str()) {return (axum::http::StatusCode::UNAUTHORIZED,Json(json!({"error":"auth"})));}
        let (response,delay,gate)={
            let mut m=m.lock().unwrap();m.calls.push(v.clone());
            let logo=v["messages"][0]["content"].as_str().unwrap_or("").starts_with("Locate the complete store logo");
            let matching=v["messages"][0]["content"].as_str().unwrap_or("").starts_with("Compare the QUERY");
            m.events.push(if logo {"locate"}else if matching {"logo"}else{"vision"}.into());
            let selected=v["messages"][1]["content"].as_array().and_then(|parts|parts.iter().enumerate().skip(2).find(|(_,p)|p["image_url"]["url"].as_str().is_some_and(|url|Some(url)==m.logo_id.as_deref())).map(|(i,_)|format!("r{:02}",(i-1)/2)));
            let total=if m.arithmetic_failures>0 {"6.50"}else{"5.50"};
            if !logo && !matching { m.arithmetic_failures=m.arithmetic_failures.saturating_sub(1); }
            let line=|kind:&str,amount:&str,target:Value|json!({"name":"MILK","product_name":null,"kind":kind,"quantity":null,"quantity_unit":null,"unit_price":null,"amount":amount,"confidence":null,"discount_target_index":target,"review_notes":[],"sku":null,"tax_code":null,"is_weighed":false,"evidence":[],"package_weight":null,"package_weight_unit":null,"amount_basis":"gross"});
            let restaurant_text = if logo && m.events.iter().filter(|event| *event=="locate").count()==2 {
                m.expanded_restaurant_text.as_ref().or(m.restaurant_text.as_ref())
            } else {
                m.restaurant_text.as_ref()
            };
            let mut prediction=if matching {json!({"reference_id":selected})}else if logo {json!({"box":m.header_box.clone().unwrap_or(json!([50,20,950,500])),"welcome_text":m.welcome_text,"restaurant_text":restaurant_text})}else{json!({"store":null,"branch":null,"address":null,"country":"US","currency":"USD","local_time":null,"total":total,"lines":[line("product","3.00",Value::Null),line("product","3.00",Value::Null),line("item_discount","-0.50",json!(1))]})};
            if !logo && !matching && m.receipt_schema_error {prediction["lines"][0]["amount"]=json!(3);}
            let invalid=m.bad_json || m.invalid_responses>0;
            m.invalid_responses=m.invalid_responses.saturating_sub(1);
            let raw=json!({"choices":[{"finish_reason":if m.finish && !logo && !matching {"length"}else{"stop"},"message":{"content":if invalid {"not json".into()}else{prediction.to_string()},"reasoning_content":"private inference"}}],"usage":{"prompt_tokens":10,"completion_tokens":20,"total_tokens":30}});
            ((if m.fail {axum::http::StatusCode::SERVICE_UNAVAILABLE}else{axum::http::StatusCode::OK},Json(raw)),if matching {m.logo_delay_ms}else{m.delay_ms},m.first_response_gate.take())
        };
        if let Some(gate) = gate { gate.notified().await; }
        tokio::time::sleep(std::time::Duration::from_millis(delay)).await; response
    }}));
    let engine = engine.layer(axum::extract::DefaultBodyLimit::max(80 * 1024 * 1024));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        axum::serve(listener, engine).await.unwrap();
    });
    let dir = tempfile::tempdir().unwrap();
    let mut c = Config::parse(&configured_template()).unwrap();
    c.general.repair_attempts = repair_attempts;
    c.inference.base_url = format!("http://127.0.0.1:{port}/v1");
    c.inference.max_images = 4;
    c.general.apk_path = dir.path().join("receipt_master.apk");
    let data_dir = dir.path().join("data");
    receipt_backend_api::db::Store::initialize(&data_dir).unwrap();
    std::fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docker/defaults/prompt.toml"),
        data_dir.join("prompt.toml"),
    )
    .unwrap();
    receipt_backend_api::auth::Identities::initialize(&data_dir, false).unwrap();
    let identities = receipt_backend_api::auth::Identities::open(&data_dir).unwrap();
    let session = identities.login("admin", "admin", "test", KEY).unwrap();
    let user = identities
        .authenticate(session["access_token"].as_str().unwrap(), KEY)
        .unwrap();
    let session = identities
        .change_password(&user, "admin", "new-test-password-123", KEY)
        .unwrap();
    Fixture {
        token: session["access_token"].as_str().unwrap().to_owned(),
        app: application(State::new(c, data_dir).unwrap()),
        mock,
        dir,
        task,
    }
}
async fn request(
    f: &Fixture,
    method: &str,
    path: &str,
    body: Option<Value>,
    auth: bool,
) -> (u16, Value) {
    let mut b = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json");
    if auth {
        b = b.header("authorization", format!("Bearer {}", f.token));
    }
    let response = f
        .app
        .clone()
        .oneshot(
            b.body(Body::from(body.map(|v| v.to_string()).unwrap_or_default()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn wait_for_applied(f: &Fixture, job_id: &Value) {
    let store = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
    tokio::time::timeout(JOB_COMPLETION_TIMEOUT, async {
        loop {
            let job = store
                .recognition_action("get", &json!({"id": job_id}))
                .unwrap();
            match job["status"].as_str() {
                Some("applied") => break,
                Some("queued" | "running") => tokio::time::sleep(Duration::from_millis(100)).await,
                _ => panic!("Unexpected recognition job status: {job}"),
            }
        }
    })
    .await
    .expect("Recognition job must apply in the background");
}
#[tokio::test]
async fn mobile_round_trip() {
    let f = fixture(0).await;
    let (status, v) = request(&f, "POST", "/v1/chat/completions", Some(body()), true).await;
    assert_eq!(status, 200, "{v}");
    let parsed: Value =
        serde_json::from_str(v["choices"][0]["message"]["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        parsed["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["amount"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["3.00", "3.00", "-0.50"]
    );
    assert_eq!(v["usage"]["total_tokens"], 30);
    let calls = &f.mock.lock().unwrap().calls;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["model"], "qwen3.8-flash-next-nvfp4");
    assert!(calls[0].get("profile").is_none());
    assert_eq!(calls[0]["max_tokens"], 32768);
    assert_eq!(calls[0]["chat_template_kwargs"]["enable_thinking"], true);
    assert!(
        calls[0]["messages"]
            .to_string()
            .contains("data:image/png;base64,")
    );
}
#[tokio::test]
async fn model_inference_uses_configured_timeout() {
    let f = fixture(0).await;
    f.mock.lock().unwrap().delay_ms = 5_200;
    let (status, result) = request(&f, "POST", "/v1/chat/completions", Some(body()), true).await;
    assert_eq!(status, 200, "{result}");
}
#[tokio::test]
async fn store_alias_routes_only_its_prompt() {
    let f = fixture(0).await;
    for (store, profile) in [
        (Value::Null, "general"),
        (json!("Unknown Market"), "general"),
        (json!("Not Costco"), "general"),
        (json!(" COSTCO Wholesale "), "Costco"),
        (json!("skyFOODS"), "skyFOODS"),
        (json!("Sky Foods"), "skyFOODS"),
        (json!("H-Mart"), "H MART"),
        (json!("feilong"), "Fei Long"),
        (json!(" FEI LONG MARKET "), "Fei Long"),
        (json!("飛龍"), "Fei Long"),
        (json!("Not Fei Long"), "general"),
    ] {
        let mut b = body();
        b["receipt_context"] = json!({"known_store":store});
        // Mentioning a merchant in unstructured text must not switch profiles.
        b["messages"][0]["content"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type":"text","text":"Costco SkyFoods H Mart"}));
        let (status, result) = request(&f, "POST", "/v1/chat/completions", Some(b), true).await;
        assert_eq!(status, 200, "{result}");
        assert_eq!(result["receipt_parsing"]["profile"], profile);
        let calls = f.mock.lock().unwrap();
        let call = calls.calls.last().unwrap();
        assert_eq!(call["max_tokens"], 32768);
        let text = call["messages"].to_string();
        assert!(text.contains("Receipt-wide leading-number rule"));
        assert!(text.contains("exactly 7-digit"));
        assert!(text.contains("preserving leading zeros"));
        assert_eq!(
            text.contains("MERCHANT PROFILE: FEI LONG"),
            profile == "Fei Long"
        );
        if profile == "Fei Long" {
            assert!(text.contains("2 CHIVE FLOWER"));
            assert!(text.contains("TOTAL AMOUNT of that row"));
        }
    }
    for context in [json!("Costco"), json!({"known_store":42})] {
        let mut b = body();
        b["receipt_context"] = context;
        assert_eq!(
            request(&f, "POST", "/v1/chat/completions", Some(b), true)
                .await
                .0,
            400
        );
    }
}

#[tokio::test]
async fn invalid_requests_never_run_inference() {
    let f = fixture(0).await;
    assert_eq!(
        request(&f, "POST", "/v1/chat/completions", Some(body()), false)
            .await
            .0,
        401
    );
    for change in 0..6 {
        let mut b = body();
        match change {
            0 => b["model"] = json!("other"),
            1 => b["stream"] = json!(true),
            2 => {
                b["messages"][0]["content"][0]["image_url"]["url"] =
                    json!("http://169.254.169.254/a")
            }
            3 => {
                b["messages"][0]["content"][0]["image_url"]["url"] =
                    json!("data:image/jpeg;base64,aaaa")
            }
            4 => {
                b["response_format"]["json_schema"]["schema"] =
                    json!({"$ref":"https://example.com/schema"})
            }
            _ => {
                let part = b["messages"][0]["content"][0].clone();
                b["messages"][0]["content"] = json!(vec![part; 17]);
            }
        }
        assert!(
            [400, 404].contains(
                &request(&f, "POST", "/v1/chat/completions", Some(b), true)
                    .await
                    .0
            )
        );
    }
    assert!(f.mock.lock().unwrap().calls.is_empty());
}
#[tokio::test]
async fn inference_failures_and_readiness() {
    let f = fixture(0).await;
    assert_eq!(request(&f, "GET", "/health", None, false).await.0, 200);
    f.mock.lock().unwrap().finish = true;
    let (s, v) = request(&f, "POST", "/v1/chat/completions", Some(body()), true).await;
    assert_eq!(s, 502);
    assert_eq!(v["error"]["code"], "invalid_structured_output");
    assert_eq!(f.mock.lock().unwrap().calls.len(), 1);
    {
        let mut m = f.mock.lock().unwrap();
        m.finish = false;
        m.bad_json = true;
    }
    assert_eq!(
        request(&f, "POST", "/v1/chat/completions", Some(body()), true)
            .await
            .0,
        502
    );
    f.mock.lock().unwrap().fail = true;
    assert_eq!(request(&f, "GET", "/health", None, false).await.0, 200);
    assert_eq!(
        request(&f, "GET", "/api/v1/recognition/readiness", None, true)
            .await
            .0,
        503
    );
    assert_eq!(
        request(&f, "POST", "/v1/chat/completions", Some(body()), true)
            .await
            .0,
        502
    );
}
#[tokio::test]
async fn raw_ocr() {
    let f = fixture(0).await;
    let mut b = body();
    b.as_object_mut().unwrap().remove("response_format");
    assert_eq!(
        request(&f, "POST", "/v1/chat/completions", Some(b), true)
            .await
            .0,
        200
    );
    assert_eq!(f.mock.lock().unwrap().calls.len(), 1);
}
#[tokio::test]
async fn authenticated_apk_download_preserves_head_and_range() {
    let f = fixture(0).await;
    std::fs::write(
        f.dir.path().join("receipt_master.apk"),
        b"synthetic-apk-content",
    )
    .unwrap();
    for method in ["GET", "HEAD"] {
        let response = f
            .app
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri("/receipt_master.apk")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), 401);
    }
    for (method, range, status, expected) in [
        ("GET", None, 200, &b"synthetic-apk-content"[..]),
        ("HEAD", None, 200, &b""[..]),
        ("GET", Some("bytes=0-8"), 206, &b"synthetic"[..]),
    ] {
        let mut req = Request::builder()
            .method(method)
            .uri("/receipt_master.apk")
            .header("authorization", format!("Bearer {}", f.token));
        if let Some(range) = range {
            req = req.header("range", range);
        }
        let r = f
            .app
            .clone()
            .oneshot(req.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status().as_u16(), status);
        assert_eq!(
            r.headers()["content-type"],
            "application/vnd.android.package-archive"
        );
        assert_eq!(r.headers()["cache-control"], "private, no-store");
        assert_eq!(
            &to_bytes(r.into_body(), usize::MAX).await.unwrap()[..],
            expected
        );
    }
    assert_eq!(request(&f, "GET", "/v1/models", None, false).await.0, 401);
    assert_eq!(request(&f, "GET", "/v1/models", None, true).await.0, 200);
    std::fs::remove_file(f.dir.path().join("receipt_master.apk")).unwrap();
    assert_eq!(
        request(&f, "GET", "/receipt_master.apk", None, true)
            .await
            .0,
        404
    );
}
#[test]
fn config_validation() {
    let text = configured_template();
    assert!(Config::parse(&text).is_ok());
    assert!(Config::parse(include_str!("../../docker/defaults/backend_api.toml")).is_err());
    assert!(Config::parse("").is_err());
    assert!(Config::parse(&text.replace("repair_attempts = 1", "repair_attempts = 9")).is_err());
    assert!(Config::parse(&format!("{text}\n[logos]\nenabled = false\n")).is_err());
    assert!(
        Config::parse(&text.replace("port = 8000", "data_dir = \"/data\"\nport = 8000")).is_err()
    );
    assert!(
        Config::parse(&format!(
            "{text}\n[pricing]\ninput_usd_per_million_tokens = \"1\"\n"
        ))
        .is_err()
    );
}

#[test]
fn inference_configuration_is_validated() {
    let text = configured_template();
    assert!(Config::parse(&text).is_ok());
    for (old, new) in [
        ("http://host.docker.internal:8080/v1", "ftp://server/v1"),
        ("max_images = 16", "max_images = 1"),
        ("image_pixel_budget = 12582912", "image_pixel_budget = 0"),
        ("receipt_output_tokens = 32768", "receipt_output_tokens = 0"),
    ] {
        assert!(Config::parse(&text.replace(old, new)).is_err());
    }
    assert!(Config::parse(&text.replace(OCR_KEY, KEY)).is_err());
    assert!(Config::parse(&text.replace(OCR_KEY, "")).is_err());
}

#[test]
fn server_requires_config_toml_inside_explicit_data_directory() {
    use std::process::Command;
    let dir = tempfile::tempdir().unwrap();
    let binary = env!("CARGO_BIN_EXE_receipt-backend-api");
    let run = || {
        Command::new(binary)
            .arg("--data-dir")
            .arg(dir.path())
            .output()
            .unwrap()
    };
    assert!(!run().status.success());
    std::fs::write(dir.path().join("config.toml"), "invalid TOML = [").unwrap();
    assert!(!run().status.success());
}

#[test]
fn schema_property_order_is_preserved_for_generation() {
    // This is part of the inference input: name before kind gives the model context
    // to classify a row and avoids reordering existing client schemas during migration.
    let schema: Value=serde_json::from_str(r#"{"properties":{"name":{"type":"string"},"kind":{"type":"string"},"amount":{"type":"string"}}}"#).unwrap();
    let round_trip: Value = serde_json::from_str(&serde_json::to_string(&schema).unwrap()).unwrap();
    assert_eq!(
        round_trip["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["name", "kind", "amount"]
    );
}

#[tokio::test]
async fn update_manifest_and_immutable_download_require_authentication() {
    let f = fixture(0).await;
    std::fs::write(
        f.dir.path().join("android-update.json"),
        r#"{"schema_version":1}"#,
    )
    .unwrap();
    assert_eq!(
        request(&f, "GET", "/android-update.json", None, true)
            .await
            .0,
        200
    );
    std::fs::create_dir(f.dir.path().join("updates")).unwrap();
    let name = format!("{}.apk", "a".repeat(64));
    for path in [
        "/android-update.json".to_owned(),
        format!("/updates/{name}"),
    ] {
        assert_eq!(request(&f, "GET", &path, None, false).await.0, 401);
    }
    std::fs::write(f.dir.path().join("updates").join(&name), b"immutable-apk").unwrap();
    let response = f
        .app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/updates/{name}"))
                .header("cookie", format!("rm_access={}", f.token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(
        &to_bytes(response.into_body(), usize::MAX).await.unwrap()[..],
        b"immutable-apk"
    );
    assert_eq!(
        request(&f, "GET", "/updates/secrets.json", None, true)
            .await
            .0,
        404
    );
    assert_eq!(request(&f, "GET", "/v1/models", None, false).await.0, 401);
}

fn domain_receipt() -> Value {
    json!({"id":uuid::Uuid::new_v4().to_string(),"store":"API TEST","branch":"","address":"","country":"US","currency":"USD","timeSource":"user_entered","rawTime":"","totalSource":"user_entered","occurredAt":1780000000000i64,"createdAt":1,"revision":0,"totalMinor":550,"posted":false,"lines":[]})
}
#[tokio::test]
async fn data_api_auth_idempotency_and_conflict() {
    let f = fixture(0).await;
    let r = domain_receipt();
    let body = json!({"request_key":"create-1","input":{"receipt":r}});
    assert_eq!(
        request(
            &f,
            "POST",
            "/api/v1/receipts/save",
            Some(body.clone()),
            false
        )
        .await
        .0,
        401
    );
    let (status, created) = request(
        &f,
        "POST",
        "/api/v1/receipts/save",
        Some(body.clone()),
        true,
    )
    .await;
    assert_eq!(status, 200, "{created}");
    assert_eq!(
        request(
            &f,
            "POST",
            "/api/v1/receipts/save",
            Some(body.clone()),
            true
        )
        .await
        .1,
        created
    );
    let mut stale = body.clone();
    stale["request_key"] = json!("stale");
    assert_eq!(
        request(&f, "POST", "/api/v1/receipts/save", Some(stale), true)
            .await
            .0,
        409
    );
    let mut wrong = body;
    wrong["input"]["receipt"]["store"] = json!("Different");
    assert_eq!(
        request(&f, "POST", "/api/v1/receipts/save", Some(wrong), true)
            .await
            .0,
        409
    );
    let list = request(
        &f,
        "POST",
        "/api/v1/receipts/list",
        Some(json!({"request_key":null,"input":{"trash":false}})),
        true,
    )
    .await
    .1;
    assert_eq!(list["data"]["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        request(&f, "GET", "/api/v1/media/not-present", None, false)
            .await
            .0,
        401
    );
}
#[tokio::test]
async fn persistent_job_auto_applies_without_client_polling_or_apply() {
    let f = fixture(0).await;
    let s = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
    let mut previous = domain_receipt();
    previous["store"] = json!("Costco");
    let r = s.transaction(|| s.save(previous, false)).unwrap();
    let mut image = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(30, 50)
        .write_to(&mut image, image::ImageFormat::Png)
        .unwrap();
    s.transaction(|| {
        s.upload(
            &json!({"receipt_id":r["id"],"expected_version":1}),
            image.get_ref(),
        )
    })
    .unwrap();
    s.transaction(|| {
        s.upload(
            &json!({"receipt_id":r["id"],"expected_version":2}),
            image.get_ref(),
        )
    })
    .unwrap();
    drop(s);
    let (status,started)=request(&f,"POST","/api/v1/recognition/start",Some(json!({"request_key":"job-1","input":{"receipt_id":r["id"],"expected_version":3,"zone":"America/New_York"}})),true).await;
    assert_eq!(status, 200, "{started}");
    let job_id = &started["data"]["job_id"];
    wait_for_applied(&f, job_id).await;
    {
        let mock = f.mock.lock().unwrap();
        assert_eq!(
            mock.events
                .iter()
                .filter(|event| *event == "vision")
                .count(),
            1
        );
        assert_eq!(
            mock.events
                .iter()
                .filter(|event| *event == "locate")
                .count(),
            2
        );
        assert!(mock.events.iter().any(|event| event == "logo"));
        let extraction = mock.calls.last().unwrap();
        assert!(
            !extraction["messages"][0]["content"]
                .as_str()
                .unwrap()
                .contains("MERCHANT PROFILE:")
        );
        let context = extraction["messages"][1]["content"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["text"].as_str())
            .find(|t| t.starts_with("Trusted application context"))
            .unwrap();
        assert!(context.contains("\"known_store\":null"));
    }
    let s = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
    let mut current = s.load(r["id"].as_str().unwrap()).unwrap();
    assert_eq!(current["lines"].as_array().unwrap().len(), 3);
    assert_eq!(
        s.rows(
            "SELECT image_id FROM receipt_image WHERE receipt_id=?",
            &[r["id"].clone()]
        )
        .unwrap()
        .len(),
        2
    );
    assert_eq!(
        s.rows(
            "SELECT run_id FROM recognition_run WHERE receipt_id=? AND status='succeeded'",
            &[r["id"].clone()]
        )
        .unwrap()
        .len(),
        1
    );
    current["store"] = json!("User edit after recognition");
    s.transaction(|| s.save(current, false)).unwrap();
    drop(s);
    assert_eq!(
        request(
            &f,
            "POST",
            "/api/v1/recognition/apply",
            Some(json!({"request_key":"apply-1","input":{"id":job_id}})),
            true
        )
        .await
        .0,
        200
    );
    let s = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
    assert_eq!(
        s.load(r["id"].as_str().unwrap()).unwrap()["store"],
        "User edit after recognition"
    );
}

#[tokio::test]
async fn clients_cannot_configure_ocr_or_pricing() {
    let f = fixture(0).await;
    let (status, reply) = request(
        &f,
        "POST",
        "/api/v1/config/get",
        Some(json!({"input":{}})),
        true,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        reply["data"],
        json!({"weight_unit":"kg","report_currency":"USD"})
    );
    let (status, _) = request(
        &f,
        "POST",
        "/api/v1/config/save_report_currency",
        Some(json!({"request_key":uuid::Uuid::new_v4().to_string(),"input":{"report_currency":"JPY","expected_version":reply["catalog_version"]}})),
        true,
    )
    .await;
    assert_eq!(status, 200);
    let (status, reply) = request(
        &f,
        "POST",
        "/api/v1/config/get",
        Some(json!({"input":{}})),
        true,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(reply["data"]["report_currency"], "JPY");
    let version = reply["catalog_version"].clone();
    for (component, input) in [
        (
            "config",
            json!({"expected_version":version,"input_rate_micros":0,"output_rate_micros":0}),
        ),
        ("budgets", json!({"expected_version":version,"amount":1})),
    ] {
        let (status, _) = request(
            &f,
            "POST",
            &format!("/api/v1/{component}/save"),
            Some(json!({"request_key":uuid::Uuid::new_v4().to_string(),"input":input})),
            true,
        )
        .await;
        assert_eq!(status, 404);
    }
}

#[tokio::test]
async fn trend_route_returns_read_only_calendar_series() {
    let fixture = fixture(0).await;
    let query = json!({"request_key":"reused-report-read","input":{"anchor":1780000000000i64,"zone":"UTC","period":"month","window":0,"category":null}});
    let (status, reply) = request(
        &fixture,
        "POST",
        "/api/v1/reports/trend",
        Some(query.clone()),
        true,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(reply["data"]["currency"], "USD");
    assert_eq!(reply["data"]["points"].as_array().unwrap().len(), 12);
    let store = receipt_backend_api::db::Store::open(&fixture.dir.path().join("data")).unwrap();
    let mut receipt = domain_receipt();
    receipt["lines"] = json!([{"id":uuid::Uuid::new_v4().to_string(),"kind":"product","rawName":"MILK","productNameEdit":"Milk","categoryId":receipt_backend_api::db::UNCATEGORIZED,"amountMinor":550,"quantityMicros":1000000,"quantityUnit":"ea","unitPriceScaled":550000000,"warnings":[],"evidence":[]}]);
    store.transaction(|| store.save(receipt, true)).unwrap();
    let (status, reply) = request(
        &fixture,
        "POST",
        "/api/v1/reports/trend",
        Some(query.clone()),
        true,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        reply["data"]["points"].as_array().unwrap().last().unwrap()["net"],
        550
    );
    let category = store
        .one("SELECT category_id FROM category WHERE name='奶制品'", &[])
        .unwrap()["category_id"]
        .clone();
    store
        .exec(
            "UPDATE product_name SET category_id=? WHERE name='Milk'",
            std::slice::from_ref(&category),
        )
        .unwrap();
    let (status, reply) =
        request(&fixture, "POST", "/api/v1/reports/trend", Some(query), true).await;
    assert_eq!(status, 200);
    let product = reply["data"]["series"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["key"] == "product:Milk")
        .unwrap();
    assert_eq!(
        product["category_keys"],
        json!([format!("category:{}", category.as_str().unwrap())])
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_jobs_are_queued_serially_and_receipt_queries_remain_responsive() {
    let f = fixture(0).await;
    let gate = Arc::new(tokio::sync::Notify::new());
    f.mock.lock().unwrap().first_response_gate = Some(gate.clone());
    let s = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
    let mut photo = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(30, 50)
        .write_to(&mut photo, image::ImageFormat::Png)
        .unwrap();
    let mut receipts = vec![];
    for _ in 0..2 {
        let mut input = domain_receipt();
        input["id"] = json!(uuid::Uuid::new_v4().to_string());
        let r = s.transaction(|| s.save(input, false)).unwrap();
        s.transaction(|| {
            s.upload(
                &json!({"receipt_id":r["id"],"expected_version":1}),
                photo.get_ref(),
            )
        })
        .unwrap();
        receipts.push(r["id"].clone());
    }
    drop(s);
    for (i, id) in receipts.iter().enumerate() {
        if i > 0 {
            tokio::time::timeout(JOB_COMPLETION_TIMEOUT, async {
                while f.mock.lock().unwrap().calls.is_empty() {
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
            })
            .await
            .unwrap();
        }
        let result = tokio::time::timeout(Duration::from_secs(5), request(&f,"POST","/api/v1/recognition/start",Some(json!({"request_key":format!("parallel-{i}"),"input":{"receipt_id":id,"expected_version":2,"zone":"UTC"}})),true)).await.unwrap();
        assert_eq!(result.0, 200);
    }
    assert_eq!(
        f.mock.lock().unwrap().calls.len(),
        1,
        "Only the first job may enter OCR"
    );
    let store = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
    let queued = store
        .rows(
            "SELECT status FROM recognition_job ORDER BY created_at_utc_ms",
            &[],
        )
        .unwrap();
    assert_eq!(
        queued
            .iter()
            .map(|j| j["status"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["running", "queued"]
    );
    drop(store);
    let result = tokio::time::timeout(
        Duration::from_secs(5),
        request(
            &f,
            "POST",
            "/api/v1/receipts/get",
            Some(json!({"input":{"id":receipts[0]}})),
            true,
        ),
    )
    .await
    .unwrap();
    assert_eq!(result.0, 200);
    gate.notify_one();
    tokio::time::timeout(JOB_COMPLETION_TIMEOUT, async {
        let store = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
        loop {
            let remaining = store
                .rows(
                    "SELECT job_id FROM recognition_job WHERE status IN ('queued','running')",
                    &[],
                )
                .unwrap();
            if remaining.is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("Both queued jobs must finish");
    let mock = f.mock.lock().unwrap();
    assert_eq!(
        mock.events
            .iter()
            .filter(|event| *event == "vision")
            .count(),
        2
    );
    assert_eq!(
        mock.events
            .iter()
            .filter(|event| *event == "locate")
            .count(),
        4
    );
    assert!(mock.events.iter().any(|event| event == "logo"));
}

#[tokio::test]
async fn receipt_photos_and_logo_crops_are_downloadable_but_unreferenced_media_are_not() {
    let f = fixture(0).await;
    let s = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
    let r = s.transaction(|| s.save(domain_receipt(), false)).unwrap();
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(30, 50)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let upload = s
        .transaction(|| {
            s.upload(
                &json!({"receipt_id":r["id"],"expected_version":1}),
                png.get_ref(),
            )
        })
        .unwrap();
    let img=s.one("SELECT b.*,i.image_id FROM receipt_image i JOIN media_blob b ON b.blob_id=i.current_blob_id WHERE i.image_id=?",&[upload["image_id"].clone()]).unwrap();
    s.transaction(|| s.save_logo(&img, png.get_ref(), &json!([0, 0, 1, 0.2]), "ocr_header"))
        .unwrap();
    let logo = s
        .logo_action("list", &json!({"receipt_id":r["id"]}))
        .unwrap()[0]["media_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let orphan = s
        .transaction(|| s.store_blob(png.get_ref(), false))
        .unwrap();
    for (id, auth, status) in [
        (img["blob_id"].as_str().unwrap(), true, 200),
        (logo.as_str(), true, 200),
        (orphan.as_str(), true, 404),
        (img["blob_id"].as_str().unwrap(), false, 401),
    ] {
        let mut request = Request::builder().uri(format!("/api/v1/media/{id}"));
        if auth {
            request = request.header("authorization", format!("Bearer {}", f.token));
        }
        let response = f
            .app
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let got = response.status().as_u16();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(got, status, "{id}: {}", String::from_utf8_lossy(&bytes));
        if status == 200 {
            assert_eq!(bytes.as_ref(), png.get_ref());
        }
    }
}

#[tokio::test]
async fn all_photos_reach_vision_together_and_invalid_output_fails() {
    let f = fixture(0).await;
    let mut b = body();
    let photo = b["messages"][0]["content"][0].clone();
    b["messages"][0]["content"]
        .as_array_mut()
        .unwrap()
        .push(photo);
    let (status, result) = request(&f, "POST", "/v1/chat/completions", Some(b.clone()), true).await;
    assert_eq!(status, 200, "{result}");
    assert_eq!(result["receipt_parsing"]["image_count"], 2);
    assert_eq!(
        f.mock.lock().unwrap().calls[0]["messages"][1]["content"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["type"] == "image_url")
            .count(),
        2
    );
    f.mock.lock().unwrap().bad_json = true;
    assert_eq!(
        request(&f, "POST", "/v1/chat/completions", Some(b), true)
            .await
            .0,
        502
    );
}

#[tokio::test]
async fn header_identity_precedes_logo_alias_before_single_multiphoto_extraction() {
    for mode in [
        "logo",
        "welcome",
        "restaurant",
        "mcdonalds",
        "dunkin",
        "dunkin_logo",
        "expanded_header",
    ] {
        let f = fixture(0).await;
        {
            let mut m = f.mock.lock().unwrap();
            if mode == "welcome" {
                m.welcome_text = Some("Welcome to skyFOODS".into());
                m.header_box = Some(Value::Null);
            } else if mode == "restaurant" {
                m.restaurant_text = Some("Hualian Restaurant #123".into());
                m.header_box = Some(Value::Null);
            } else if mode == "mcdonalds" {
                m.restaurant_text = Some("McDonald’s Restaurant".into());
                m.header_box = Some(Value::Null);
            } else if mode == "expanded_header" {
                m.expanded_restaurant_text = Some("McDonald's Restaurant #2300".into());
                m.header_box = Some(Value::Null);
            } else if mode == "dunkin" {
                m.welcome_text = Some("Welcome to Dunkin's".into());
                m.header_box = Some(Value::Null);
            }
        }
        let expected_store = match mode {
            "welcome" => "skyFOODS",
            "restaurant" => "Hualian",
            "mcdonalds" | "expanded_header" => "McDonald's",
            "dunkin" | "dunkin_logo" => "Dunkin Donuts",
            _ => "Costco",
        };
        let s = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
        let mut draft = domain_receipt();
        draft["store"] = json!("Hualian");
        draft["lines"] = json!([]);
        let r = s.transaction(|| s.save(draft, false)).unwrap();
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(100, 300)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let upload = s
            .transaction(|| {
                s.upload(
                    &json!({"receipt_id":r["id"],"expected_version":1}),
                    png.get_ref(),
                )
            })
            .unwrap();
        let img=s.one("SELECT b.*,i.image_id FROM receipt_image i JOIN media_blob b ON b.blob_id=i.current_blob_id WHERE i.image_id=?",&[upload["image_id"].clone()]).unwrap();
        s.transaction(|| s.save_logo(&img, png.get_ref(), &json!([0., 0., 1., 0.2]), "ocr_header"))
            .unwrap();
        let logo = s
            .logo_action("list", &json!({"receipt_id":r["id"]}))
            .unwrap()[0]["logo_id"]
            .clone();
        if mode != "expanded_header" {
            f.mock.lock().unwrap().logo_id = Some(format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(png.get_ref())
            ));
        }
        let version = s
            .one("SELECT version FROM catalog_version WHERE id=1", &[])
            .unwrap()["version"]
            .clone();
        s.transaction(|| {
            s.logo_action(
                "save",
                &json!({"id":logo,"name":if mode == "dunkin_logo" {"Dunkin’"} else {"Costco"},"expected_version":version}),
            )?;
            if mode == "logo" {
                s.classify_recognized_store("Costco", receipt_backend_api::db::GROCERY_RECEIPT_TYPE)?;
            }
            Ok(())
        })
        .unwrap();
        s.transaction(|| {
            s.upload(
                &json!({"receipt_id":r["id"],"expected_version":2}),
                png.get_ref(),
            )
        })
        .unwrap();
        drop(s);
        let (status,started)=request(&f,"POST","/api/v1/recognition/start",Some(json!({"request_key":"logo-job","input":{"receipt_id":r["id"],"expected_version":3,"zone":"America/New_York"}})),true).await;
        assert_eq!(status, 200, "{started}");
        wait_for_applied(&f, &started["data"]["job_id"]).await;
        let s = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
        let receipt = s.load(r["id"].as_str().unwrap()).unwrap();
        assert_eq!(receipt["store"], expected_store);
        if mode == "logo" {
            assert_eq!(
                receipt["receiptTypeId"],
                receipt_backend_api::db::GROCERY_RECEIPT_TYPE
            );
        }
        if matches!(
            mode,
            "restaurant" | "mcdonalds" | "dunkin" | "dunkin_logo" | "expanded_header"
        ) {
            assert_eq!(
                s.store_receipt_type(expected_store).unwrap(),
                receipt_backend_api::db::RESTAURANT_RECEIPT_TYPE
            );
            assert_eq!(
                receipt["receiptTypeId"],
                receipt_backend_api::db::RESTAURANT_RECEIPT_TYPE
            );
            assert!(
                receipt["lines"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|line| line["receiptTypeId"]
                        == receipt_backend_api::db::RESTAURANT_RECEIPT_TYPE)
            );
        }
        let m = f.mock.lock().unwrap();
        assert_eq!(m.events.first().unwrap(), "locate");
        assert_eq!(m.events.last().unwrap(), "vision");
        let prompt = m.calls.last().unwrap()["messages"][0]["content"]
            .as_str()
            .unwrap();
        if mode == "logo" {
            assert!(prompt.contains("MERCHANT PROFILE: COSTCO"));
            assert!(!prompt.contains("HUALIAN STORE-SPECIFIC"));
            assert!(m.events.iter().filter(|event| *event == "logo").count() > 1);
        } else if mode == "expanded_header" {
            let heights = m
                .events
                .iter()
                .zip(&m.calls)
                .filter(|(event, _)| *event == "locate")
                .map(|(_, call)| {
                    let url = call["messages"][1]["content"][0]["image_url"]["url"]
                        .as_str()
                        .unwrap();
                    let bytes = base64::engine::general_purpose::STANDARD
                        .decode(url.split_once(',').unwrap().1)
                        .unwrap();
                    image::load_from_memory(&bytes).unwrap().height()
                })
                .collect::<Vec<_>>();
            assert_eq!(heights, vec![90, 135]);
            assert!(m.events.iter().any(|event| event == "logo"));
            assert!(!prompt.contains("MERCHANT PROFILE: COSTCO"));
        } else if mode == "dunkin_logo" {
            assert!(m.events.iter().any(|event| event == "logo"));
            assert!(!prompt.contains("MERCHANT PROFILE: COSTCO"));
        } else {
            assert!(!m.events.iter().any(|event| event == "logo"));
            assert_eq!(m.events, vec!["locate", "vision"]);
            assert!(!prompt.contains("MERCHANT PROFILE: COSTCO"));
            match mode {
                "welcome" => assert!(prompt.contains("MERCHANT PROFILE: SKYFOODS")),
                "restaurant" => assert!(prompt.contains("HUALIAN STORE-SPECIFIC")),
                _ => assert!(!prompt.contains("HUALIAN STORE-SPECIFIC")),
            }
        }
        for call in &m.calls {
            let count = call["messages"][1]["content"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|p| p["type"] == "image_url")
                .count();
            assert!(count <= 4);
        }
    }
}

#[tokio::test]
async fn arithmetic_review_is_once_preserves_images_and_retains_unresolved_warning() {
    for failures in [0, 1, 3] {
        let f = fixture(0).await;
        f.mock.lock().unwrap().arithmetic_failures = failures;
        let (status, result) =
            request(&f, "POST", "/v1/chat/completions", Some(body()), true).await;
        assert_eq!(status, 200, "{result}");
        let data: Value =
            serde_json::from_str(result["choices"][0]["message"]["content"].as_str().unwrap())
                .unwrap();
        assert_eq!(data["lines"].as_array().unwrap().len(), 3);
        assert_eq!(
            result["receipt_parsing"]["arithmetic_mismatch"],
            failures > 1
        );
        assert_eq!(
            data["lines"][0]["review_notes"]
                .to_string()
                .contains("相差"),
            failures > 1
        );
        let m = f.mock.lock().unwrap();
        let calls = if failures == 0 { 1 } else { 2 };
        assert_eq!(m.calls.len(), calls);
        assert_eq!(result["model_runs"].as_array().unwrap().len(), calls);
        assert_eq!(result["usage"]["total_tokens"], calls * 30);
        if failures > 0 {
            assert_eq!(m.calls[0]["messages"][1], m.calls[1]["messages"][1]);
            assert!(
                m.calls[1]["messages"].as_array().unwrap().last().unwrap()["content"]
                    .as_str()
                    .unwrap()
                    .contains("Arithmetic review")
            );
            assert_eq!(data["total"], if failures > 1 { "6.50" } else { "5.50" });
        }
    }
}

#[tokio::test]
async fn logo_match_rejects_reference_changes_during_inference() {
    for change_kind in ["logo", "catalog"] {
        let f = fixture(0).await;
        let s = receipt_backend_api::db::Store::open(&f.dir.path().join("data")).unwrap();
        let r = s.transaction(|| s.save(domain_receipt(), false)).unwrap();
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(32, 64)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let uploaded = s
            .transaction(|| {
                s.upload(
                    &json!({"receipt_id":r["id"],"expected_version":1}),
                    png.get_ref(),
                )
            })
            .unwrap();
        let img=s.one("SELECT b.*,i.image_id FROM receipt_image i JOIN media_blob b ON b.blob_id=i.current_blob_id WHERE i.image_id=?",&[uploaded["image_id"].clone()]).unwrap();
        s.transaction(|| s.save_logo(&img, png.get_ref(), &json!([0, 0, 1, 0.2]), "header"))
            .unwrap();
        f.mock.lock().unwrap().logo_delay_ms = 100;
        let matching = request(
            &f,
            "POST",
            "/api/v1/logos/match",
            Some(json!({"input":{"receipt_id":r["id"]}})),
            true,
        );
        let change = async {
            for _ in 0..2000 {
                if f.mock.lock().unwrap().events.contains(&"logo".to_owned()) {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
            assert!(f.mock.lock().unwrap().events.contains(&"logo".to_owned()));
            let inputs = s.logo_match_inputs(r["id"].as_str().unwrap()).unwrap();
            if change_kind == "logo" {
                s.transaction(||s.logo_action("delete",&json!({"id":inputs["references"][0]["logo_id"],"expected_version":inputs["catalog_version"]}))).unwrap();
            } else {
                // A product or category edit advances the global version without changing images.
                s.exec(
                    "UPDATE catalog_version SET version=version+1 WHERE id=1",
                    &[],
                )
                .unwrap();
            }
        };
        let ((status, _), _) = tokio::join!(matching, change);
        assert_eq!(status, if change_kind == "logo" { 409 } else { 200 });
    }
}

#[test]
fn configurable_prompts_validate_and_route_exact_merchant_names() {
    use receipt_backend_api::prompts::Prompts;
    let auxiliary = include_str!("../../docker/defaults/prompt.toml")
        .split("[[general]]")
        .next()
        .unwrap();
    let p=Prompts::parse(&format!("{auxiliary}[[general]]\nprompt='common'\n[[general]]\nprompt='total'\n[[store]]\nname='Hualian'\nprompt='weight above'")).unwrap();
    assert_eq!(
        p.select(Some(" HUALIAN ")),
        ("common\n\ntotal\n\nweight above".into(), "Hualian".into())
    );
    assert_eq!(p.select(Some("Not Hualian")).0, "common\n\ntotal");
    assert_eq!(p.select(None).1, "general");
    for text in [
        "general=[]",
        "[[general]]\nprompt=''",
        "[[general]]\nprompt='ok'\n[[store]]\nname='A'\nprompt='one'\n[[store]]\nname='a'\nprompt='two'",
    ] {
        assert!(Prompts::parse(&format!("{auxiliary}{text}")).is_err());
    }
}

#[test]
fn default_prompts_route_hmart_to_promotion_profile() {
    let prompts = receipt_backend_api::prompts::Prompts::parse(include_str!(
        "../../docker/defaults/prompt.toml"
    ))
    .unwrap();
    let (text, profile) = prompts.select(Some("HMART"));

    assert_eq!(profile, "H MART");
    assert!(text.contains("Regular Price ..., You saved ..."));
    assert!(!prompts.select(None).0.contains("MERCHANT PROFILE: H MART"));
}

#[test]
fn production_adapter_accepts_all_32_thinking_outputs_without_changing_receipt_fields() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/backend_api/corpus/baselines/2026-09-18-ninfer-prompt-thinking");
    let report: Value =
        serde_json::from_slice(&std::fs::read(root.join("raw-report.json")).unwrap()).unwrap();
    let mut removed_count = 0;
    assert_eq!(report["cases"].as_array().unwrap().len(), 32);
    for row in report["cases"].as_array().unwrap() {
        let raw: Value = serde_json::from_slice(
            &std::fs::read(root.join(format!("{}.response.json", row["id"].as_str().unwrap())))
                .unwrap(),
        )
        .unwrap();
        let (data, removed) = receipt_backend_api::pipeline::normalize_output(&raw).unwrap();
        receipt_backend_api::pipeline::validate_receipt(
            &data,
            row["images"].as_array().unwrap().len(),
        )
        .unwrap();
        assert_eq!(data["lines"], row["prediction"]["lines"]);
        assert_eq!(data["total"], row["prediction"]["total"]);
        removed_count += removed.len();
    }
    assert_eq!(removed_count, 2);
}

#[test]
fn adapter_never_repairs_truncation_wrong_types_or_missing_required_fields() {
    let envelope = |text: &str, finish: &str| json!({"choices":[{"finish_reason":finish,"message":{"content":text}}]});
    for text in ["explanation {\"lines\":[]}", "[]", "{} {}", "{bad}"] {
        assert!(receipt_backend_api::pipeline::normalize_output(&envelope(text, "stop")).is_err());
    }
    assert!(receipt_backend_api::pipeline::normalize_output(&envelope("{}", "length")).is_err());
    let (data, _) = receipt_backend_api::pipeline::normalize_output(&envelope(
        "```json\n{\"lines\": [], \"total\": 7}\n```",
        "stop",
    ))
    .unwrap();
    assert_eq!(data["total"], 7);
    assert!(receipt_backend_api::pipeline::validate_receipt(&data, 1).is_err());
}

#[tokio::test]
async fn schema_repair_is_bounded_preserves_all_images_and_accounts_for_all_runs() {
    let f = fixture(1).await;
    f.mock.lock().unwrap().invalid_responses = 1;
    let (status, result) = request(&f, "POST", "/v1/chat/completions", Some(body()), true).await;
    assert_eq!(status, 200, "{result}");
    assert_eq!(result["model_runs"].as_array().unwrap().len(), 2);
    assert_eq!(result["usage"]["total_tokens"], 60);
    {
        let m = f.mock.lock().unwrap();
        assert_eq!(m.calls.len(), 2);
        assert_eq!(m.calls[0]["messages"][1], m.calls[1]["messages"][1]);
        assert!(
            m.calls[1]["messages"].as_array().unwrap().last().unwrap()["content"]
                .as_str()
                .unwrap()
                .contains("failed validation")
        );
    }
    f.mock.lock().unwrap().bad_json = true;
    assert_eq!(
        request(&f, "POST", "/v1/chat/completions", Some(body()), true)
            .await
            .0,
        502
    );
    assert_eq!(
        f.mock.lock().unwrap().calls.len(),
        4,
        "A second failure must not trigger unlimited retries"
    );
}

#[tokio::test]
async fn failed_receipt_inference_preserves_private_diagnostics_and_real_error() {
    use receipt_backend_api::db::{Store, text};
    use std::os::unix::fs::PermissionsExt;
    for truncated in [true, false] {
        let f = fixture(1).await;
        {
            let mut mock = f.mock.lock().unwrap();
            mock.finish = truncated;
            mock.receipt_schema_error = !truncated;
        }
        let root = f.dir.path().join("data");
        let s = Store::open(&root).unwrap();
        let receipt = s.transaction(|| s.save(domain_receipt(), false)).unwrap();
        let mut image = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(30, 50)
            .write_to(&mut image, image::ImageFormat::Png)
            .unwrap();
        s.transaction(|| {
            s.upload(
                &json!({"receipt_id":receipt["id"],"expected_version":1}),
                image.get_ref(),
            )
        })
        .unwrap();
        drop(s);
        let (status, started) = request(&f,"POST","/api/v1/recognition/start",
            Some(json!({"request_key":"audit-regression","input":{"receipt_id":receipt["id"],"expected_version":2,"zone":"America/New_York"}})),true).await;
        assert_eq!(status, 200, "{started}");
        let job_id = &started["data"]["job_id"];
        let mut failed = false;
        for _ in 0..3000 {
            let job = request(
                &f,
                "POST",
                "/api/v1/recognition/get",
                Some(json!({"input":{"id":job_id}})),
                true,
            )
            .await
            .1;
            assert!(!job.to_string().contains("private inference"));
            if job["data"]["status"] == "failed" {
                assert_eq!(job["data"]["error_code"], "invalid_structured_output");
                failed = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(failed);
        let s = Store::open(&root).unwrap();
        let run = s
            .one(
                "SELECT * FROM recognition_run WHERE receipt_id=?",
                &[receipt["id"].clone()],
            )
            .unwrap();
        assert_eq!(run["status"], "failed");
        assert_eq!(run["error_code"], "invalid_structured_output");
        let path = root.join(text(&run, "result_relative_path").unwrap());
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let audit: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(audit["receipt_id"], receipt["id"]);
        assert_eq!(audit["job_id"], *job_id);
        assert_eq!(audit["run_id"], run["run_id"]);
        assert_eq!(audit["image_count"], 1);
        assert_eq!(audit["attempts"].as_array().unwrap().len(), 2);
        for attempt in audit["attempts"].as_array().unwrap() {
            assert_eq!(attempt["output_truncated"], truncated);
            assert_eq!(attempt["usage"]["completion_tokens"], 20);
            assert_eq!(
                attempt["response"]["choices"][0]["message"]["reasoning_content"],
                "private inference"
            );
            if !truncated {
                assert!(
                    attempt["validation"]["schema_errors"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|e| e["instance_path"] == "/lines/0/amount")
                );
            }
        }
        assert!(!audit.to_string().contains(OCR_KEY));
        assert!(!audit.to_string().contains("data:image"));
        s.transaction(|| s.cleanup_media()).unwrap();
        assert!(
            path.is_file(),
            "Referenced failure evidence must survive cleanup"
        );
    }
}

#[test]
fn inference_logs_metadata_without_receipt_text_or_credentials() {
    use receipt_backend_api::{error::AppError, recognition_trace::RecognitionTrace};
    use std::io::Write;
    struct Capture(Arc<Mutex<Vec<u8>>>);
    impl Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let output = Arc::new(Mutex::new(Vec::new()));
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Capture(writer.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let mut trace = RecognitionTrace::new(
            "run-test".into(),
            Some("receipt-test".into()),
            Some("job-test".into()),
        );
        trace.configure("H MART", 1);
        let raw = json!({"choices":[{"finish_reason":"length","message":{
            "content":"private receipt contents", "reasoning_content":OCR_KEY}}],
            "usage":{"prompt_tokens":15849,"completion_tokens":16384}});
        let error = AppError::new(502, "invalid_structured_output", "Incomplete model output");
        trace.record(Some(&raw), Some(&error), 92000);
        trace.fail(&error);
    });
    let logged = String::from_utf8(output.lock().unwrap().clone()).unwrap();
    for expected in [
        "run-test",
        "receipt-test",
        "job-test",
        "H MART",
        "length",
        "16384",
        "92000",
        "invalid_structured_output",
        "Incomplete model output",
    ] {
        assert!(logged.contains(expected), "Missing {expected}: {logged}");
    }
    assert!(!logged.contains("private receipt contents"));
    assert!(!logged.contains(OCR_KEY));
}

#[tokio::test]
#[ignore = "requires the local OCR service and its private TOML configuration"]
async fn live_header_identity_on_saved_restaurant_receipts() {
    use receipt_backend_api::{logos, pipeline};
    use sha2::{Digest, Sha256};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let corpus = root.join("tests/backend_api/corpus/header_identity");
    let cases: Value =
        serde_json::from_slice(&std::fs::read(corpus.join("cases.json")).unwrap()).unwrap();
    let secret_path =
        std::env::var("RECEIPT_HEADER_API_CONFIG").expect("Set the backend API config.toml path");
    let mut config = Config::parse(&std::fs::read_to_string(secret_path).unwrap()).unwrap();
    config.general.job_workers = 1;
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy(
        root.join("docker/defaults/prompt.toml"),
        dir.path().join("prompt.toml"),
    )
    .unwrap();
    let state = State::new(config, dir.path().to_path_buf()).unwrap();
    let key = |value: &str| {
        value
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect::<String>()
    };
    let mut reports = Vec::new();
    for case in cases.as_array().unwrap() {
        let bytes = std::fs::read(corpus.join(case["photo"].as_str().unwrap())).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(&bytes)), case["sha256"]);
        let started = std::time::Instant::now();
        let response = pipeline::locate_logo(
            state.clone(),
            format!(
                "data:image/jpeg;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(bytes)
            ),
            logos::HeaderCrop::Standard,
        )
        .await;
        let elapsed_ms = started.elapsed().as_millis();
        let (response, identity) = match response {
            Ok(response) => {
                let identity = logos::header_store(&response["evidence"])
                    .map(|identity| serde_json::to_value(identity).unwrap())
                    .unwrap_or(Value::Null);
                (response, identity)
            }
            Err(error) => (
                json!({"error_code":error.code,"message":error.message}),
                Value::Null,
            ),
        };
        let passed = key(identity["name"].as_str().unwrap_or(""))
            == key(case["expected"]["name"].as_str().unwrap())
            && identity["source"] == case["expected"]["source"]
            && identity["is_restaurant"] == case["expected"]["is_restaurant"];
        println!(
            "{}: passed={passed}, elapsed_ms={elapsed_ms}, identity={identity}",
            case["receipt_id"]
        );
        reports.push(json!({"receipt_id":case["receipt_id"],"photo_sha256":case["sha256"],"expected":case["expected"],"identity":identity,"passed":passed,"elapsed_ms":elapsed_ms,"response":response}));
    }
    let output = std::path::PathBuf::from(
        std::env::var("RECEIPT_HEADER_REPORT").expect("Set a private report path"),
    );
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    receipt_backend_api::db::media::atomic_private_file(
        &output,
        &serde_json::to_vec_pretty(&reports).unwrap(),
    )
    .unwrap();
    assert!(
        reports.iter().all(|row| row["passed"] == true),
        "Read the private report for individual results"
    );
}

#[tokio::test]
async fn cold_proxy_can_delay_reading_a_large_upload_beyond_thirty_seconds() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let fixture = fixture(0).await;
    let mut config = Config::parse(&configured_template()).unwrap();
    config.general.timeout_seconds = 60;
    let state = State::new(config, fixture.dir.path().join("data")).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        // A zero TCP receive window while the shared model is loading must not
        // silently override the explicitly configured inference request timeout.
        tokio::time::sleep(std::time::Duration::from_secs(35)).await;
        let mut header = Vec::new();
        while !header.ends_with(b"\r\n\r\n") {
            header.push(socket.read_u8().await.unwrap());
        }
        let header = String::from_utf8(header).unwrap();
        let length: usize = header
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse().unwrap())
            })
            .unwrap();
        let mut body = vec![0; length];
        socket.read_exact(&mut body).await.unwrap();
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
            .await
            .unwrap();
    });
    let response = state
        .client
        .post(format!("http://{address}/v1/chat/completions"))
        .body(vec![b'x'; 16 * 1024 * 1024])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    server.await.unwrap();
}
