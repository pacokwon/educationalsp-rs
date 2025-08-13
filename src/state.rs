use std::collections::HashMap;

use crate::lsp::{
    code_action::{CodeAction, CodeActionResponse, TextEdit, WorkspaceEdit},
    completion::{CompletionItem, CompletionResponse},
    definition::DefinitionResponse,
    diagnostics::{PublishDiagnosticsNotification, get_diagnostics},
    hover::HoverResponse,
    textdocument::{Position, Range},
};

pub struct State {
    pub documents: HashMap<String, String>,
}

impl State {
    pub fn new() -> Self {
        State {
            documents: HashMap::new(),
        }
    }

    pub fn open(&mut self, uri: String, text: String) -> PublishDiagnosticsNotification {
        let diagnostics = PublishDiagnosticsNotification::new(&uri, get_diagnostics(&text));

        self.documents.insert(uri, text);

        diagnostics
    }

    pub fn update(&mut self, uri: String, text: String) -> PublishDiagnosticsNotification {
        let diagnostics = PublishDiagnosticsNotification::new(&uri, get_diagnostics(&text));

        self.documents.insert(uri, text);

        diagnostics
    }

    pub fn hover(&mut self, id: i32, uri: &str) -> HoverResponse {
        let text = self.documents.get(uri).unwrap();
        HoverResponse::new(id, format!("File {}, Characters: {}", uri, text.len()))
    }

    pub fn goto_definition(&mut self, id: i32, uri: &str, pos: Position) -> DefinitionResponse {
        let range = Range::line(if pos.line == 0 { 0 } else { pos.line - 1 }, 0, 0);
        DefinitionResponse::new(id, uri, range)
    }

    pub fn completion(&mut self, id: i32) -> CompletionResponse {
        let items = vec![CompletionItem {
            label: String::from("Neovim (BTW)"),
            detail: String::from("Very cool editor"),
            documentation: String::from(
                "Fun to watch in videos. Don't forget to like & subscribe to streamers using it :)",
            ),
        }];
        CompletionResponse::new(id, items)
    }

    pub fn code_action(&mut self, id: i32, uri: &str) -> CodeActionResponse {
        let text = self.documents.get(uri).unwrap().as_str();

        // for line in text.lines() {}
        let actions = text
            .lines()
            .enumerate()
            .map(|(line_no, line)| {
                let mut actions = vec![];

                if let Some(idx) = line.find("VS Code") {
                    let mut replace = HashMap::new();
                    replace.insert(
                        uri.to_string(),
                        vec![TextEdit {
                            range: Range::line(
                                line_no as u32,
                                idx as u32,
                                (idx + "VS Code".len()) as u32,
                            ),
                            new_text: "Neovim".to_string(),
                        }],
                    );

                    actions.push(CodeAction {
                        title: "Replace VS C*de with a superior editor".to_string(),
                        edit: WorkspaceEdit { changes: replace },
                    });

                    let mut censor = HashMap::new();
                    censor.insert(
                        uri.to_string(),
                        vec![TextEdit {
                            range: Range::line(
                                line_no as u32,
                                idx as u32,
                                (idx + "VS Code".len()) as u32,
                            ),
                            new_text: "VS C*de".to_string(),
                        }],
                    );

                    actions.push(CodeAction {
                        title: "Censor to VS C*de".to_string(),
                        edit: WorkspaceEdit { changes: censor },
                    });
                };

                actions
            })
            .flatten()
            .collect::<Vec<CodeAction>>();

        CodeActionResponse::new(id, actions)
    }
}
