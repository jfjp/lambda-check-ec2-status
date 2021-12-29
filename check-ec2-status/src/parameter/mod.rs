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

impl ParameterBuilder {
    pub fn new() -> Self {
        ParameterBuilder::default()
    }
    pub fn state_name(mut self, input: String) -> Self {
        self.state_name = input;
        self
    }
    pub fn production_tag_key(mut self, input: String) -> Self {
        self.production_tag_key = input;
        self
    }
    pub fn production_tag_value(mut self, input: String) -> Self {
        self.production_tag_value = input;
        self
    }


    pub fn from_env(_env: std::env::Vars) -> Parameter {
        let role_arn = std::env::var(ROLE_ARN_KEY).unwrap(); // .filter(|(key, _)| key.eq(ROLE_ARN_KEY)).collect();
        
        let id = String::default();
        let state_names = std::env::var(STATE_NAMES).unwrap_or(DEFAULT_STATE_NAMES.to_string());
        let production_tag_key = std::env::var(PRODUCTION_TAG_KEY).unwrap_or(DEFAULT_PRODUCTION_TAG_KEY.to_string());
        let production_tag_value = std::env::var(PRODUCTION_TAG_VALUE).unwrap_or(DEFAULT_PRODUCTION_TAG_VALUE.to_string());
        let param = ParameterBuilder::new()
                    .state_name(state_names)
                    .production_tag_key(production_tag_key)
                    .production_tag_value(production_tag_value)
                    .create(id, role_arn);

        println!("param={:?}", param);
        // params.push(param);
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
mod test_parameter_builder {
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
        std::env::remove_var(ROLE_ARN_KEY);
        std::env::remove_var(STATE_NAMES);
        std::env::remove_var(PRODUCTION_TAG_KEY);
        std::env::remove_var(PRODUCTION_TAG_VALUE);
        std::env::set_var(ROLE_ARN_KEY, "r");
        std::env::set_var(STATE_NAMES, "s");
        std::env::set_var(PRODUCTION_TAG_KEY, "k");
        std::env::set_var(PRODUCTION_TAG_VALUE, "v");
        let param = ParameterBuilder::from_env(std::env::vars());
        assert!(param.id == String::default());
        assert!(param.role_arn == "r".to_string());
        assert!(param.state_name == "s".to_string());
        assert!(param.production_tag_key == "k".to_string());
        assert!(param.production_tag_value == "v".to_string());
    }

    #[test]
    #[should_panic]
    fn from_env_no_role_arn() {
        std::env::remove_var(ROLE_ARN_KEY);
        std::env::remove_var(STATE_NAMES);
        std::env::remove_var(PRODUCTION_TAG_KEY);
        std::env::remove_var(PRODUCTION_TAG_VALUE);
        std::env::set_var(STATE_NAMES, "s");
        std::env::set_var(PRODUCTION_TAG_KEY, "k");
        std::env::set_var(PRODUCTION_TAG_VALUE, "v");
        ParameterBuilder::from_env(std::env::vars());
    }

    #[test]
    fn from_env_ok_default() {
        std::env::remove_var(ROLE_ARN_KEY);
        std::env::remove_var(STATE_NAMES);
        std::env::remove_var(PRODUCTION_TAG_KEY);
        std::env::remove_var(PRODUCTION_TAG_VALUE);
        std::env::set_var(ROLE_ARN_KEY, "r1");
        let param = ParameterBuilder::from_env(std::env::vars());
        assert!(param.id == String::default());
        assert!(param.role_arn == "r1".to_string());
        assert!(param.state_name == DEFAULT_STATE_NAMES);
        assert!(param.production_tag_key == DEFAULT_PRODUCTION_TAG_KEY);
        assert!(param.production_tag_value == DEFAULT_PRODUCTION_TAG_VALUE);
    }
}
