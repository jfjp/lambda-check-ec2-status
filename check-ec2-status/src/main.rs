use std::sync::Arc;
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
use futures;

async fn assume_role(role_arn: &str) -> AssumeRoleProvider {
    let default_provider = Arc::new(default_provider().await) as Arc<dyn ProvideCredentials + 'static>;
    let credentials_provider = AssumeRoleProvider::builder(role_arn).region(Region::from_static("aws-global")).build(default_provider);
    credentials_provider
}

fn convert_date_time(launch_time: Option<DateTime>) -> String {
    match launch_time {
        Some(dt) => get_datetime_str(dt, 9),
        None => "none".to_string()
    }
}

#[derive(Default, Debug, Clone)]
struct Parameter {
    #[warn(dead_code)]
    id: String,
    role_arn: String,
    state_name: String,
    production_tag_key: String,
    production_tag_value: String
}

#[derive(Default)]
struct ParameterBuilder {
    id: String,
    role_arn: String,
    state_name: String,
    production_tag_key: String,
    production_tag_value: String
}

impl ParameterBuilder {
    fn new() -> Self {
        ParameterBuilder::default()
    }
    fn state_name(mut self, input: String) -> Self {
        self.state_name = input;
        self
    }
    fn production_tag_key(mut self, input: String) -> Self {
        self.production_tag_key = input;
        self
    }
    fn production_tag_value(mut self, input: String) -> Self {
        self.production_tag_value = input;
        self
    }
    fn create(mut self, id: String, role_arn: String) -> Parameter {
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

impl Parameter {
    fn builder() -> ParameterBuilder {
        ParameterBuilder::new()
    }
}

fn get_suffix(s: String, prefix: String) -> Option<String> {
    let len = prefix.len();
    if s.len() < len {
        return None;
    }
    Some(s[len..].to_string())
}

#[tokio::main]
async fn main() {
    const ROLE_ARN_KEY_PREFIX: &str = "ROLE_ARN_";
    let role_arns: Vec<(String, String)> = std::env::vars().filter(|(key, _)| key.starts_with(&ROLE_ARN_KEY_PREFIX)).collect();
    let mut params: Vec<Parameter>  = vec![];
    for arn in role_arns {
        let id = get_suffix(arn.0, ROLE_ARN_KEY_PREFIX.to_string()).unwrap_or("".to_string());
        let role_arn = arn.1;
        let state_names = std::env::var(format!("{}{}", "STATE_NAMES_", id)).unwrap_or("running".to_string());
        let production_tag_key = std::env::var(format!("{}{}", "PRODUCTION_TAG_KEY_", id)).unwrap_or("Environment".to_string());
        let production_tag_value = std::env::var(format!("{}{}", "PRODUCTION_TAG_VALUE_", id)).unwrap_or("production".to_string());
        let param = Parameter::builder()
                    .state_name(state_names)
                    .production_tag_key(production_tag_key)
                    .production_tag_value(production_tag_value)
                    .create(id, role_arn);

        println!("param={:?}", param);
        params.push(param);
    }
    // let role_arn = std::env::var("ROLE_ARN_1").unwrap();
    // let state_names = std::env::var("STATE_NAMES").unwrap_or("running".to_string());
    // let production_tag_key = std::env::var("PRODUCTION_TAG_KEY").unwrap_or("Environment".to_string());
    // let production_tag_value = std::env::var("PRODUCTION_TAG_VALUE").unwrap_or("production".to_string());
    for param in params {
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
        for instance in instances {
            println!("Account: {}", account);
            println!("Instance ID: {}", instance.instance_id.unwrap());
            println!("State:       {:?}", instance.state.unwrap().name.unwrap());
            println!("LaunchTime: {}", convert_date_time(instance.launch_time));
            let tags = instance.tags.unwrap_or_default();
            let target_tags = collect_tags_to_report(tags);
            match target_tags.len() {
                0 => println!("no target tags"),
                _ => {
                    for target_tag in target_tags {
                        println!("{}={}", target_tag.key.unwrap_or("no key".to_string()), target_tag.value.unwrap_or("no value".to_string()));
                    }
                }
            };
            // println!("user={}", user);
            // for tag in tags {
            //     println!("tag {}={}", tag.key().unwrap_or_default(), tag.value().unwrap_or_default());
            // }
            println!();
        }
    }
    println!("---- end ----");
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

fn collect_tags_to_report(tags: Vec<aws_sdk_ec2::model::Tag>) -> Vec<aws_sdk_ec2::model::Tag> {
    tags.into_iter()
        .filter(|tag| tag.key.is_some())
        .filter(|tag| tag.key.as_ref().unwrap().eq_ignore_ascii_case("user")
                            || tag.key.as_ref().unwrap().eq_ignore_ascii_case("name"))
        .collect()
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

async fn get_target_instances(ec2_client: aws_sdk_ec2::Client, param: Parameter) -> Vec<aws_sdk_ec2::model::Instance> {
    let state_names = &param.state_name;
    let production_tag_key = &param.production_tag_key;
    let production_tag_value = &param.production_tag_value;
    // let region = to_aws_region(ec2_region);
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