use serde::{Deserialize, Serialize};

use crate::{
    lsp::textdocument::{Location, Position, Range, TextDocumentIdentifier},
    rpc::{RequestMessage, ResponseMessage},
};

#[derive(Serialize, Deserialize, Debug)]
pub struct DefinitionRequest {
    #[serde(flatten)]
    pub base: RequestMessage,

    pub params: DefinitionParams,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DefinitionParams {
    pub text_document: TextDocumentIdentifier,
    pub position: Position,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DefinitionResponse {
    #[serde(flatten)]
    pub base: ResponseMessage,
    pub result: Location,
}

impl DefinitionResponse {
    pub fn new(id: i32, uri: &str, range: Range) -> Self {
        Self {
            base: ResponseMessage::new(id),
            result: Location {
                uri: uri.to_string(),
                range,
            },
        }
    }
}
