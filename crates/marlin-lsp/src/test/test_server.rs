// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the language server, over an in-memory connection.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

use std::thread;

use lsp_server::Connection;
use lsp_server::Message;
use lsp_server::Notification;
use lsp_server::Request;
use serde_json::Value;
use serde_json::json;

use crate::server;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

const URI: &str = "file:///test.mar";

/// Sends a notification to the server.
///
/// # Arguments
/// - `client`: the editor's end of the connection.
/// - `method`: the notification's method.
/// - `params`: its parameters.
fn notify(client: &Connection, method: &str, params: Value) {
    let notification = Notification::new(method.to_string(), params);
    client
        .sender
        .send(notification.into())
        .unwrap();
}

/// Sends a request to the server, and waits for the response.
///
/// # Arguments
/// - `client`: the editor's end of the connection.
/// - `method`: the request's method.
/// - `params`: its parameters.
///
/// # Returns
/// The response, as JSON.
fn request(client: &Connection, method: &str, params: Value) -> Value {
    let request = Request::new(1.into(), method.to_string(), params);
    client
        .sender
        .send(request.into())
        .unwrap();
    match client.receiver.recv().unwrap() {
        Message::Response(response) => serde_json::to_value(response).unwrap(),
        message => panic!("expected a response, got {message:?}"),
    }
}

/// Requests the highlighting of the test document.
///
/// # Arguments
/// - `client`: the editor's end of the connection.
///
/// # Returns
/// The result, as JSON.
fn highlighting(client: &Connection) -> Value {
    let params = json!({ "textDocument": { "uri": URI } });
    request(client, "textDocument/semanticTokens/full", params)["result"].clone()
}

/// Waits for the server to send the diagnostics of the test document.
///
/// # Arguments
/// - `client`: the editor's end of the connection.
///
/// # Returns
/// The diagnostics, as JSON.
fn diagnostics(client: &Connection) -> Value {
    match client.receiver.recv().unwrap() {
        Message::Notification(notification) => {
            assert_eq!(notification.method, "textDocument/publishDiagnostics");
            assert_eq!(notification.params["uri"], URI);
            notification.params["diagnostics"].clone()
        }
        message => panic!("expected diagnostics, got {message:?}"),
    }
}

/// Changes the contents of the test document.
///
/// # Arguments
/// - `client`: the editor's end of the connection.
/// - `text`: the new contents.
fn change(client: &Connection, text: &str) {
    notify(
        client,
        "textDocument/didChange",
        json!({
            "textDocument": { "uri": URI, "version": 2 },
            "contentChanges": [{ "text": text }],
        }),
    );
}

#[test]
fn test_session() {
    let (server, client) = Connection::memory();
    let server = thread::spawn(|| server::run(server).unwrap());

    let response = request(&client, "initialize", json!({ "capabilities": {} }));
    let capabilities = &response["result"]["capabilities"];
    assert_eq!(capabilities["semanticTokensProvider"]["full"], true);
    notify(&client, "initialized", json!({}));

    notify(
        &client,
        "textDocument/didOpen",
        json!({
            "textDocument": { "uri": URI, "languageId": "marlin", "version": 1, "text": "fn" },
        }),
    );
    assert_eq!(
        diagnostics(&client)
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(highlighting(&client)["data"], json!([0, 0, 2, 0, 0]));

    change(&client, "\nfn f() -> void {}");
    assert_eq!(diagnostics(&client), json!([]));
    assert_eq!(
        highlighting(&client)["data"],
        json!([1, 0, 2, 0, 0, 0, 3, 1, 4, 0, 0, 4, 2, 7, 0, 0, 3, 4, 1, 0])
    );

    // type errors are shown along with syntax errors
    change(&client, "fn f() -> void { v; let = 1i64; }");
    let errors = diagnostics(&client);
    let mut starts: Vec<_> = errors
        .as_array()
        .unwrap()
        .iter()
        .map(|error| error["range"]["start"]["character"].as_u64())
        .collect();
    starts.sort();
    assert_eq!(starts, [Some(17), Some(24)]);

    // an invalid token is an error, and the rest is still highlighted
    change(&client, "\nfn f() -> void {} ?");
    assert_eq!(
        diagnostics(&client),
        json!([{
            "range": {
                "start": { "line": 1, "character": 18 },
                "end": { "line": 1, "character": 19 },
            },
            "severity": 1,
            "source": "marlin",
            "message": "invalid token",
        }])
    );
    assert_eq!(
        highlighting(&client)["data"],
        json!([1, 0, 2, 0, 0, 0, 3, 1, 4, 0, 0, 4, 2, 7, 0, 0, 3, 4, 1, 0])
    );

    let response = request(&client, "textDocument/hover", json!({}));
    assert_eq!(response["error"]["code"], -32601);

    notify(
        &client,
        "textDocument/didClose",
        json!({ "textDocument": { "uri": URI } }),
    );
    assert_eq!(diagnostics(&client), json!([]));
    assert_eq!(highlighting(&client), Value::Null);

    request(&client, "shutdown", Value::Null);
    notify(&client, "exit", Value::Null);
    server.join().unwrap();
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
