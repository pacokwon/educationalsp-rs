use serde::{Deserialize, Serialize};

use crate::{
    lsp::textdocument::{Position, TextDocumentIdentifier},
    rpc::{RequestMessage, ResponseMessage},
};

#[derive(Serialize, Deserialize, Debug)]
pub struct HoverRequest {
    #[serde(flatten)]
    pub base: RequestMessage,

    pub params: HoverParams,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct HoverParams {
    pub text_document: TextDocumentIdentifier,
    pub position: Position,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct HoverResponse {
    #[serde(flatten)]
    pub base: ResponseMessage,
    pub result: HoverResult,
}

impl HoverResponse {
    pub fn new(id: i32, value: String) -> Self {
        Self {
            base: ResponseMessage::new(id),
            result: HoverResult {
                contents: MarkupContent {
                    kind: "plaintext".to_owned(),
                    value,
                },
            },
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct HoverResult {
    pub contents: MarkupContent,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MarkupContent {
    pub kind: String, // "plaintext" | "markdown"
    pub value: String,
}
