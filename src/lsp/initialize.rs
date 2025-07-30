use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::rpc::{RequestMessage, ResponseMessage};

#[derive(Serialize, Deserialize, Debug)]
pub struct InitializeRequest {
    #[serde(flatten)]
    pub base: RequestMessage,
    pub params: InitializeParams,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InitializeParams {
    pub client_info: ClientInfo,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ClientInfo {
    pub name: String,
    pub version: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct InitializeResponse {
    #[serde(flatten)]
    pub base: ResponseMessage,
    pub result: InitializeResult,
}

impl InitializeResponse {
    pub fn new(id: i32) -> Self {
        Self {
            base: ResponseMessage::new(id),
            result: InitializeResult {
                capabilities: ServerCapabilities {
                    text_document_sync: 1,
                    hover_provider: true,
                    definition_provider: true,
                    code_action_provider: true,
                    completion_provider: HashMap::new(),
                },
                server_info: ServerInfo {
                    name: "educationalsp".to_string(),
                    version: "0.0.1".to_string(),
                },
            },
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InitializeResult {
    pub capabilities: ServerCapabilities,
    pub server_info: ServerInfo,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ServerCapabilities {
    pub text_document_sync: i32,
    pub hover_provider: bool,
    pub definition_provider: bool,
    pub code_action_provider: bool,
    pub completion_provider: HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
}
