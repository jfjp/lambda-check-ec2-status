use aws_smithy_types::date_time::DateTime;

#[derive(Debug)]
pub struct Message {
    room_id: String,
    account_id: String,
    instances: Vec<InstanceInfo>,
}

#[derive(Debug)]
pub struct InstanceInfo {
    name: String,
    state: String,
    launch_time: Option<DateTime>,
    user: String,
}

impl Message {
    pub fn new(room_id: impl Into<String>, account_id: impl Into<String>) -> Message {
        Message {
            room_id: room_id.into(),
            account_id: account_id.into(),
            instances: vec![],
        }
    }

    pub fn add_instance_info(&mut self, instance_info: InstanceInfo) -> &Self {
        self.instances.push(instance_info);
        self
    }
}

#[derive(Default, Debug, Clone)]
pub struct InstanceInfoBuilder {
    name: String,
    state: String,
    launch_time: Option<DateTime>,
    user: String,
}

impl InstanceInfoBuilder {
    // pub fn new() -> InstanceInfoBuilder {
    //     InstanceInfoBuilder {}
    // }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = state.into();
        self
    }

    pub fn launch_time(mut self, launch_time: DateTime) -> Self {
        self.launch_time = Some(launch_time.into());
        self
    }

    pub fn user(mut self, user: impl Into<String>) -> Self {
        self.user = user.into();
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
