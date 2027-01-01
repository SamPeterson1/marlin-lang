// =============================================================================
// Copyright (C) 2027 Sam Peterson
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

use std::collections::BTreeSet;
use std::collections::HashMap;
use std::error::Error;

use lsp_server::Connection;
use lsp_server::ErrorCode;
use lsp_server::Message;
use lsp_server::Notification;
use lsp_server::Request;
use lsp_server::Response;
use lsp_types::DidChangeTextDocumentParams;
use lsp_types::DidCloseTextDocumentParams;
use lsp_types::DidOpenTextDocumentParams;
use lsp_types::PublishDiagnosticsParams;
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
use lsp_types::notification::PublishDiagnostics;
use lsp_types::request::Request as _;
use lsp_types::request::SemanticTokensFullRequest;
use marlin_frontend::ast::Program;
use marlin_frontend::compiler::CompilerContext;
use marlin_frontend::hir::HirResolver;

use crate::arg_uses::arg_uses;
use crate::diagnostics;
use crate::semantic_tokens;
use crate::struct_names::struct_names;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// The state of the language server.
struct Server {
    /// The highlighting of each open document.
    documents: HashMap<Uri, Vec<SemanticToken>>,
    /// Stores the types of every document. It is only made once, as its memory is never freed.
    ctx: CompilerContext<'static>,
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

    let mut server = Server { documents: HashMap::new(), ctx: CompilerContext::leak() };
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
            Message::Notification(notification) => {
                if let Some(diagnostics) = server.handle_notification(notification)? {
                    connection
                        .sender
                        .send(diagnostics.into())?;
                }
            }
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
                    token_types: semantic_tokens::legend(),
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
    /// The document's new diagnostics to send to the editor, if it changed, or `Err` if the
    /// notification's parameters are invalid.
    fn handle_notification(
        &mut self,
        notification: Notification,
    ) -> Result<Option<Notification>, serde_json::Error> {
        Ok(match notification.method.as_str() {
            DidOpenTextDocument::METHOD => {
                let params: DidOpenTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                let document = params.text_document;
                Some(self.update(document.uri, document.version, &document.text))
            }
            DidChangeTextDocument::METHOD => {
                let params: DidChangeTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                let document = params.text_document;
                // each change is the whole document, so only the last one matters
                params
                    .content_changes
                    .last()
                    .map(|change| self.update(document.uri, document.version, &change.text))
            }
            DidCloseTextDocument::METHOD => {
                let params: DidCloseTextDocumentParams =
                    serde_json::from_value(notification.params)?;
                let uri = params.text_document.uri;
                self.documents.remove(&uri);
                // the editor keeps showing the diagnostics until they are replaced
                Some(publish(PublishDiagnosticsParams::new(uri, vec![], None)))
            }
            _ => None,
        })
    }

    /// Highlights a document again, and finds the errors in it.
    ///
    /// # Arguments
    /// - `uri`: the document.
    /// - `version`: the version of its new contents.
    /// - `source`: its new contents.
    ///
    /// # Returns
    /// The document's diagnostics, to send to the editor.
    fn update(&mut self, uri: Uri, version: i32, source: &str) -> Notification {
        let (program, mut diagnostics) = Program::parse(source);
        let struct_names = struct_names(&program);
        let arg_uses = match HirResolver::resolve(program, self.ctx) {
            Ok(hir) => arg_uses(&hir),
            // there is no HIR to find them in
            Err(errors) => {
                diagnostics.extend(errors);
                BTreeSet::new()
            }
        };

        self.documents.insert(
            uri.clone(),
            semantic_tokens::highlight(source, &arg_uses, &struct_names),
        );
        let diagnostics = diagnostics
            .into_iter()
            .map(diagnostics::to_lsp)
            .collect();
        publish(PublishDiagnosticsParams::new(
            uri,
            diagnostics,
            Some(version),
        ))
    }
}

/// Makes the notification that replaces the diagnostics of a document.
///
/// # Arguments
/// - `params`: the document and its diagnostics.
fn publish(params: PublishDiagnosticsParams) -> Notification {
    Notification::new(PublishDiagnostics::METHOD.to_string(), params)
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_server.rs"]
mod test;
