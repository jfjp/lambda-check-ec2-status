use std::sync::Arc;
use std::collections::HashMap;
use aws_config::default_provider::credentials::default_provider;
use aws_config::meta::region::RegionProviderChain;
use aws_config::sts::AssumeRoleProvider;
use aws_sdk_ec2::model::Filter;
use aws_types::credentials::ProvideCredentials;
use aws_types::region::Region;
use tokio;
use aws_sdk_ec2;
use aws_sdk_sts;
use aws_smithy_types::date_time::DateTime;
use chrono::{NaiveDateTime, FixedOffset, TimeZone};

use serde_json::Value;
use lambda_runtime::{handler_fn, Context, Error};
use aws_lambda_events::event::sns::SnsEvent;

use auth_cognito;
use request_apigateway;

mod parameter;
mod message;

pub const ROLE_ARN: &str = "ROLE_ARN";
pub const STATE_NAMES: &str =  "STATE_NAMES";
pub const EXCLUDE_TAG_NAME: &str = "EXCLUDE_TAG_NAME";
pub const EXCLUDE_TAG_VALUE: &str = "EXCLUDE_TAG_VALUE";
pub const AUTH_PARAM_NAME: &str = "AUTH_PARAM_NAME";
pub const POST_MESSAGE_API_URL: &str = "POST_MESSAGE_API_URL";
pub const ROOM_ID_KEY: &str = "ROOM_ID";

async fn assume_role(role_arn: &str) -> AssumeRoleProvider { // AssumeRoleProvider {
    let default_provider = default_provider().await;
    let default_provider = Arc::new(default_provider) as Arc<dyn ProvideCredentials + 'static>;
    let credentials_provider = AssumeRoleProvider::builder(role_arn).region(Region::from_static("aws-global")).build(default_provider);
    credentials_provider
}

fn convert_date_time(launch_time: Option<DateTime>) -> String {
    match launch_time {
        Some(dt) => get_datetime_str(dt, 9),
        None => "none".to_string()
    }
}


#[tokio::main]
async fn main() -> Result<(), Error> {
    let role_arn = std::env::var(ROLE_ARN).unwrap();
    let state_names = std::env::var(STATE_NAMES).unwrap_or("running".to_string());
    let tag_name = std::env::var(EXCLUDE_TAG_NAME).unwrap();
    let tag_value = std::env::var(EXCLUDE_TAG_VALUE).unwrap();
    let auth_param_name = std::env::var(AUTH_PARAM_NAME).unwrap();
    let api_url = std::env::var(POST_MESSAGE_API_URL).unwrap();
    let room_id = std::env::var(ROOM_ID_KEY).unwrap();
    let room_id = "39768401".to_string();
    let input = parameter::input::Input {
        room_id: Some(room_id),
        role_arn: role_arn.clone(),
        state_names: state_names.clone(),
        target_tag_name: tag_name.clone(),
        target_tag_value: tag_value.clone(),
        auth_param_name: auth_param_name.clone(),
        api_url: api_url.clone(),
    };
    let message = handler(&input).await?;
    println!("body={}", message.into_notify_message());
    match send_message(message, input).await {
        Ok(_) => Ok(()),
        Err(err) => Err(err),
    }

    // let func = handler_fn(sns_handler);
    // lambda_runtime::run(func).await?;
    // Ok(())
}

async fn sns_handler(event: SnsEvent, _: Context) -> Result<Value, Error> {
    let record = event.records.get(0).unwrap();
    let sns = &record.sns;
    let message = sns.message.as_deref().unwrap();
    println!("message={}", message.to_string().replace("\n", ""));
    let mut input: parameter::input::Input = serde_json::from_str(message).unwrap();
    // let auth_param_name = 
    input.auth_param_name(std::env::var(AUTH_PARAM_NAME).unwrap());
    input.api_url = std::env::var(POST_MESSAGE_API_URL).unwrap();
    let default_room_id = std::env::var(ROOM_ID_KEY).unwrap();
    if input.room_id.is_none() {
        input.room_id = Some(default_room_id);
    }
    let input: parameter::input::Input = input;
    let message = handler(&input).await.unwrap();
    println!("body={}", message.into_notify_message());
    match send_message(message, input).await {
        Ok(_) => Ok(serde_json::json!({"code": 200, "body": "ok"})),
        Err(err) => Err(err),
    }
}

