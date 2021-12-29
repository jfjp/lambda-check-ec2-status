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

const ROLE_ARN_KEY_PREFIX: &str = "ROLE_ARN_";
const STATE_NAMES_PREFIX: &str =  "STATE_NAMES_";
const PRODUCTION_TAG_KEY_PREFIX: &str = "PRODUCTION_TAG_KEY_";
const PRODUCTION_TAG_VALUE_PREFIX: &str = "PRODUCTION_TAG_VALUE_";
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


    pub fn from_env(_env: std::env::Vars) -> Vec<Parameter> {
        let mut role_arns: Vec<(String, String)> = std::env::vars().filter(|(key, _)| key.starts_with(ROLE_ARN_KEY_PREFIX)).collect();
        role_arns.sort();
        let mut params: Vec<Parameter>  = vec![];
        
        for arn in role_arns {
            let id = get_suffix(arn.0, ROLE_ARN_KEY_PREFIX.to_string()).unwrap_or("".to_string());
            let role_arn = arn.1;
            let state_names = std::env::var(format!("{}{}", STATE_NAMES_PREFIX.to_string(), id)).unwrap_or(DEFAULT_STATE_NAMES.to_string());
            let production_tag_key = std::env::var(format!("{}{}",PRODUCTION_TAG_KEY_PREFIX.to_string(), id)).unwrap_or(DEFAULT_PRODUCTION_TAG_KEY.to_string());
            let production_tag_value = std::env::var(format!("{}{}",PRODUCTION_TAG_VALUE_PREFIX.to_string(), id)).unwrap_or(DEFAULT_PRODUCTION_TAG_VALUE.to_string());
            let param = ParameterBuilder::new()
                        .state_name(state_names)
                        .production_tag_key(production_tag_key)
                        .production_tag_value(production_tag_value)
                        .create(id, role_arn);
    
            println!("param={:?}", param);
            params.push(param);
        }
        params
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
        for i in 1..=2 {
            let id = i.to_string();
            std::env::set_var(ROLE_ARN_KEY_PREFIX.to_string() + &id, "r".to_string() + &id);
            std::env::set_var(STATE_NAMES_PREFIX.to_string() + &id, "s".to_string() + &id);
            std::env::set_var(PRODUCTION_TAG_KEY_PREFIX.to_string() + &id, "k".to_string() + &id);
            std::env::set_var(PRODUCTION_TAG_VALUE_PREFIX.to_string() + &id, "v".to_string() + &id);
        }
        let params = ParameterBuilder::from_env(std::env::vars());
        assert!(params.len() == 2);
        for param in params {
            match param.id.as_str() {
                "1" | "2" => {
                    let id = param.id;
                    assert!(param.role_arn == "r".to_string() + &id);
                    assert!(param.state_name == "s".to_string() + &id);
                    assert!(param.production_tag_key == "k".to_string() + &id);
                    assert!(param.production_tag_value == "v".to_string() + &id);
                },
                _ => {
                    panic!("unexpected param.id={}", param.id);
                }
            }
        }
        // for i in 1..=2 {
        //     let id = i.to_string();
        //     let param = &params[i - 1];
        //     println!("result[{}] param={:?}", &id, param);
        //     assert!(param.id == id);
        //     assert!(param.role_arn == "r".to_string() + &id);
        //     assert!(param.state_name == "s".to_string() + &id);
        //     assert!(param.production_tag_key == "k".to_string() + &id);
        //     assert!(param.production_tag_value == "v".to_string() + &id);
        // }
    }
}

fn get_suffix(s: String, prefix: String) -> Option<String> {
    let len = prefix.len();
    if s.len() <= len {
        return None;
    }
    if s.starts_with(&prefix) == false {
        return None;
    }
    Some(s[len..].to_string())
}

#[cfg(test)]
mod test_function {
    use super::*;

    #[test]
    fn get_suffix_ok() {
        let s = "test123".to_string();
        let prefix = "test".to_string();
        let suffix = get_suffix(s, prefix);
        assert!(suffix.unwrap() == "123");
    }

    #[test]
    fn get_suffix_no_suffix() {
        let s = "test123".to_string();
        let prefix = "test123".to_string();
        let suffix = get_suffix(s, prefix);
        assert!(suffix.is_none());
    }

    #[test]
    fn get_suffix_empty_string() {
        let s = "".to_string();
        let prefix = "test".to_string();
        let suffix = get_suffix(s, prefix);
        assert!(suffix.is_none());
    }

    #[test]
    fn get_suffix_empty_prefix() {
        let s = "test123".to_string();
        let prefix = "".to_string();
        let suffix = get_suffix(s, prefix);
        assert!(suffix.unwrap() == "test123");
    }

    #[test]
    fn get_suffix_too_long_prefix() {
        let s = "test123".to_string();
        let prefix = "test1234".to_string();
        let suffix = get_suffix(s, prefix);
        assert!(suffix.is_none());
    }

    #[test]
    fn get_suffix_prefix_does_not_match() {
        let s = "test123".to_string();
        let prefix = "x".to_string();
        let suffix = get_suffix(s, prefix);
        assert!(suffix.is_none());
    }
}