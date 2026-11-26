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
        let mut sys = System::new_all().expect("System info initialization failed :(");
        sys.refresh_all();
        Self { sys }
    }

    pub fn collect(&mut self) -> SystemInfo {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.sys
            .refresh_processes(sysinfo::ProcessesToUpdate::All, true);

        let cpu_usage = self.sys.global_cpu_usage();
        let used_memory = self.sys.used_memory() as f32 / 1_073_741_824.0;
        let total_memory = self.sys.total_memory() as f32 / 1_073_741_824.0;

        let mut processes: Vec<ProcessInfo> = self
            .sys
            .processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string_lossy().into_owned(),
                cpu_usage: process.cpu_usage(),
                memory: process.memory() / 1_048_576,
            })
            .collect();

        processes.sort_by(|a, b| b.cpu_usage.total_cmp(&a.cpu_usage));
        SystemInfo {
            cpu_usage,
            used_memory,
            total_memory,
            processes,
        }
    }
}