async fn handler(input: &parameter::input::Input) -> Result<message::Message, Error> {
    let map: HashMap<String, String> = HashMap::<String, String>::from(input);
    let param  = parameter::Parameter::from(map);
    let role_arn = &param.role_arn;
    let credentials_provider = assume_role(&role_arn).await;
    let region_provider = RegionProviderChain::default_provider().or_else("us-east-1");
    let shared_config = aws_config::from_env()
        // just to get regions from ec2 service
        .region(region_provider)
        .credentials_provider(credentials_provider)
        .load()
        .await;

    let account = get_account(&shared_config).await;

    let mut handles = vec![];
    let regions = get_regions(&shared_config).await;
    for region in regions {
        let temp_region = region.clone();
        let region_name = temp_region.region_name;
        let ec2_client = create_ec2_client(&shared_config, region);
        let temp_param = param.clone();
        handles.push(tokio::spawn(async {
            #[cfg(debug_assertions)]
            println!("region={}", region_name.unwrap());
            let r = get_target_instances(ec2_client, temp_param).await;
            r
        }));
    }
    let mut instances: Vec<aws_sdk_ec2::model::Instance> = vec![];
    let results = futures::future::join_all(handles).await;
    for result in results {
        result.unwrap().into_iter().for_each(|r| instances.push(r));
    }
    let mut message = message::Message::new()
                            .room_id(param.room_id)
                            .account_id(Some(&account));
    for instance in instances {
        println!("Account: {}", account);
        println!("Instance ID: {}", &instance.instance_id.unwrap());
        // println!("State:       {:?}", instance.state.unwrap().name.unwrap());
        let mut instance_info_builder = message::InstanceInfoBuilder::default()
            .state(instance.state.unwrap().name.unwrap().as_str())
            .launch_time(instance.launch_time.unwrap())
            ;
        let tags = instance.tags.unwrap_or_default();
        tags.into_iter()
            .filter(|tag| tag.key.is_some())
            .for_each(|tag| {
                if tag.key.as_ref().unwrap().eq_ignore_ascii_case("user") {
                    instance_info_builder.user(tag.value.unwrap());
                } else if tag.key.as_ref().unwrap().eq_ignore_ascii_case("name") {
                    instance_info_builder.name(tag.value.unwrap());
                }});
        let instance_info = instance_info_builder.build();
        println!("LaunchTime: {}", message::format(instance_info.local_launch_datetime()));
        println!("instance_info={:?}", instance_info);
        
        message.add_instance_info(instance_info);
        // for tag in tags {
        //     println!("tag {}={}", tag.key().unwrap_or_default(), tag.value().unwrap_or_default());
        // }
        println!();
    }
    println!("message={:?}", message);
    println!("---- end ----");
    Ok(message)
}

async fn send_message(message: message::Message, input: parameter::input::Input) -> Result<Value, Error> {
    let msg_body = message.into_notify_message();
    let id_token = auth_cognito::id_token_with_regoin(input.auth_param_name, "ap-northeast-1".to_string()).await?;
    let payload = request_apigateway::Payload::new(input.room_id.unwrap(), msg_body);

    match request_apigateway::request(input.api_url, payload, id_token).await {
        Ok(v) => Ok(v),
        Err(e) => { println!("error={}", e); Err(e) }
    }

}

async fn get_account(shared_config: &aws_config::Config) -> String {
    let client = aws_sdk_sts::Client::new(&shared_config);
    let resp = client.get_caller_identity().send().await.unwrap();
    resp.account.unwrap()
}

