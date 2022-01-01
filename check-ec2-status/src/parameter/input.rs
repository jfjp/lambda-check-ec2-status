use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Input {
    #[serde(rename = "accountId")]
    pub account_id: String,
    #[serde(rename = "roleARN")]
    pub role_arn: String,
    #[serde(rename = "stateNames")]
    #[serde(default = "default_state_names")]
    pub state_names: String,
    #[serde(rename = "targetTagName")]
    #[serde(default = "default_target_tag_name")]
    pub target_tag_name: String,
    #[serde(rename = "targetTagValue")]
    #[serde(default = "default_target_tag_value")]
    pub target_tag_value: String,
    #[serde(rename = "roomId")]
    pub room_id: String,
}

fn default_state_names() -> String { "running".to_string() }
fn default_target_tag_name() -> String { "Environment".to_string() }
fn default_target_tag_value() -> String { "production".to_string() }

use std::collections::HashMap;

impl Into<HashMap<String, String>> for Input {
    fn into(self) -> HashMap<String, String> {
        let mut map = std::collections::HashMap::new();
        map.insert(crate::ACCOUNT_ID_KEY.to_string(), self.account_id);
        map.insert(crate::ROLE_ARN_KEY.to_string(), self.role_arn);
        map.insert(crate::STATE_NAMES.to_string(), self.state_names);
        map.insert(crate::PRODUCTION_TAG_KEY.to_string(), self.target_tag_name);
        map.insert(crate::PRODUCTION_TAG_VALUE.to_string(), self.target_tag_value);
        map.insert(crate::ROOM_ID_KEY.to_string(), self.room_id);
        map
    }
}

#[cfg(test)]
mod test_into {
    use super::*;

    #[test]
    fn into_ok() {
        let input = Input {
            account_id: "a1".to_string(),
            role_arn: "r1".to_string(),
            state_names: "s1".to_string(),
            target_tag_name: "n1".to_string(),
            target_tag_value: "v1".to_string(),
            room_id: "room1".to_string(),
        };
        let map: HashMap<String, String> = input.into();
        assert!(map.len() == 6);
        let no_value = String::from("no value");
        assert!(map.get(crate::ACCOUNT_ID_KEY).unwrap_or(&no_value) == "a1");
        assert!(map.get(crate::ROLE_ARN_KEY).unwrap_or(&no_value) == "r1");
        assert!(map.get(crate::STATE_NAMES).unwrap_or(&no_value) == "s1");
        assert!(map.get(crate::PRODUCTION_TAG_KEY).unwrap_or(&no_value) == "n1");
        assert!(map.get(crate::PRODUCTION_TAG_VALUE).unwrap_or(&no_value) == "v1");
        assert!(map.get(crate::ROOM_ID_KEY).unwrap_or(&no_value) == "room1");
    }
}