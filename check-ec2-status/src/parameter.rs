use std::collections::HashMap;

pub mod input;

#[derive(Default, Debug, Clone)]
pub struct Parameter {
    pub role_arn: String,
    pub target_regions: String,
    pub state_name: String,
    pub production_tag_key: String,
    pub production_tag_value: String,
    pub room_id: Option<String>
}

impl Parameter {
    pub fn role_arn(mut self, input: impl Into<String>) -> Self {
        self.role_arn = input.into();
        self
    }
    pub fn target_regions(mut self, input: impl Into<String>) -> Self {
        self.target_regions = input.into();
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
        let role_arn = map.get(&crate::ROLE_ARN.to_string()).unwrap();
        let target_regions = get_var(&map, &crate::TARGET_REGIONS, Some(&DEFAULT_TARGET_REGIONS)).unwrap();
        let state_names = get_var(&map, &crate::STATE_NAMES, Some(&DEFAULT_STATE_NAMES)).unwrap();
        let production_tag_key = get_var(&map, &crate::EXCLUDE_TAG_NAME, Some(&DEFAULT_PRODUCTION_TAG_KEY)).unwrap();
        let production_tag_value = get_var(&map, &crate::EXCLUDE_TAG_VALUE, Some(&DEFAULT_PRODUCTION_TAG_VALUE)).unwrap();
        let room_id = get_var(&map, &crate::ROOM_ID_KEY, None);
        let param = Parameter::default()
                    .role_arn(role_arn)
                    .target_regions(target_regions)
                    .state_name(state_names)
                    .production_tag_key(production_tag_key)
                    .production_tag_value(production_tag_value)
                    .room_id(room_id);
        #[cfg(debug_assertions)]
        println!("param={:?}", param);
        param

    }
}

const DEFAULT_TARGET_REGIONS: &str = "ap-northeast-1";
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
        map.insert(crate::ROLE_ARN.to_string(), "r".to_string());
        map.insert(crate::TARGET_REGIONS.to_string(), "a1".to_string());
        map.insert(crate::STATE_NAMES.to_string(), "s".to_string());
        map.insert(crate::EXCLUDE_TAG_NAME.to_string(), "k".to_string());
        map.insert(crate::EXCLUDE_TAG_VALUE.to_string(), "v".to_string());
        let param = Parameter::from(map);
        assert!(param.role_arn == "r".to_string());
        assert!(param.target_regions == "a1".to_string());
        assert!(param.state_name == "s".to_string());
        assert!(param.production_tag_key == "k".to_string());
        assert!(param.production_tag_value == "v".to_string());
    }

    #[test]
    #[should_panic]
    #[allow(unused_must_use)]
    fn from_no_role_arn() {
        let mut map = HashMap::new();
        map.insert(crate::STATE_NAMES.to_string(), "s".to_string());
        map.insert(crate::EXCLUDE_TAG_NAME.to_string(), "k".to_string());
        map.insert(crate::EXCLUDE_TAG_VALUE.to_string(), "v".to_string());

        Parameter::from(map);
    }

    #[test]
    fn from_ok_default() {
        let mut map = HashMap::new();
        map.insert(crate::ROLE_ARN.to_string(), "r1".to_string());
        let param = Parameter::from(map);
        assert!(param.role_arn == "r1".to_string());
        assert!(param.target_regions == DEFAULT_TARGET_REGIONS);
        assert!(param.state_name == DEFAULT_STATE_NAMES);
        assert!(param.production_tag_key == DEFAULT_PRODUCTION_TAG_KEY);
        assert!(param.production_tag_value == DEFAULT_PRODUCTION_TAG_VALUE);
    }
}