fn get_datetime_str(date_time: aws_smithy_types::date_time::DateTime, offset_hour: i32) -> String {
    let epoch_seconds = date_time.secs();
    let dt = NaiveDateTime::from_timestamp(epoch_seconds, 0);
    let dt = FixedOffset::east(offset_hour * 60 * 60).from_utc_datetime(&dt);
    dt.format("%a %b %d %H:%M:%S %z %Y").to_string()
}

async fn get_regions(shared_config: &aws_config::Config) -> Vec<aws_sdk_ec2::model::Region> {
    let ec2 = aws_sdk_ec2::Client::new(&shared_config);
    let regions_resp = ec2.describe_regions().all_regions(false).send().await.unwrap();
    regions_resp.regions.unwrap_or_default()
}

fn to_aws_region(ec2_region: aws_sdk_ec2::model::Region) -> aws_types::region::Region {
    let region_name = ec2_region.region_name.unwrap_or_default();
    let region_name = region_name.clone();
    Region::new(region_name)
}

fn filter_tags(tags: Vec<aws_sdk_ec2::model::Tag>) -> Option<Vec<aws_sdk_ec2::model::Tag>> {
    let result: Vec<aws_sdk_ec2::model::Tag> = tags.into_iter()
        .filter(|tag| tag.key.is_some())
        .filter(|tag| tag.key.as_ref().unwrap().eq_ignore_ascii_case("user")
                            || tag.key.as_ref().unwrap().eq_ignore_ascii_case("name"))
        .collect();
    if result.is_empty() {
        return None;
    }
    return Some(result)
}

fn create_ec2_client(shared_config: &aws_config::Config, ec2_region: aws_sdk_ec2::model::Region) -> aws_sdk_ec2::Client {
    let region = to_aws_region(ec2_region);
    let config = aws_sdk_ec2::config::Builder::from(shared_config).region(Region::from(region)).build();
    aws_sdk_ec2::Client::from_conf(config)
}
///
/// state_names comma separated instance-state-name
/// 
async fn get_ec2_instances(ec2_client: aws_sdk_ec2::Client, state_names: &String) -> Result<Vec<aws_sdk_ec2::model::Instance>, Box<dyn std::error::Error>> {
    let resp = ec2_client.describe_instances()
        .filters(Filter::builder().name("instance-state-name").values(state_names).build() )
        .send().await.unwrap();
    let mut result = vec![];
    if resp.reservations().unwrap_or_default().is_empty() {
        #[cfg(debug_assertions)]
        println!("no instance");
    } else {
        for reservation in resp.reservations.unwrap_or_default() {
            for instance in reservation.instances.unwrap_or_default() {
                result.push(instance);
            }
        }
    }
    Ok(result)
}

async fn get_target_instances(ec2_client: aws_sdk_ec2::Client, param: parameter::Parameter) -> Vec<aws_sdk_ec2::model::Instance> {
    let state_names = &param.state_name;
    let production_tag_key = &param.production_tag_key;
    let production_tag_value = &param.production_tag_value;
    let instances = get_ec2_instances(ec2_client, &state_names).await.unwrap();
    filter_instances(instances, &production_tag_key, &production_tag_value)
}

fn filter_instances(instances: Vec<aws_sdk_ec2::model::Instance>, production_tag_key: &str, production_tag_value: &str) -> Vec<aws_sdk_ec2::model::Instance> {
    if instances.is_empty() {
        return vec![];
    }
    let mut result = vec![];
    for instance in instances {
        if instance.tags.is_none() {
            continue;
        }
        let tags = instance.tags.as_ref().unwrap();
        let tags: Vec<&aws_sdk_ec2::model::Tag> = tags.into_iter().filter(|tag| tag.key.is_some())
            .filter(|tag| tag.key.as_ref().unwrap().eq_ignore_ascii_case(production_tag_key)
                                && tag.value.as_ref().unwrap().eq_ignore_ascii_case(production_tag_value))
            .collect();
        if tags.is_empty() == false {
            // production instance
            continue;
        }
        result.push(instance);
    }
    result
}