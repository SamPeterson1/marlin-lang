// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Handles the editor's messages.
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

use std::collections::HashMap;
use std::error::Error;
use std::panic;

use lsp_server::Connection;
use lsp_server::ErrorCode;
use lsp_server::Message;
use lsp_server::Notification;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::DidChangeTextDocumentParams;
use lsp_types::DidCloseTextDocumentParams;
use lsp_types::DidOpenTextDocumentParams;
use lsp_types::SemanticToken;
use lsp_types::SemanticTokens;
use lsp_types::SemanticTokensFullOptions;
use lsp_types::SemanticTokensLegend;
use lsp_types::SemanticTokensOptions;
use lsp_types::SemanticTokensParams;
use lsp_types::ServerCapabilities;
use lsp_types::TextDocumentSyncCapability;
use lsp_types::TextDocumentSyncKind;
use lsp_types::Uri;
use lsp_types::notification::DidChangeTextDocument;
use lsp_types::notification::DidCloseTextDocument;
use lsp_types::notification::DidOpenTextDocument;
use lsp_types::notification::Notification as _;
use lsp_types::request::Request as _;
use lsp_types::request::SemanticTokensFullRequest;

use crate::semantic_tokens;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// The state of the language server.
#[derive(Default)]
struct Server {
    /// The highlighting of each open document.
    documents: HashMap<Uri, Vec<SemanticToken>>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// Runs the language server until the editor shuts it down.
///
/// # Arguments
/// - `connection`: the connection to the editor.
///
/// # Returns
/// `Err` if the editor breaks the protocol.
pub fn run(connection: Connection) -> Result<(), Box<dyn Error + Send + Sync>> {
    connection.initialize(serde_json::to_value(capabilities())?)?;

    let mut server = Server::default();
    for message in &connection.receiver {
        match message {
            Message::Request(request) => {
                if connection.handle_shutdown(&request)? {
                    break;
                }
                let response = server.handle_request(request)?;
                connection
                    .sender
                    .send(response.into())?;
            }
            Message::Notification(notification) => server.handle_notification(notification)?,
            Message::Response(_) => {}
        }
    }
    Ok(())
}

/// Lists what the server can do, for the editor.
fn capabilities() -> ServerCapabilities {
    ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
        semantic_tokens_provider: Some(
            SemanticTokensOptions {
                legend: SemanticTokensLegend {
                    token_types: semantic_tokens::LEGEND.to_vec(),
                    token_modifiers: vec![],
                },
                full: Some(SemanticTokensFullOptions::Bool(true)),
                ..Default::default()
            }
            .into(),
        ),
        ..Default::default()
    }
}

impl Server {
    /// Answers a request.
    ///
    /// # Arguments
    /// - `request`: the request.
    ///
    /// # Returns
    /// The response, or `Err` if the request's parameters are invalid.
    fn handle_request(&self, request: Request) -> Result<Response, serde_json::Error> {
        if request.method != SemanticTokensFullRequest::METHOD {
            let message = format!("unsupported request {}", request.method);
            return Ok(Response::new_err(
                request.id,
                ErrorCode::MethodNotFound as i32,
                message,
            ));
        }
        let params: SemanticTokensParams = serde_json::from_value(request.params)?;
        let tokens = self
            .documents
            .get(&params.text_document.uri)
            .map(|data| SemanticTokens { result_id: None, data: data.clone() });
        Ok(Response::new_ok(request.id, tokens))
    }

    /// Keeps track of the open documents. Other notifications are ignored.
    ///
    /// # Arguments
    /// - `notification`: the notification.
    ///
    /// # Returns
    /// `Err` if the notification's parameters are invalid.
    fn handle_notification(&mut self, notification: Notification) -> Result<(), serde_json::Error> {
        match notification.method.as_str() {
            DidOpenTextDocument::METHOD => {
                let params: DidOpenTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                self.update(params.text_document.uri, &params.text_document.text);
            }
            DidChangeTextDocument::METHOD => {
                let params: DidChangeTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                // each change is the whole document, so only the last one matters
                if let Some(change) = params.content_changes.last() {
                    self.update(params.text_document.uri, &change.text);
                }
            }
            DidCloseTextDocument::METHOD => {
                let params: DidCloseTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                self.documents
                    .remove(&params.text_document.uri);
            }
            _ => {}
        }
        Ok(())
    }

    /// Highlights a document again. If it has an invalid token, it keeps its last highlighting.
    ///
    /// # Arguments
    /// - `uri`: the document.
    /// - `source`: its new contents.
    fn update(&mut self, uri: Uri, source: &str) {
        // the front end panics on errors in the source
        if let Ok(tokens) = panic::catch_unwind(|| semantic_tokens::highlight(source)) {
            self.documents.insert(uri, tokens);
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_server.rs"]
mod test;
