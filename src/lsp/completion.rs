use serde::{Deserialize, Serialize};

use crate::{
    lsp::textdocument::{Position, TextDocumentIdentifier},
    rpc::{RequestMessage, ResponseMessage},
};

#[derive(Serialize, Deserialize, Debug)]
pub struct CompletionRequest {
    #[serde(flatten)]
    pub base: RequestMessage,
    pub params: CompletionParams,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CompletionParams {
    pub text_document: TextDocumentIdentifier,
    pub position: Position,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CompletionResponse {
    #[serde(flatten)]
    pub base: ResponseMessage,
    pub result: CompletionList,
}

impl CompletionResponse {
    pub fn new(id: i32, items: Vec<CompletionItem>) -> Self {
        Self {
            base: ResponseMessage::new(id),
            result: CompletionList {
                is_incomplete: true,
                items,
            },
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CompletionList {
    is_incomplete: bool,
    items: Vec<CompletionItem>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CompletionItem {
    pub label: String,
    pub detail: String,
    pub documentation: String,
}
