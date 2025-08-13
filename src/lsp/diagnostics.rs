use serde::{Deserialize, Serialize};

use crate::{lsp::textdocument::Range, rpc::NotificationMessage};

#[derive(Serialize, Deserialize, Debug)]
pub struct PublishDiagnosticsNotification {
    #[serde(flatten)]
    pub base: NotificationMessage,

    pub params: PublishDiagnosticsNotificationParams,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PublishDiagnosticsNotificationParams {
    pub uri: String,
    pub diagnostics: Vec<Diagnostic>,
}

impl PublishDiagnosticsNotification {
    pub fn new(uri: &str, diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            base: NotificationMessage {
                jsonrpc: "2.0".to_string(),
                method: "textDocument/publishDiagnostics".to_string(),
            },
            params: PublishDiagnosticsNotificationParams {
                uri: uri.to_string(),
                diagnostics,
            },
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Diagnostic {
    pub range: Range,
    pub message: String,
    pub severity: DiagnosticSeverity,
}

#[repr(u8)]
#[derive(Serialize, Deserialize, Debug)]
pub enum DiagnosticSeverity {
    /**
     * Reports an error.
     */
    Error = 1,
    /**
     * Reports a warning.
     */
    Warning = 2,
    /**
     * Reports an information.
     */
    Information = 3,
    /**
     * Reports a hint.
     */
    Hint = 4,
}

pub fn get_diagnostics(text: &str) -> Vec<Diagnostic> {
    text.lines()
        .enumerate()
        .map(|(line_no, line)| {
            let mut diagnostics = vec![];

            if let Some(idx) = line.find("VS Code") {
                diagnostics.push(Diagnostic {
                    range: Range::line(line_no as u32, idx as u32, (idx + "VS Code".len()) as u32),
                    message: "Please make sure we use good language in this video".to_string(),
                    severity: DiagnosticSeverity::Error,
                });
            }

            if let Some(idx) = line.find("Neovim") {
                diagnostics.push(Diagnostic {
                    range: Range::line(line_no as u32, idx as u32, (idx + "Neovim".len()) as u32),
                    message: "Great choice :)".to_string(),
                    severity: DiagnosticSeverity::Warning,
                });
            }

            diagnostics
        })
        .flatten()
        .collect()
}
