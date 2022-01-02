use serde::{Deserialize, Serialize};
use serde_json::Value;
use reqwest;

#[derive(Serialize, Deserialize, Debug)]
pub struct Payload {
    #[serde(rename = "roomId")]
    room_id: String,
    #[serde(rename = "message")]
    message: String,
}

impl Payload {
    pub fn new(room_id: String, message: String) -> Payload {
        Payload {
            room_id: room_id,
            message: message,
        }
    }
    pub fn to_string(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PostResponse {
    #[serde(rename = "statusCode")]
    status_code: String,
    #[serde(rename = "body")]
    body: String,
}

pub async fn request(url: String, payload: Payload, id_token: String) -> Result<Value, Box<dyn std::error::Error + Send + Sync + 'static>> {
    let client = reqwest::Client::new();
    let r = client
        .request(reqwest::Method::POST, url)
        .header("Content-Type", "application/json")
        .header("Authorization", "Bearer ".to_string() + &id_token)
        .body(payload.to_string())
        .send()
        .await;
    let response = r.unwrap();
    if response.status() == reqwest::StatusCode::OK {
        let result = PostResponse {
            status_code: response.status().as_str().to_string(),
            body: response.text().await.unwrap(),
        };
        Ok(serde_json::json!(&result))
    } else {
        let message = format!("status_code={}", response.status().as_str());
        println!("result={:#?}", message);
        Err(Box::new(simple_error::SimpleError::new(message)))
    }

}

#[cfg(test)]
mod tests_payload {
    use super::*;

    #[test]
    fn test_new_ok() {
        let payload = Payload::new("123".to_string(), "m1".to_string());
        assert_eq!(payload.room_id, "123");
        assert_eq!(payload.message, "m1");
    }

    #[test]
    fn test_to_string_ok() {
        let payload = Payload::new("123".to_string(), "m1".to_string());
        assert_eq!(
            payload.to_string(),
            "{\"roomId\":\"123\",\"message\":\"m1\"}"
        )
    }
}
