use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{
    lsp::textdocument::{Location, Range, TextDocumentIdentifier},
    rpc::{RequestMessage, ResponseMessage},
};

#[derive(Serialize, Deserialize, Debug)]
pub struct CodeActionRequest {
    #[serde(flatten)]
    pub base: RequestMessage,

    pub params: CodeActionParams,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CodeActionParams {
    pub text_document: TextDocumentIdentifier,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CodeActionResponse {
    #[serde(flatten)]
    pub base: ResponseMessage,
    pub result: Vec<CodeAction>,
}

impl CodeActionResponse {
    pub fn new(id: i32, actions: Vec<CodeAction>) -> Self {
        Self {
            base: ResponseMessage::new(id),
            result: actions,
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CodeAction {
    pub title: String,
    pub edit: WorkspaceEdit,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct WorkspaceEdit {
    pub changes: HashMap<String, Vec<TextEdit>>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TextEdit {
    pub range: Range,
    pub new_text: String,
}
