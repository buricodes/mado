use std::{
    fmt, io,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
};

static NEWEST: AtomicU64 = AtomicU64::new(0);
static AT_WORK: Mutex<()> = Mutex::new(());

#[derive(Debug)]
pub enum Stopped {
    Replaced,
    Failed(String),
}

impl fmt::Display for Stopped {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Stopped::Replaced => f.write_str("something newer was chosen"),
            Stopped::Failed(why) => f.write_str(why),
        }
    }
}

impl From<io::Error> for Stopped {
    fn from(problem: io::Error) -> Self {
        Stopped::Failed(problem.to_string())
    }
}

pub fn is_newest(ticket: u64) -> bool {
    NEWEST.load(Ordering::Relaxed) == ticket
}

pub fn work(job: impl FnOnce(u64) + Send + 'static) {
    let ticket = NEWEST.fetch_add(1, Ordering::Relaxed) + 1;
    thread::spawn(move || {
        let _one_at_a_time = AT_WORK.lock().unwrap_or_else(|e| e.into_inner());
        if is_newest(ticket) {
            job(ticket)
        }
    });
}
