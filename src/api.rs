use anyhow::{Context, Result};
use serde_json::{json, Value};

const GRAPHQL_MUTATION: &str = r#"
mutation CreatePost($input: CreatePostInput!) {
    createPost(input: $input) {
        ... on PostActionSuccess {
            post {
                id
                text
                assets {
                    id
                    mimeType
                }
            }
        }
        ... on MutationError {
            message
        }
    }
}
"#;

pub async fn create_post(
    api_key: &str,
    channel_id: &str,
    text: &str,
    image_urls: &[String],
) -> Result<Value> {
    let mut input = json!({
        "text": text,
        "channelId": channel_id,
        "schedulingType": "automatic",
        "mode": "shareNow"
    });

    if !image_urls.is_empty() {
        let assets: Vec<Value> = image_urls
            .iter()
            .map(|url| json!({ "image": { "url": url } }))
            .collect();
        input["assets"] = Value::Array(assets);
    }

    let variables = json!({ "input": input });

    let body = json!({
        "query": GRAPHQL_MUTATION,
        "variables": variables
    });

    let client = reqwest::Client::new();
    let response = client
        .post("https://api.buffer.com")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", api_key))
        .json(&body)
        .send()
        .await
        .context("Failed to send request to Buffer API")?;

    let mut data: Value = response
        .json()
        .await
        .context("Failed to parse Buffer API response")?;

    let success = data["data"]["createPost"]["post"].is_object();
    data["success"] = Value::Bool(success);

    Ok(data)
}
