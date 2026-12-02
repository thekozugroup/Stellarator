mod common;

use axum::http::StatusCode;
use common::*;
use serde_json::json;

#[tokio::test]
async fn health_and_settings_round_trip() {
    let env = env().await;
    let (status, health) = env.get("/api/health").await;
    assert_eq!((status, health["ok"].clone()), (StatusCode::OK, json!(true)));

    let (status, s) = env.get("/api/settings").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(s["mode"], "native");
    assert_eq!(s["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(s["data_dir"], env.ctx.config.data_dir.display().to_string());
    if !s["hf_token_from_env"].as_bool().unwrap() {
        assert_eq!(s["hf_token_set"], false);
        assert_eq!(s["hf_token_hint"], json!(null));

        // Set (trimmed), keep with an empty body, remove with "".
        let (_, s) = env.put("/api/settings", json!({"hf_token": "  hf_abcdefghijklmnop  "})).await;
        assert_eq!((s["hf_token_set"].clone(), s["hf_token_hint"].clone()), (json!(true), json!("…mnop")));
        let (_, s) = env.put("/api/settings", json!({})).await;
        assert_eq!(s["hf_token_set"], true);
        let (_, s) = env.put("/api/settings", json!({"hf_token": null})).await;
        assert_eq!(s["hf_token_set"], true);
        let (_, s) = env.put("/api/settings", json!({"hf_token": "short"})).await;
        assert_eq!(s["hf_token_hint"], "…");
        let (_, s) = env.put("/api/settings", json!({"hf_token": ""})).await;
        assert_eq!((s["hf_token_set"].clone(), s["hf_token_hint"].clone()), (json!(false), json!(null)));
        let (_, s) = env.put("/api/settings", json!({"hf_token": "   "})).await;
        assert_eq!(s["hf_token_set"], false);
        assert_eq!(env.count("SELECT COUNT(*) FROM settings").await, 0);
    }
}

#[tokio::test]
async fn settings_say_whether_runs_can_use_the_shell() {
    let env = env().await;
    let (status, s) = env.get("/api/settings").await;
    assert_eq!(status, StatusCode::OK);
    let support = stellarator_shell::support();
    let shell = &s["shell"];
    // The sandbox this computer has, as crates/shell found it, and the server's own switch.
    assert_eq!(shell["available"], support.available);
    assert_eq!((shell["allowed"].clone(), shell["network_allowed"].clone()), (json!(false), json!(false)));
    assert_eq!(shell["reason"], json!(support.reason));
    assert_eq!(shell["notes"], json!(support.notes));
    let mechanism = shell["mechanism"].as_str().unwrap();
    assert!(["landlock", "seatbelt", "none"].contains(&mechanism), "{mechanism}");
    assert_eq!(mechanism == "none", !support.available || matches!(support.mechanism, stellarator_shell::Mechanism::None));
    if !support.available {
        assert!(shell["reason"].as_str().is_some_and(|r| !r.is_empty()), "{shell}");
    }
    // The report of `stellarator-server shell-check` agrees.
    let (report, ok) = stellarator_server::shellcheck::report(false, false).await;
    assert_eq!(ok, support.available, "{report}");
    assert!(report.starts_with("Stellarator shell check\n\nCommands can run here: "), "{report}");
    assert!(report.contains("Runs may use the shell (STELLARATOR_ALLOW_SHELL=1 in server mode): no, the operator has not allowed it"), "{report}");
    assert!(report.contains("Runs may give commands the network (STELLARATOR_ALLOW_SHELL_NETWORK=1 as well): no, the operator has not allowed it"), "{report}");
    let (report, _) = stellarator_server::shellcheck::report(true, true).await;
    assert!(report.contains("Runs may give commands the network (STELLARATOR_ALLOW_SHELL_NETWORK=1 as well): yes; such a command also reaches this machine's own services"), "{report}");
    if ok {
        assert!(report.contains("A command in a workspace: ran (") && report.contains("A write outside the workspace: refused"), "{report}");
        assert!(report.ends_with("Result: the sandbox works here.\n"), "{report}");
    } else {
        assert!(report.contains("Reason: ") && report.ends_with("Runs in the repl format need the shell turned off.\n"), "{report}");
    }
}

#[test]
fn a_sandbox_that_failed_its_self_test_is_reported_as_none() {
    use stellarator_shell::{Mechanism, Support};
    // Landlock is there, but a command did not run through it (docs/docker.md, `--read-only`).
    let failed = Support {
        available: false,
        mechanism: Mechanism::Landlock { abi: 6 },
        reason: Some("the sandbox did not pass its self-test".into()),
        enforces: Default::default(),
        notes: Vec::new(),
    };
    let out = stellarator_server::shellcheck::support_out(&failed, true, true);
    assert_eq!((out.available, out.mechanism.as_str()), (false, "none"));
    assert_eq!(out.reason.as_deref(), Some("the sandbox did not pass its self-test"));
    let working = Support { available: true, reason: None, ..failed };
    let out = stellarator_server::shellcheck::support_out(&working, true, false);
    assert_eq!((out.available, out.mechanism.as_str(), out.allowed, out.network_allowed), (true, "landlock", true, false));
    // The network switch means nothing without the shell's.
    assert!(!stellarator_server::shellcheck::support_out(&working, false, true).network_allowed);
}

#[tokio::test]
async fn the_desktop_app_allows_the_shell_and_a_server_needs_the_operator() {
    use stellarator_core::config::Mode;
    // The switch is read when the config is made; a test must not depend on the environment.
    let dir = tempfile::tempdir().unwrap();
    let desktop = stellarator_core::Config::new(dir.path().to_path_buf(), Mode::Desktop);
    assert!(desktop.allow_shell && desktop.allow_stdio_mcp && desktop.allow_shell_network);
    if std::env::var("STELLARATOR_ALLOW_SHELL").is_err() {
        for mode in [Mode::Native, Mode::Docker] {
            let config = stellarator_core::Config::new(dir.path().to_path_buf(), mode);
            assert!(!config.allow_shell && !config.allow_shell_network);
        }
    }
    if std::env::var("STELLARATOR_ALLOW_SHELL_NETWORK").is_err() {
        // STELLARATOR_ALLOW_SHELL=1 alone does not give commands the network.
        assert!(!stellarator_core::Config::new(dir.path().to_path_buf(), Mode::Native).allow_shell_network);
    }
}

#[tokio::test]
async fn mode_follows_the_config() {
    use std::sync::Arc;
    use stellarator_core::config::Mode;
    use stellarator_core::probes::Idle;
    use stellarator_server::{AppState, Parts};

    for (mode, name) in [(Mode::Docker, "docker"), (Mode::Desktop, "desktop"), (Mode::Native, "native")] {
        let dir = tempfile::tempdir().unwrap();
        let db = stellarator_core::db::connect_memory().await.unwrap();
        let ctx = stellarator_core::Ctx {
            db,
            config: Arc::new(stellarator_core::Config::new(dir.path().to_path_buf(), mode)),
            http: reqwest::Client::new(),
        };
        let parts = Parts { state: AppState { ctx, runs: Arc::new(Idle), imports: Arc::new(Idle) }, extra: vec![], lifecycle: vec![] };
        let env = Env { ctx: parts.state.ctx.clone(), app: stellarator_server::app(&parts), dir };
        assert_eq!(env.get("/api/settings").await.1["mode"], name);
        let presets = env.get("/api/endpoint-presets").await.1;
        let host = if mode == Mode::Docker { "host.docker.internal" } else { "localhost" };
        assert_eq!(presets[1]["base_url"], format!("http://{host}:1234/v1"));
    }
}
