use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Input {
    #[serde(rename = "roleARN")]
    pub role_arn: String,
    #[serde(rename = "targetRegions")]
    #[serde(default = "default_target_regions")]
    pub target_regions: String,
    #[serde(rename = "stateNames")]
    #[serde(default = "default_state_names")]
    pub state_names: String,
    #[serde(rename = "targetTagName")]
    #[serde(default = "default_target_tag_name")]
    pub target_tag_name: String,
    #[serde(rename = "targetTagValue")]
    #[serde(default = "default_target_tag_value")]
    pub target_tag_value: String,
    #[serde(skip)]
    pub auth_param_name: String,
    #[serde(skip)]
    pub api_url: String,
    #[serde(rename = "roomId")]
    pub room_id: Option<String>,
}

fn default_target_regions() -> String { "ap-northeast-1".to_string() }
fn default_state_names() -> String { "running".to_string() }
fn default_target_tag_name() -> String { "Environment".to_string() }
fn default_target_tag_value() -> String { "production".to_string() }

impl Input {
    pub fn auth_param_name(&mut self, input: impl Into<String>) {
        self.auth_param_name = input.into();
    }
    pub fn api_url(&mut self, input: impl Into<String>) {
        self.api_url = input.into();
    }
}
use std::collections::HashMap;

impl From<&Input> for HashMap<String, String> {
    fn from(input: &Input) -> HashMap<String, String> {
        let mut map = std::collections::HashMap::new();
        map.insert(crate::ROLE_ARN.to_string(), input.role_arn.clone());
        map.insert(crate::TARGET_REGIONS.to_string(), input.target_regions.clone());
        map.insert(crate::STATE_NAMES.to_string(), input.state_names.clone());
        map.insert(crate::EXCLUDE_TAG_NAME.to_string(), input.target_tag_name.clone());
        map.insert(crate::EXCLUDE_TAG_VALUE.to_string(), input.target_tag_value.clone());
        map.insert(crate::AUTH_PARAM_NAME.to_string(), input.auth_param_name.clone());
        map.insert(crate::POST_MESSAGE_API_URL.to_string(), input.api_url.clone());
        if input.room_id.is_some() {
            map.insert(crate::ROOM_ID_KEY.to_string(), input.room_id.clone().unwrap());
        }
        map
    }
}

#[cfg(test)]
mod test_into {
    use super::*;

    #[test]
    fn into_ok() {
        let input = Input {
            role_arn: "r1".to_string(),
            target_regions: "ap1,us1".to_string(),
            state_names: "s1".to_string(),
            target_tag_name: "n1".to_string(),
            target_tag_value: "v1".to_string(),
            auth_param_name: "a1".to_string(),
            api_url: "api1".to_string(),
            room_id: Some("room1".to_string()),
        };
        let map: HashMap<String, String> = HashMap::<String, String>::from(&input);
        assert!(map.len() == 8);
        let no_value = String::from("no value");
        assert!(map.get(crate::ROLE_ARN).unwrap_or(&no_value) == "r1");
        assert!(map.get(crate::TARGET_REGIONS).unwrap_or(&no_value) == "ap1,us1");
        assert!(map.get(crate::STATE_NAMES).unwrap_or(&no_value) == "s1");
        assert!(map.get(crate::EXCLUDE_TAG_NAME).unwrap_or(&no_value) == "n1");
        assert!(map.get(crate::EXCLUDE_TAG_VALUE).unwrap_or(&no_value) == "v1");
        assert!(map.get(crate::AUTH_PARAM_NAME).unwrap_or(&no_value) == "a1");
        assert!(map.get(crate::POST_MESSAGE_API_URL).unwrap_or(&no_value) == "api1");
        assert!(map.get(crate::ROOM_ID_KEY).unwrap_or(&no_value) == "room1");
    }
}

#[cfg(test)]
mod test_deserialize {
    use super::*;

    #[test]
    fn into_ok() {
        let json = r#"{
            "roleARN": "r1",
            "targetRegions": "ap1,us1",
            "stateNames": "s1",
            "targetTagName": "n1",
            "targetTagValue": "v1",
            "roomId": "r1"
        }"#;
        let input: Input = serde_json::from_str(json).unwrap();
        assert!(input.role_arn == "r1");
        assert!(input.target_regions == "ap1,us1");
        assert!(input.state_names == "s1");
        assert!(input.target_tag_name == "n1");
        assert!(input.target_tag_value == "v1");
        assert!(input.auth_param_name == "");
        assert!(input.api_url == "");
        assert!(input.room_id.unwrap() == "r1");
    }

    #[test]
    fn into_ok_default() {
        let json = r#"{
            "roleARN": "r1"
        }"#;
        let input: Input = serde_json::from_str(json).unwrap();
        assert!(input.role_arn == "r1");
        assert!(input.target_regions == default_target_regions());
        assert!(input.state_names == default_state_names());
        assert!(input.target_tag_name == default_target_tag_name());
        assert!(input.target_tag_value == default_target_tag_value());
        assert!(input.api_url == "");
        assert!(input.room_id.is_none());
    }
}