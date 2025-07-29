use std::collections::HashMap;

use crate::lsp::hover::HoverResponse;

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
}
