// Starts marlin-lsp and connects VS Code to it.

const path = require("path");
const vscode = require("vscode");
const { LanguageClient } = require("vscode-languageclient/node");

let client;

function activate(context) {
  const command =
    vscode.workspace.getConfiguration("marlin").get("serverPath") ||
    path.join(context.extensionPath, "../../target/debug/marlin-lsp");

  client = new LanguageClient(
    "marlin",
    "Marlin",
    { command },
    { documentSelector: [{ language: "marlin" }] },
  );
  return client.start();
}

function deactivate() {
  return client?.stop();
}

module.exports = { activate, deactivate };
