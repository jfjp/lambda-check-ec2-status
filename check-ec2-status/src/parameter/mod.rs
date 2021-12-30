#[derive(Default, Debug, Clone)]
pub struct Parameter {
    #[warn(dead_code)]
    pub id: String,
    pub role_arn: String,
    pub state_name: String,
    pub production_tag_key: String,
    pub production_tag_value: String
}

trait FromEnv<T> {
    fn from_env(env: T) -> Vec<Parameter>;
}

#[derive(Default)]
pub struct ParameterBuilder {
    id: String,
    role_arn: String,
    state_name: String,
    production_tag_key: String,
    production_tag_value: String
}

const ROLE_ARN_KEY: &str = "ROLE_ARN";
const STATE_NAMES: &str =  "STATE_NAMES";
const PRODUCTION_TAG_KEY: &str = "PRODUCTION_TAG_KEY";
const PRODUCTION_TAG_VALUE: &str = "PRODUCTION_TAG_VALUE";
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

    pub fn from_env(_env: std::collections::HashMap<String, String>)  -> Parameter  {
        let role_arn = _env.get(ROLE_ARN_KEY).unwrap(); // .filter(|(key, _)| key.eq(ROLE_ARN_KEY)).collect();
        
        let id = String::default();
        let state_names = get_var(&_env, &STATE_NAMES, &DEFAULT_STATE_NAMES);
        let production_tag_key = get_var(&_env, &PRODUCTION_TAG_KEY, &DEFAULT_PRODUCTION_TAG_KEY);
        let production_tag_value = get_var(&_env, &PRODUCTION_TAG_VALUE, &DEFAULT_PRODUCTION_TAG_VALUE);
        let param = ParameterBuilder::new()
                    .state_name(state_names)
                    .production_tag_key(production_tag_key)
                    .production_tag_value(production_tag_value)
                    .create(id, role_arn.clone());
        #[cfg(debug_assertions)]
        println!("param={:?}", param);
        param
    }
    pub fn create(mut self, id: String, role_arn: String) -> Parameter {
        self.id = id;
        self.role_arn = role_arn;
        Parameter {
            id: self.id,
            role_arn: self.role_arn,
            state_name: self.state_name,
            production_tag_key: self.production_tag_key,
            production_tag_value: self.production_tag_value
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
                                .state_name("s1".to_string())
                                .production_tag_key("k1".to_string())
                                .production_tag_value("v1".to_string())
                                .create("1".to_string(), "r1".to_string())
                                ;
        assert!(param.id == "1");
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
                                .create("".to_string(), "".to_string())
                                ;
        assert!(param.id == "");
        assert!(param.role_arn == "".to_string());
        assert!(param.state_name == String::default());
        assert!(param.production_tag_key == String::default());
        assert!(param.production_tag_value == String::default());
    }

    #[test]
    fn from_env_ok() {
        let mut _env = HashMap::new();
        _env.insert(ROLE_ARN_KEY.to_string(), "r".to_string());
        _env.insert(STATE_NAMES.to_string(), "s".to_string());
        _env.insert(PRODUCTION_TAG_KEY.to_string(), "k".to_string());
        _env.insert(PRODUCTION_TAG_VALUE.to_string(), "v".to_string());
        let param = ParameterBuilder::from_env(_env);
        assert!(param.id == String::default());
        assert!(param.role_arn == "r".to_string());
        assert!(param.state_name == "s".to_string());
        assert!(param.production_tag_key == "k".to_string());
        assert!(param.production_tag_value == "v".to_string());
    }

    #[test]
    #[should_panic]
    fn from_env_no_role_arn() {
        let mut _env = HashMap::new();
        // _env.push((ROLE_ARN_KEY.to_string(), "r".to_string()));
        _env.insert(STATE_NAMES.to_string(), "s".to_string());
        _env.insert(PRODUCTION_TAG_KEY.to_string(), "k".to_string());
        _env.insert(PRODUCTION_TAG_VALUE.to_string(), "v".to_string());

        ParameterBuilder::from_env(_env);
    }

    #[test]
    fn from_env_ok_default() {
        let mut _env = HashMap::new();
        _env.insert(ROLE_ARN_KEY.to_string(), "r1".to_string());
        let param = ParameterBuilder::from_env(_env);
        assert!(param.id == String::default());
        assert!(param.role_arn == "r1".to_string());
        assert!(param.state_name == DEFAULT_STATE_NAMES);
        assert!(param.production_tag_key == DEFAULT_PRODUCTION_TAG_KEY);
        assert!(param.production_tag_value == DEFAULT_PRODUCTION_TAG_VALUE);
    }
}
