use std::{thread, time::Duration};

pub trait ProcessTrait {
    fn name(&self) -> &str;
    fn duration(&self) -> u64;
}

pub struct Process {
    name: String,
    duration: u64,
}

impl Process {
    pub fn new(name: String, duration: u64) -> Self {
        Self { name, duration }
    }
}

impl ProcessTrait for Process {
    fn name(&self) -> &str {
        &self.name
    }

    fn duration(&self) -> u64 {
        self.duration
    }
}

pub trait WorkerTrait {
    fn run(&self, duration: u64);
}

pub struct ProcessWithWorker {
    process: Process,
    worker: Box<dyn Fn(u64)>,
}

impl ProcessWithWorker {

    pub fn new(process: Process) -> Self {
        Self { process, worker: Box::new(|duration| {
            thread::spawn(move || {
                let mut d = duration;
                let s : u64 = 100;
                while d > 0 {
                    thread::sleep(Duration::from_millis(s));
                    d -= s;
                }
            }).join().unwrap()
        })}
    }

    pub fn run(&self) {
        (self.worker)(self.process.duration);
    }

}

impl ProcessTrait for ProcessWithWorker {

    fn name(&self) -> &str {
        &self.process.name
    }

    fn duration(&self) -> u64 {
        self.process.duration
    }
}
