// =============================================================================
// Copyright (C) 2026 Sam Peterson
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
            "textDocument": { "uri": URI, "languageId": "marlin", "version": 1, "text": "let" },
        }),
    );
    assert_eq!(highlighting(&client)["data"], json!([0, 0, 3, 0, 0]));

    change(&client, "\nlet i32");
    let highlighted = json!([1, 0, 3, 0, 0, 0, 4, 3, 1, 0]);
    assert_eq!(highlighting(&client)["data"], highlighted);

    // an invalid token keeps the last highlighting, and the server keeps running
    change(&client, "\nlet \"");
    assert_eq!(highlighting(&client)["data"], highlighted);

    let response = request(&client, "textDocument/hover", json!({}));
    assert_eq!(response["error"]["code"], -32601);

    notify(
        &client,
        "textDocument/didClose",
        json!({ "textDocument": { "uri": URI } }),
    );
    assert_eq!(highlighting(&client), Value::Null);

    request(&client, "shutdown", Value::Null);
    notify(&client, "exit", Value::Null);
    server.join().unwrap();
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
