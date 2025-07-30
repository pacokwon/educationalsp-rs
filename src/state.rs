use std::collections::HashMap;

use crate::lsp::{
    completion::{CompletionItem, CompletionResponse},
    definition::DefinitionResponse,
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

    pub fn open(&mut self, uri: String, text: String) {
        self.documents.insert(uri, text);
    }

    pub fn update(&mut self, uri: String, text: String) {
        self.documents.insert(uri, text);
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
}
