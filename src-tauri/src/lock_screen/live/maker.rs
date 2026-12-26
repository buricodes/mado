use super::{
    queue::{Stopped, is_newest},
    system::inside_app,
};
use crate::lock_screen::Lock;
use serde_json::{Value, json};
use std::{
    cmp::Reverse,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::Duration,
};

const LONGEST_SIDE: f64 = 3840.0;
const KEPT: usize = 12;
const LOOK_AGAIN: Duration = Duration::from_millis(40);

#[derive(Clone, Copy, PartialEq)]
pub enum Ending {
    Video,
    Still,
}

impl Ending {
    fn text(self) -> &'static str {
        if self == Ending::Video { "mov" } else { "jpg" }
    }
}

fn program() -> io::Result<PathBuf> {
    let bundled = inside_app("Helpers/mado-maker")?;
    if cfg!(debug_assertions) && !bundled.exists() {
        return Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("target/lockscreen/mado-maker"));
    }
    Ok(bundled)
}

fn job_for(lock: &Lock) -> Value {
    let (clip, display) = (&lock.clip, &lock.display);
    let shrink = (LONGEST_SIDE / (display.w.max(display.h) * display.scale)).min(1.0);
    let even = |side: f64| (side * display.scale * shrink / 2.0).round() * 2.0;
    json!({
        "file": clip.file,
        "still": clip.still,
        "isVideo": clip.is_video,
        "start": clip.start,
        "end": clip.end,
        "movement": clip.movement,
        "width": even(display.w),
        "height": even(display.h),
        "scale": display.scale * shrink,
        "place": clip.place,
    })
}

pub fn make(folder: &Path, lock: &Lock, ending: Ending, ticket: u64) -> Result<PathBuf, Stopped> {
    let mut job = job_for(lock);
    let made = folder.join("made");
    fs::create_dir_all(&made)?;
    let file = made.join(format!("{}.{}", fingerprint(job.to_string()), ending.text()));
    let is_ready = file.exists() && (ending == Ending::Still || facts(&file).is_ok());
    if is_ready {
        return Ok(file);
    }
    let draft = made.join(format!("draft-{ticket}.{}", ending.text()));
    discard(&draft)?;
    job["out"] = json!(draft);
    match run(Command::new(program()?).arg(job.to_string()), ticket) {
        Ok(said) if ending == Ending::Video => fs::write(file.with_extension("json"), said)?,
        Ok(_) => {}
        Err(problem) => {
            discard(&draft)?;
            return Err(problem);
        }
    }
    fs::rename(draft, &file)?;
    Ok(file)
}

fn run(command: &mut Command, ticket: u64) -> Result<String, Stopped> {
    let mut helper = command.stdout(Stdio::piped()).spawn()?;
    loop {
        if let Some(end) = helper.try_wait()? {
            let mut said = String::new();
            if let Some(mut out) = helper.stdout.take() {
                out.read_to_string(&mut said)?;
            }
            return if end.success() { Ok(said) } else { Err(Stopped::Failed(format!("the helper stopped: {end}"))) };
        }
        if !is_newest(ticket) {
            helper.kill()?;
            helper.wait()?;
            return Err(Stopped::Replaced);
        }
        thread::sleep(LOOK_AGAIN);
    }
}

pub fn facts(video: &Path) -> io::Result<Value> {
    Ok(serde_json::from_slice(&fs::read(video.with_extension("json"))?)?)
}

pub fn fingerprint(of: impl Hash) -> String {
    let mut hasher = DefaultHasher::new();
    of.hash(&mut hasher);
    format!("{:016X}", hasher.finish())
}

fn discard(file: &Path) -> io::Result<()> {
    if file.exists() { fs::remove_file(file) } else { Ok(()) }
}

pub fn tidy(folder: &Path, ending: Ending, used: &[(String, PathBuf)]) -> io::Result<()> {
    let made = folder.join("made");
    if !made.exists() {
        return Ok(());
    }
    let mut unused: Vec<PathBuf> = fs::read_dir(made)?
        .flatten()
        .map(|entry| entry.path())
        .filter(|file| file.extension().is_some_and(|e| e == ending.text()) && !used.iter().any(|(_, u)| u == file))
        .collect();
    unused.sort_by_key(|file| Reverse(fs::metadata(file).and_then(|m| m.modified()).ok()));
    for old in unused.iter().skip(KEPT) {
        discard(old)?;
        discard(&old.with_extension("json"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidying_keeps_what_is_used_and_the_newest_few() {
        let folder = std::env::temp_dir().join(format!("mado-tidy-{}", std::process::id()));
        let made = folder.join("made");
        fs::create_dir_all(&made).unwrap();
        for n in 0..KEPT + 3 {
            fs::write(made.join(format!("{n}.mov")), "x").unwrap();
            thread::sleep(Duration::from_millis(5));
        }
        tidy(&folder, Ending::Video, &[("left".into(), made.join("0.mov"))]).unwrap();
        let left = |n: usize| made.join(format!("{n}.mov")).exists();
        assert!(left(0) && !left(1) && !left(2) && left(3));
        fs::remove_dir_all(folder).unwrap();
    }
}
