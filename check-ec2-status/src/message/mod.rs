use aws_smithy_types::date_time::DateTime;
use chrono::{NaiveDateTime, FixedOffset, TimeZone};

#[derive(Debug)]
pub struct Message {
    room_id: Option<String>,
    account_id: Option<String>,
    instances: Vec<InstanceInfo>,
}

#[derive(Debug)]
pub struct InstanceInfo {
    name: Option<String>,
    state: Option<String>,
    launch_time: Option<DateTime>,
    user: Option<String>,
}

impl Message {
    pub fn new() -> Message {
        Message {
            room_id: None,
            account_id: None,
            instances: vec![],
        }
    }

    pub fn account_id(mut self, account_id: Option<impl Into<String>>) -> Self {
        self.account_id = match account_id {
            Some(account_id) => Some(account_id.into()),
            None => None
        };
        self
    }

    pub fn room_id(mut self, room_id: Option<impl Into<String>>) -> Self {
        self.room_id = match room_id {
            Some(room_id) => Some(room_id.into()),
            None => None
        };
        self
    }

    pub fn add_instance_info(&mut self, instance_info: InstanceInfo) -> &Self {
        self.instances.push(instance_info);
        self
    }
    
    pub fn into_notify_message(&self) -> String {
        let mut msg = String::from(r#"稼働中のテストサーバーがあります。確認の上、不要な場合は削除をお願いします。
        サーバー名             ユーザー名  起動日時
"#);
        if self.account_id.is_some() {
            msg += format!("アカウトID: {}\n", self.account_id.as_ref().unwrap()).as_str();
        }
        for instance in &self.instances {
            let dt = instance.local_launch_datetime();
            let launch_datetime = format(dt);
            msg += format!("    {instance_name}             {user_name}  {launch_datetime}\n",
                    instance_name = instance.name.as_ref().unwrap_or(&"no name".to_string()),
                    user_name = instance.user.as_ref().unwrap_or(&"no user name".to_string()),
                    launch_datetime = launch_datetime
                ).as_str();
        }
        msg
    }
}

impl InstanceInfo {

    pub fn local_launch_datetime(&self) -> Option<chrono::DateTime<FixedOffset>> {
        match self.launch_time {
            Some(date_time) => {
                let offset_hour = 9;
                let epoch_seconds = date_time.secs();
                let dt = NaiveDateTime::from_timestamp(epoch_seconds, 0);
                let dt = FixedOffset::east(offset_hour * 60 * 60).from_utc_datetime(&dt);
                Some(dt)
            },
            None => None
        }
    }

}

pub fn format(date_time: Option<chrono::DateTime<FixedOffset>>) -> String {
    match date_time {
        Some(dt) => dt.format("%a %b %d %H:%M:%S %z %Y").to_string(),
        None => "none".to_string()
    }
}

#[derive(Default, Debug, Clone)]
pub struct InstanceInfoBuilder {
    name: Option<String>,
    state: Option<String>,
    launch_time: Option<DateTime>,
    user: Option<String>,
}

impl InstanceInfoBuilder {
    // pub fn new() -> InstanceInfoBuilder {
    //     InstanceInfoBuilder {}
    // }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = Some(state.into());
        self
    }

    pub fn launch_time(mut self, launch_time: DateTime) -> Self {
        self.launch_time = Some(launch_time.into());
        self
    }

    pub fn user(mut self, user: impl Into<String>) -> Self {
        self.user = Some(user.into());
        self
    }

    pub fn build(&self) -> InstanceInfo {
        InstanceInfo {
            name: self.name.clone(),
            state: self.state.clone(),
            launch_time: self.launch_time.clone(),
            user: self.user.clone()
        }
    }
}
