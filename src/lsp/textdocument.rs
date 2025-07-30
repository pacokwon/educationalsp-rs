use serde::{Deserialize, Serialize};

use crate::rpc::NotificationMessage;

#[derive(Serialize, Deserialize, Debug)]
pub struct DidOpenTextDocumentNotification {
    #[serde(flatten)]
    pub base: NotificationMessage,
    pub params: DidOpenTextDocumentParams,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DidOpenTextDocumentParams {
    pub text_document: TextDocumentItem,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TextDocumentItem {
    pub uri: String,
    pub language_id: String,
    pub version: i32,
    pub text: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct DidChangeTextDocumentNotification {
    #[serde(flatten)]
    pub base: NotificationMessage,
    pub params: DidChangeTextDocumentParams,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DidChangeTextDocumentParams {
    pub text_document: VersionedTextDocumentIdentifier,
    pub content_changes: Vec<TextDocumentContentChangeEvent>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct VersionedTextDocumentIdentifier {
    pub version: i32,
    #[serde(flatten)]
    pub identifier: TextDocumentIdentifier,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct TextDocumentIdentifier {
    pub uri: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct TextDocumentContentChangeEvent {
    pub text: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Position {
    /**
     * Line position in a document (zero-based).
     */
    pub line: u32,

    /**
     * Character offset on a line in a document (zero-based). The meaning of this
     * offset is determined by the negotiated `PositionEncodingKind`.
     *
     * If the character value is greater than the line length it defaults back
     * to the line length.
     */
    pub character: u32,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Location {
    pub uri: String,
    pub range: Range,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Range {
    /**
     * The range's start position.
     */
    pub start: Position,

    /**
     * The range's end position.
     */
    pub end: Position,
}

impl Range {
    pub fn line(line: u32, start: u32, end: u32) -> Self {
        Self {
            start: Position {
                line,
                character: start,
            },
            end: Position {
                line,
                character: end,
            },
        }
    }
}
