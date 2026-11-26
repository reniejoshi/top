use sysinfo::System;

pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory: u64,
}

pub struct SystemInfo {
    pub cpu_usage: f32,
    pub used_memory: f32,
    pub total_memory: f32,
    pub processes: Vec<ProcessInfo>,
}

pub struct Collector {
    sys: System,
}

impl Collector {
    pub fn new() -> Self {
        todo!()
    }

    pub fn collect(&mut self) -> SystemInfo {
        todo!()
    }
}
