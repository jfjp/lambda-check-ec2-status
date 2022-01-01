use std::collections::HashMap;

pub mod input;

#[derive(Default, Debug, Clone)]
pub struct Parameter {
    pub account_id: Option<String>,
    pub role_arn: Option<String>,
    pub state_name: String,
    pub production_tag_key: String,
    pub production_tag_value: String,
    pub room_id: Option<String>
}

// trait From<T> {
//     fn from_map(env: T) -> Vec<Parameter>;
// }

impl Parameter {
    pub fn account_id(mut self, input: Option<impl Into<String>>) -> Self {
        self.account_id = match input {
            Some(v) => Some(v.into()),
            None => None
        };
        self
    }
    pub fn role_arn(mut self, input: Option<impl Into<String>>) -> Self {
        self.role_arn = match input {
            Some(v) => Some(v.into()),
            None => None
        };
        self
    }
    pub fn state_name(mut self, input: impl Into<String>) -> Self {
        self.state_name = input.into();
        self
    }
    pub fn production_tag_key(mut self, input: impl Into<String>) -> Self {
        self.production_tag_key = input.into();
        self
    }
    pub fn production_tag_value(mut self, input: impl Into<String>) -> Self {
        self.production_tag_value = input.into();
        self
    }
    pub fn room_id(mut self, input: Option<impl Into<String>>) -> Self {
        self.room_id = match input {
            Some(v) => Some(v.into()),
            None => None
        };
        self
    }
}

impl From<HashMap<String, String>> for Parameter {
    fn from(map: HashMap<String, String>) -> Parameter {
        let account_id = get_var(&map, &crate::ACCOUNT_ID, None);
        let role_arn = get_var(&map, &crate::ROLE_ARN, None);
        let state_names = get_var(&map, &crate::STATE_NAMES, Some(&DEFAULT_STATE_NAMES)).unwrap();
        let production_tag_key = get_var(&map, &crate::EXCLUDE_TAG_NAME, Some(&DEFAULT_PRODUCTION_TAG_KEY)).unwrap();
        let production_tag_value = get_var(&map, &crate::EXCLUDE_TAG_VALUE, Some(&DEFAULT_PRODUCTION_TAG_VALUE)).unwrap();
        let room_id = get_var(&map, &crate::ROOM_ID_KEY, None);
        let param = Parameter::default()
                    .account_id(account_id)
                    .role_arn(role_arn)
                    .state_name(state_names)
                    .production_tag_key(production_tag_key)
                    .production_tag_value(production_tag_value)
                    .room_id(room_id);
        #[cfg(debug_assertions)]
        println!("param={:?}", param);
        param

    }
}

const DEFAULT_STATE_NAMES: &str = "running";
const DEFAULT_PRODUCTION_TAG_KEY: &str = "Environment";
const DEFAULT_PRODUCTION_TAG_VALUE: &str = "production";

fn get_var<'a>(map: &'a HashMap<String, String>, key: &'a str, default: Option<&'a str>) -> Option<&'a str> {
    match map.get(key) {
        Some(v) => Some(v.as_str()),
        None => {
            match default {
                Some(v) => Some(v),
                None => None
            }
        }
    }
}

#[cfg(test)]
mod test_function {
    use std::collections::HashMap;
    use super::*;

    #[test]
    fn get_var_ok() {
        let mut map = HashMap::new();
        map.insert("k".to_string(), "v".to_string());
        assert!(get_var(&map, "k", Some("err")).unwrap() == "v");
    }

    #[test]
    fn get_var_use_default() {
        let mut map = HashMap::new();
        map.insert("k".to_string(), "v".to_string());
        assert!(get_var(&map, "unknown key", Some("def")).unwrap() == "def");
    }

    #[test]
    fn get_var_use_none_as_default() {
        let mut map = HashMap::new();
        map.insert("k".to_string(), "v".to_string());
        assert!(get_var(&map, "unknown key", None).is_none());
    }

    #[test]
    fn get_var_empty() {
        let map: HashMap<String, String> = HashMap::new();
        assert!(get_var(&map, "unknown key", Some("def")).unwrap() == "def");
    }
}


#[cfg(test)]
mod test_parameter_builder {
    use super::*;

    #[test]
    fn from_ok() {
        let mut map = HashMap::new();
        map.insert(crate::ACCOUNT_ID.to_string(), "a".to_string());
        map.insert(crate::ROLE_ARN.to_string(), "r".to_string());
        map.insert(crate::STATE_NAMES.to_string(), "s".to_string());
        map.insert(crate::EXCLUDE_TAG_NAME.to_string(), "k".to_string());
        map.insert(crate::EXCLUDE_TAG_VALUE.to_string(), "v".to_string());
        let param = Parameter::from(map);
        assert!(param.account_id == Some("a".to_string()));
        assert!(param.role_arn == Some("r".to_string()));
        assert!(param.state_name == "s".to_string());
        assert!(param.production_tag_key == "k".to_string());
        assert!(param.production_tag_value == "v".to_string());
    }

    #[test]
    fn from_no_role_arn() {
        let mut map = HashMap::new();
        map.insert(crate::ACCOUNT_ID.to_string(), "a".to_string());
        // _env.push((ROLE_ARN.to_string(), "r".to_string()));
        map.insert(crate::STATE_NAMES.to_string(), "s".to_string());
        map.insert(crate::EXCLUDE_TAG_NAME.to_string(), "k".to_string());
        map.insert(crate::EXCLUDE_TAG_VALUE.to_string(), "v".to_string());

        let param = Parameter::from(map);
        assert!(param.account_id == Some("a".to_string()));
        assert!(param.role_arn.is_none());
        assert!(param.state_name == "s".to_string());
        assert!(param.production_tag_key == "k".to_string());
        assert!(param.production_tag_value == "v".to_string());
    }

    #[test]
    fn from_ok_default() {
        let mut map = HashMap::new();
        map.insert(crate::ROLE_ARN.to_string(), "r1".to_string());
        let param = Parameter::from(map);
        assert!(param.account_id.is_none());
        assert!(param.role_arn == Some("r1".to_string()));
        assert!(param.state_name == DEFAULT_STATE_NAMES);
        assert!(param.production_tag_key == DEFAULT_PRODUCTION_TAG_KEY);
        assert!(param.production_tag_value == DEFAULT_PRODUCTION_TAG_VALUE);
    }

    #[test]
    fn from_ok_empty_param() {
        let mut _env = HashMap::new();
        // _env.insert(crate::ROLE_ARN.to_string(), "r1".to_string());
        let param = Parameter::from(_env);
        assert!(param.account_id.is_none());
        assert!(param.role_arn.is_none());
        assert!(param.state_name == DEFAULT_STATE_NAMES);
        assert!(param.production_tag_key == DEFAULT_PRODUCTION_TAG_KEY);
        assert!(param.production_tag_value == DEFAULT_PRODUCTION_TAG_VALUE);
    }
}
