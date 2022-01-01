pub mod input;

#[derive(Default, Debug, Clone)]
pub struct Parameter {
    pub account_id: String,
    pub role_arn: String,
    pub state_name: String,
    pub production_tag_key: String,
    pub production_tag_value: String,
    pub room_id: String
}

trait FromEnv<T> {
    fn from_env(env: T) -> Vec<Parameter>;
}

#[derive(Default, Debug)]
pub struct ParameterBuilder {
    account_id: String,
    role_arn: String,
    state_name: String,
    production_tag_key: String,
    production_tag_value: String,
    room_id: String
}

const DEFAULT_STATE_NAMES: &str = "running";
const DEFAULT_PRODUCTION_TAG_KEY: &str = "Environment";
const DEFAULT_PRODUCTION_TAG_VALUE: &str = "production";

fn get_var<'a>(_env: &'a std::collections::HashMap<String, String>, key: &'a str, default: &'a str) -> &'a str {
    match _env.get(key) {
        Some(v) => v.as_str(),
        None => default
    }
}

impl ParameterBuilder {
    pub fn new() -> Self {
        ParameterBuilder::default()
    }
    pub fn account_id(mut self, input: impl Into<String>) -> Self {
        self.account_id = input.into();
        self
    }
    pub fn role_arn(mut self, input: impl Into<String>) -> Self {
        self.role_arn = input.into();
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
    pub fn room_id(mut self, input: impl Into<String>) -> Self {
        self.room_id = input.into();
        self
    }

    pub fn from_env(_env: std::collections::HashMap<String, String>)  -> Parameter  {
        let account_id = get_var(&_env, &crate::ACCOUNT_ID_KEY, "");
        let role_arn = get_var(&_env, &crate::ROLE_ARN_KEY, "");
        let state_names = get_var(&_env, &crate::STATE_NAMES, &DEFAULT_STATE_NAMES);
        let production_tag_key = get_var(&_env, &crate::PRODUCTION_TAG_KEY, &DEFAULT_PRODUCTION_TAG_KEY);
        let production_tag_value = get_var(&_env, &crate::PRODUCTION_TAG_VALUE, &DEFAULT_PRODUCTION_TAG_VALUE);
        let room_id = get_var(&_env, &crate::ROOM_ID_KEY, "");
        let param = ParameterBuilder::new()
                    .account_id(account_id)
                    .role_arn(role_arn)
                    .state_name(state_names)
                    .production_tag_key(production_tag_key)
                    .production_tag_value(production_tag_value)
                    .room_id(room_id)
                    .create();
        #[cfg(debug_assertions)]
        println!("param={:?}", param);
        param
    }
    pub fn create(self) -> Parameter {
        Parameter {
            account_id: self.account_id,
            role_arn: self.role_arn,
            state_name: self.state_name,
            production_tag_key: self.production_tag_key,
            production_tag_value: self.production_tag_value,
            room_id: self.room_id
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
        assert!(get_var(&map, "k", "err") == "v");
    }

    #[test]
    fn get_var_use_default() {
        let mut map = HashMap::new();
        map.insert("k".to_string(), "v".to_string());
        assert!(get_var(&map, "unknown key", "def") == "def");
    }

    #[test]
    fn get_var_empty() {
        let map: HashMap<String, String> = HashMap::new();
        assert!(get_var(&map, "unknown key", "def") == "def");
    }
}


#[cfg(test)]
mod test_parameter_builder {
    use std::collections::HashMap;
    use super::*;

    #[test]
    fn create_ok() {
        let param = ParameterBuilder::new()
                                .account_id("a1".to_string())
                                .role_arn("r1")
                                .state_name("s1".to_string())
                                .production_tag_key("k1".to_string())
                                .production_tag_value("v1".to_string())
                                .create()
                                ;
        assert!(param.account_id == "a1");
        assert!(param.role_arn == "r1".to_string());
        assert!(param.state_name == "s1");
        assert!(param.production_tag_key == "k1");
        assert!(param.production_tag_value == "v1");
    }

    #[test]
    fn create_no_params() {
        let param = ParameterBuilder::new()
                                // .state_name("s1".to_string())
                                // .production_tag_key("k1".to_string())
                                // .production_tag_value("v1".to_string())
                                .create()
                                ;
        assert!(param.account_id == String::default());
        assert!(param.role_arn == String::default());
        assert!(param.state_name == String::default());
        assert!(param.production_tag_key == String::default());
        assert!(param.production_tag_value == String::default());
    }

    #[test]
    fn from_env_ok() {
        let mut _env = HashMap::new();
        _env.insert(crate::ACCOUNT_ID_KEY.to_string(), "a".to_string());
        _env.insert(crate::ROLE_ARN_KEY.to_string(), "r".to_string());
        _env.insert(crate::STATE_NAMES.to_string(), "s".to_string());
        _env.insert(crate::PRODUCTION_TAG_KEY.to_string(), "k".to_string());
        _env.insert(crate::PRODUCTION_TAG_VALUE.to_string(), "v".to_string());
        let param = ParameterBuilder::from_env(_env);
        assert!(param.account_id == "a".to_string());
        assert!(param.role_arn == "r".to_string());
        assert!(param.state_name == "s".to_string());
        assert!(param.production_tag_key == "k".to_string());
        assert!(param.production_tag_value == "v".to_string());
    }

    #[test]
    fn from_env_no_role_arn() {
        let mut _env = HashMap::new();
        _env.insert(crate::ACCOUNT_ID_KEY.to_string(), "a".to_string());
        // _env.push((ROLE_ARN_KEY.to_string(), "r".to_string()));
        _env.insert(crate::STATE_NAMES.to_string(), "s".to_string());
        _env.insert(crate::PRODUCTION_TAG_KEY.to_string(), "k".to_string());
        _env.insert(crate::PRODUCTION_TAG_VALUE.to_string(), "v".to_string());

        let param = ParameterBuilder::from_env(_env);
        assert!(param.account_id == "a".to_string());
        assert!(param.role_arn == String::default());
        assert!(param.state_name == "s".to_string());
        assert!(param.production_tag_key == "k".to_string());
        assert!(param.production_tag_value == "v".to_string());
    }

    #[test]
    fn from_env_ok_default() {
        let mut _env = HashMap::new();
        _env.insert(crate::ROLE_ARN_KEY.to_string(), "r1".to_string());
        let param = ParameterBuilder::from_env(_env);
        assert!(param.account_id == String::default());
        assert!(param.role_arn == "r1".to_string());
        assert!(param.state_name == DEFAULT_STATE_NAMES);
        assert!(param.production_tag_key == DEFAULT_PRODUCTION_TAG_KEY);
        assert!(param.production_tag_value == DEFAULT_PRODUCTION_TAG_VALUE);
    }
}
