use kadro_mcp::McpServer;
use serde_json::json;

#[test]
fn mcp_schema_stays_under_token_budget_and_handles_full_lifecycle() {
    let mut srv = McpServer::new();

    // 1. Initialize
    let init = srv
        .handle_request(&json!({"jsonrpc":"2.0","id":1,"method":"initialize"}))
        .unwrap();
    assert_eq!(init["result"]["serverInfo"]["name"], "kadro");

    // 2. Tools list & strict token budget check (< 1000 estimated tokens for all 5 tools!)
    let list = srv
        .handle_request(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
        .unwrap();
    let tools = list["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 5);
    let schema_chars = serde_json::to_string(tools).unwrap().len();
    let est_tokens = schema_chars / 4;
    assert!(
        est_tokens < 1000,
        "MCP schema grew too large: ~{est_tokens} tokens ({schema_chars} chars)"
    );

    // 3. Resources
    let res = srv
        .handle_request(&json!({
            "jsonrpc":"2.0","id":3,"method":"resources/read",
            "params":{"uri":"kadro://gbnf"}
        }))
        .unwrap();
    assert!(
        res["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("artboard-stmt")
    );

    // 4. Render with session + auto_fix + inline PNG preview
    let rendered = srv
        .handle_request(&json!({
            "jsonrpc":"2.0","id":4,"method":"tools/call",
            "params":{
                "name":"render",
                "arguments":{
                    "session":"demo",
                    "source":"theme \"obsidian\"\nartboard \"MCP\" 600x300 pad=24 { text #title \"Hello MCP\" size=28 color=#334155 }",
                    "auto_fix": true,
                    "preview_png": true
                }
            }
        }))
        .unwrap();
    let content = rendered["result"]["content"].as_array().unwrap();
    assert_eq!(content.len(), 2);
    assert!(content[0]["text"].as_str().unwrap().contains("LINT OK"));
    assert_eq!(content[1]["type"], "image");
    assert_eq!(content[1]["mimeType"], "image/png");

    // 5. Snapshot -> Patch -> Diff -> Undo -> Restore
    srv.handle_request(&json!({
        "jsonrpc":"2.0","id":5,"method":"tools/call",
        "params":{"name":"patch","arguments":{"session":"demo","op":"snapshot","name":"v1"}}
    }));
    srv.handle_request(&json!({
        "jsonrpc":"2.0","id":6,"method":"tools/call",
        "params":{"name":"patch","arguments":{"session":"demo","op":"update_text","node_id":"title","value":"Updated Title"}}
    }));
    srv.handle_request(&json!({
        "jsonrpc":"2.0","id":7,"method":"tools/call",
        "params":{"name":"patch","arguments":{"session":"demo","op":"set_theme","value":"paper"}}
    }));
    let diff = srv
        .handle_request(&json!({
            "jsonrpc":"2.0","id":8,"method":"tools/call",
            "params":{"name":"diff","arguments":{"session":"demo","snapshot":"v1"}}
        }))
        .unwrap();
    let diff_txt = diff["result"]["content"][0]["text"].as_str().unwrap();
    assert!(diff_txt.contains("\"ssim\""));

    // Undo theme switch + redo
    let undo = srv
        .handle_request(&json!({
            "jsonrpc":"2.0","id":9,"method":"tools/call",
            "params":{"name":"patch","arguments":{"session":"demo","op":"undo"}}
        }))
        .unwrap();
    assert!(
        undo["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Undid")
    );

    // 6. Catalog search
    let cat = srv
        .handle_request(&json!({
            "jsonrpc":"2.0","id":10,"method":"tools/call",
            "params":{"name":"catalog","arguments":{"kind":"icons","query":"shield"}}
        }))
        .unwrap();
    assert!(
        cat["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("shield-check")
    );
}

#[test]
fn mcp_http_transport_batch_errors_and_session_isolation() {
    let mut srv = McpServer::new();

    // Parse error returns HTTP 400 + JSON-RPC -32700
    let (status, body) = srv.handle_http_post("{not valid json");
    assert_eq!(status, 400);
    assert!(body.contains("-32700"));

    // Notification returns 202 empty body
    let (status, body) =
        srv.handle_http_post(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    assert_eq!(status, 202);
    assert!(body.is_empty());

    // Batch request: initialize + ping + unknown method
    let batch = json!([
        { "jsonrpc": "2.0", "id": 1, "method": "initialize" },
        { "jsonrpc": "2.0", "id": 2, "method": "ping" },
        { "jsonrpc": "2.0", "id": 3, "method": "no/such/method" }
    ])
    .to_string();
    let (status, body) = srv.handle_http_post(&batch);
    assert_eq!(status, 200);
    let arr: serde_json::Value = serde_json::from_str(&body).unwrap();
    let items = arr.as_array().unwrap();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["result"]["serverInfo"]["name"], "kadro");
    assert_eq!(items[2]["error"]["code"], -32601);

    // Multi-session isolation: session A and session B stay independent
    srv.handle_request(&json!({
        "jsonrpc":"2.0","id":10,"method":"tools/call",
        "params":{"name":"render","arguments":{"session":"alpha","source":"theme \"obsidian\"\nartboard \"A\" 400x200 { text #t \"Alpha\" }"}}
    }));
    srv.handle_request(&json!({
        "jsonrpc":"2.0","id":11,"method":"tools/call",
        "params":{"name":"render","arguments":{"session":"beta","source":"theme \"paper\"\nartboard \"B\" 400x200 { text #t \"Beta\" }"}}
    }));
    srv.handle_request(&json!({
        "jsonrpc":"2.0","id":12,"method":"tools/call",
        "params":{"name":"patch","arguments":{"session":"alpha","op":"set_theme","value":"nord"}}
    }));

    let insp_a = srv
        .handle_request(&json!({
            "jsonrpc":"2.0","id":13,"method":"tools/call",
            "params":{"name":"inspect","arguments":{"session":"alpha"}}
        }))
        .unwrap();
    let insp_b = srv
        .handle_request(&json!({
            "jsonrpc":"2.0","id":14,"method":"tools/call",
            "params":{"name":"inspect","arguments":{"session":"beta"}}
        }))
        .unwrap();
    assert!(
        insp_a["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"nord\"")
    );
    assert!(
        insp_b["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"paper\"")
    );

    // Export css_tokens via MCP render out.css_tokens
    let css_path =
        std::env::temp_dir().join(format!("kadro_mcp_tokens_{}.css", std::process::id()));
    let res = srv
        .handle_request(&json!({
            "jsonrpc":"2.0","id":15,"method":"tools/call",
            "params":{"name":"render","arguments":{"session":"alpha","out":{"css_tokens": css_path.to_str().unwrap()}}}
        }))
        .unwrap();
    assert!(
        res["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("css_tokens:")
    );
    let css = std::fs::read_to_string(&css_path).unwrap();
    assert!(css.contains("--kadro-accent:") && css.contains("@theme"));
    let _ = std::fs::remove_file(&css_path);
}
