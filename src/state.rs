use std::collections::HashMap;

use crate::lsp::{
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
}
