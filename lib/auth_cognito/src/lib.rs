use aws_types::region::Region;
use aws_sdk_ssm::Client as Ssm53Client;
use lambda_runtime::Error;
use reqwest;
use serde_json::Value;

struct AuthConfig {
    client_id: String,
    username: String,
    password: String,
}

async fn get_parameter_from_ssm(name: String, region: Option<String>) -> Result<String, Error> {
    let config_loader = aws_config::from_env();
    let config = if region.is_some() {// .load().await;
        config_loader.region(Region::new(region.unwrap()))
    } else {
        config_loader
    }.load().await;
    let with_decryption = true;
    let client = Ssm53Client::new(&config);
    let resp = client
        .get_parameter()
        .name(name)
        .with_decryption(with_decryption)
        .send()
        .await?;

    let parameter = resp.parameter.unwrap().value.unwrap();
    Ok(parameter)
}

fn get_auth_param(
    param: String,
) -> Result<AuthConfig, Box<dyn std::error::Error + Send + Sync + 'static>> {
    let params: Vec<&str> = param.split(",").collect();
    if params.len() < 3 {
        return Err(Box::from("invalid auth param"));
    }
    Ok(AuthConfig {
        client_id: params[0].to_string(),
        username: params[1].to_string(),
        password: params[2].to_string(),
    })
}

async fn get_id_token(auth_config: &AuthConfig) -> Result<String, Error> {
    let cognito_payload = serde_json::json!({
        "AuthFlow": "USER_PASSWORD_AUTH",
        "ClientId": auth_config.client_id,
        "AuthParameters": {
            "USERNAME": auth_config.username,
            "PASSWORD": auth_config.password
        }
    });
    let cognito_url = "https://cognito-idp.ap-northeast-1.amazonaws.com/";
    let client = reqwest::Client::new();
    let response = client
        .post(cognito_url)
        .header("Content-Type", "application/x-amz-json-1.1")
        .header(
            "X-Amz-Target",
            "AWSCognitoIdentityProviderService.InitiateAuth",
        )
        .body(cognito_payload.to_string())
        .send()
        .await?;
    let text = response.text().await?;
    let body: Value = serde_json::from_str(text.as_str()).unwrap();
    let id_token = body["AuthenticationResult"]["IdToken"].as_str().unwrap();
    Ok(id_token.to_string())
}

pub async fn id_token(name: String) -> Result<String, Error> {
    let auth_param = get_parameter_from_ssm(name, None).await?;
    let auth_config = get_auth_param(auth_param)?;
    let id_token = get_id_token(&auth_config).await?;
    Ok(id_token)
}

pub async fn id_token_with_regoin(name: String, region: String) -> Result<String, Error> {
    let auth_param = get_parameter_from_ssm(name, Some(region)).await?;
    let auth_config = get_auth_param(auth_param)?;
    let id_token = get_id_token(&auth_config).await?;
    Ok(id_token)
}

#[cfg(test)]
mod auth_tests {
    use super::*;

    #[tokio::test]
    async fn get_parameter_from_ssm_ng() {
        let name = "/dev/sample/secure_string".to_string();
        let parameter = get_parameter_from_ssm(name, None).await;
        assert_eq!(parameter.is_err(), true)
    }

    #[tokio::test]
    async fn get_parameter_from_ssm_with_region_ok() {
        let name = "/dev/sample/secure_string".to_string();
        std::env::set_var("AWS_REGION", "us-east-1");
        let parameter = get_parameter_from_ssm(name, Some("ap-northeast-1".to_string())).await;
        let parameter = parameter.unwrap();
        assert_eq!(parameter, "test,abc,123");
    }

    #[tokio::test]
    async fn get_parameter_from_ssm_no_sach_name() {
        let name = "/dev/sample/wrong_name".to_string();
        let parameter = get_parameter_from_ssm(name, None).await;
        assert_eq!(parameter.is_err(), true)
    }

    #[test]
    fn get_auth_param_ok() {
        let param = "abc,def,123";
        let auth_config = get_auth_param(param.to_string()).unwrap();
        assert_eq!(auth_config.client_id, "abc");
        assert_eq!(auth_config.username, "def");
        assert_eq!(auth_config.password, "123");
    }

    #[test]
    fn get_auth_param_ok_1() -> Result<(), Box<(dyn std::error::Error + Send + Sync + 'static)>> {
        let param = "abc,def,123";
        let auth_config = get_auth_param(param.to_string())?;
        assert_eq!(auth_config.client_id, "abc");
        assert_eq!(auth_config.username, "def");
        assert_eq!(auth_config.password, "123");
        Ok(())
    }

    #[test]
    fn get_auth_param_partial_empty_ok() {
        let param = ",def,123";
        let auth_config = get_auth_param(param.to_string()).unwrap();
        assert_eq!(auth_config.client_id, "");
        assert_eq!(auth_config.username, "def");
        assert_eq!(auth_config.password, "123");
    }

    #[test]
    fn get_auth_param_partial_2nd_empty_ok() {
        let param = "abc,,123";
        let auth_config = get_auth_param(param.to_string()).unwrap();
        assert_eq!(auth_config.client_id, "abc");
        assert_eq!(auth_config.username, "");
        assert_eq!(auth_config.password, "123");
    }

    #[test]
    fn get_auth_param_partial_3nd_empty_ok() {
        let param = "abc,def,";
        let auth_config = get_auth_param(param.to_string()).unwrap();
        assert_eq!(auth_config.client_id, "abc");
        assert_eq!(auth_config.username, "def");
        assert_eq!(auth_config.password, "");
    }

    #[test]
    fn get_auth_param_empty_ok() {
        let param = "";
        let auth_config = get_auth_param(param.to_string());
        assert_eq!(auth_config.is_err(), true);
    }

    #[test]
    fn get_auth_param_test() {
        let param = "".to_string();
        let s = param.split(",");
        let c: Vec<&str> = s.collect();
        assert_eq!(c.len(), 1);
        assert_eq!(c.get(0).unwrap(), &"");
    }

    // #[tokio::test]
    // async fn get_id_token_ok() {
    //     let auth_config = AuthConfig {
    //         client_id: "".to_string(),
    //         username: "".to_string(),
    //         password: "".to_string(),
    //     };

    //     let id_token = get_id_token(&auth_config).await;
    //     assert_eq!(id_token.is_err(), false);
    //     assert_eq!(id_token.unwrap(), "".to_string());
    // }
}
