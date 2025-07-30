use std::io::{BufRead, Write};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    lsp::{
        code_action::CodeActionRequest,
        completion::CompletionRequest,
        definition::DefinitionRequest,
        hover::HoverRequest,
        initialize::{InitializeRequest, InitializeResponse},
        textdocument::{DidChangeTextDocumentNotification, DidOpenTextDocumentNotification},
    },
    state::State,
};

#[derive(Serialize, Deserialize, Debug)]
pub struct BaseMessage {
    jsonrpc: String,
    method: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RequestMessage {
    jsonrpc: String,
    id: i32,
    method: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ResponseMessage {
    jsonrpc: String,
    id: i32,
}

impl ResponseMessage {
    pub fn new(id: i32) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct NotificationMessage {
    jsonrpc: String,
    method: String,
}

pub fn read_content<R: BufRead>(reader: &mut R) -> Option<String> {
    let mut header = String::new();

    let bytes = reader.read_line(&mut header).unwrap();
    if bytes == 0 {
        return None;
    }

    let length = match header.split_once(":") {
        Some((_, length_str)) => length_str.trim().parse::<usize>().unwrap(),
        None => return None,
    };

    let mut empty_line = String::new();
    let bytes = reader.read_line(&mut empty_line).unwrap();
    if bytes == 0 || empty_line != "\r\n" {
        return None;
    }

    let mut content = vec![0u8; length];
    reader.read_exact(&mut content).unwrap();
    match String::from_utf8(content) {
        Ok(c) => Some(c),
        Err(_) => None,
    }
}

pub fn write_content<W: Write, S: Serialize>(writer: &mut W, value: &S) -> std::io::Result<()> {
    let content = serde_json::to_string(value).unwrap();
    writer.write_fmt(format_args!(
        "Content-Length: {}\r\n\r\n{}",
        content.len(),
        content
    ))?;
    writer.flush()
}

pub fn handle_content<W: Write, L: Write>(
    state: &mut State,
    writer: &mut W,
    logger: &mut L,
    content: &str,
) -> std::io::Result<()> {
    let message = serde_json::from_str::<BaseMessage>(content)?;

    logger.write_fmt(format_args!("Method: {}\n", message.method))?;
    logger.write_fmt(format_args!(
        "Content: {}\n",
        serde_json::to_string_pretty(&serde_json::from_str::<Value>(content)?)?
    ))?;
    logger.flush()?;

    match message.method.as_str() {
        "initialize" => {
            let request = serde_json::from_str::<InitializeRequest>(content).unwrap();
            let response = InitializeResponse::new(request.base.id);
            logger.write_fmt(format_args!(
                "Initialize Response: {}\n",
                serde_json::to_string_pretty(&response)?
            ))?;
            logger.flush()?;
            write_content(writer, &response)?;
        }
        "initialized" => {}
        "textDocument/didOpen" => {
            let request = serde_json::from_str::<DidOpenTextDocumentNotification>(content).unwrap();
            state.open(
                request.params.text_document.uri,
                request.params.text_document.text,
            );
        }
        "textDocument/didChange" => {
            let request =
                serde_json::from_str::<DidChangeTextDocumentNotification>(content).unwrap();

            for change_event in &request.params.content_changes {
                state.update(
                    request.params.text_document.identifier.uri.clone(),
                    change_event.text.clone(),
                );
            }
        }
        "textDocument/hover" => {
            let request = serde_json::from_str::<HoverRequest>(content).unwrap();
            let response = state.hover(request.base.id, &request.params.text_document.uri);
            write_content(writer, &response)?;
        }
        "textDocument/definition" => {
            let request = serde_json::from_str::<DefinitionRequest>(content).unwrap();
            let response = state.goto_definition(
                request.base.id,
                &request.params.text_document.uri,
                request.params.position,
            );
            write_content(writer, &response)?;
        }
        "textDocument/codeAction" => {
            let request = serde_json::from_str::<CodeActionRequest>(content).unwrap();
            let response = state.code_action(request.base.id, &request.params.text_document.uri);
            write_content(writer, &response)?;
        }
        "textDocument/completion" => {
            let request = serde_json::from_str::<CompletionRequest>(content).unwrap();
            let response = state.completion(request.base.id);
            write_content(writer, &response)?;
        }
        m => logger.write_fmt(format_args!("{m} has not yet been implemented!\n"))?,
    }

    Ok(())
}
