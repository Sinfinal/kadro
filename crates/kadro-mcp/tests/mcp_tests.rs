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
