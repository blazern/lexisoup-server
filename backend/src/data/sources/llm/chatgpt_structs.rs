use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct ChatGPTRequest<'a> {
    pub model: &'a str,
    pub input: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<ChatGPTReasoning>,
}

#[derive(Serialize)]
pub struct ChatGPTReasoning {
    pub effort: &'static str,
}

#[derive(Deserialize)]
pub struct ChatGPTResponse {
    pub output: Vec<ChatGPTOutput>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatGPTOutput {
    Message {
        content: Vec<ChatGPTContent>,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatGPTContent {
    OutputText {
        text: String,
    },
    #[serde(other)]
    Other,
}
