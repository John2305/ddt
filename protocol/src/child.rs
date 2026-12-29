use super::*;
use std::{
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::Duration,
};

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Bot {
    pub name: String,
    pub command: String,
    pub author: String,
    pub version: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(skip)]
    pub dir: PathBuf,
}
pub fn discover() -> Vec<Bot> {
    let (bots, errors) = discover_with_errors();
    for error in errors {
        eprintln!("{error}");
    }
    bots
}

/// Keep valid entries available when another manifest needs fixing.
pub fn discover_with_errors() -> (Vec<Bot>, Vec<String>) {
    discover_in(Path::new("."))
}

fn discover_in(root: &Path) -> (Vec<Bot>, Vec<String>) {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Local {
        folders: Vec<PathBuf>,
    }
    fn read_bot(dir: &Path) -> Result<Bot, String> {
        let source = fs::read_to_string(dir.join("bot.toml")).map_err(|e| e.to_string())?;
        let mut bot: Bot = toml::from_str(&source).map_err(|e| e.to_string())?;
        for (key, value) in [
            ("name", &bot.name),
            ("command", &bot.command),
            ("author", &bot.author),
            ("version", &bot.version),
        ] {
            if value.trim().is_empty() {
                return Err(format!("{key} must not be blank"));
            }
        }
        // Avoid the Windows verbatim prefix in working directories for scripts.
        bot.dir = std::path::absolute(dir).map_err(|e| e.to_string())?;
        Ok(bot)
    }
    let mut bots = Vec::new();
    let mut errors = Vec::new();
    let mut dirs = Vec::new();
    let builtins = root.join("bots");
    match fs::read_dir(&builtins) {
        Ok(entries) => {
            for entry in entries {
                match entry {
                    Ok(e) if e.path().is_dir() => dirs.push(e.path()),
                    Ok(_) => (),
                    Err(e) => errors.push(format!("{}: {e}", builtins.display())),
                }
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => errors.push(format!("{}: {e}", builtins.display())),
    }
    dirs.sort();
    let local = root.join("bots.local.toml");
    match fs::read_to_string(&local) {
        Ok(s) => match toml::from_str::<Local>(&s) {
            Ok(l) => dirs.extend(l.folders.iter().map(|dir| root.join(dir))),
            Err(e) => errors.push(format!("{}: {e}", local.display())),
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(e) => errors.push(format!("{}: {e}", local.display())),
    }
    for dir in dirs {
        match read_bot(&dir) {
            Ok(bot) if bots.iter().any(|b: &Bot| b.name == bot.name) => errors.push(format!(
                "{}: duplicate name {}",
                dir.join("bot.toml").display(),
                bot.name
            )),
            Ok(bot) => bots.push(bot),
            Err(e) => errors.push(format!("{}: {e}", dir.join("bot.toml").display())),
        }
    }
    (bots, errors)
}

#[cfg(windows)]
mod group {
    use super::*;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::{Foundation::CloseHandle, System::JobObjects::*};
    pub struct Group(isize);
    impl Group {
        pub fn bind(child: &Child) -> io::Result<Self> {
            unsafe {
                let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if h.is_null() {
                    return Err(io::Error::last_os_error());
                }
                let group = Self(h as isize);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                if SetInformationJobObject(
                    h,
                    JobObjectExtendedLimitInformation,
                    (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                    std::mem::size_of_val(&info) as u32,
                ) == 0
                    || AssignProcessToJobObject(h, child.as_raw_handle()) == 0
                {
                    return Err(io::Error::last_os_error());
                }
                Ok(group)
            }
        }
    }
    impl Drop for Group {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0 as _);
            }
        }
    }
}

struct Handshake {
    started: Arc<Mutex<Instant>>,
    limit: Duration,
    result: Receiver<io::Result<()>>,
}

impl Handshake {
    fn poll(&self, block: bool) -> io::Result<bool> {
        let left = self
            .limit
            .saturating_sub(self.started.lock().unwrap().elapsed());
        let wait = if block { left } else { Duration::ZERO };
        match self.result.recv_timeout(wait) {
            Ok(result) => result.map(|()| true),
            Err(mpsc::RecvTimeoutError::Timeout) if !block && !left.is_zero() => Ok(false),
            Err(mpsc::RecvTimeoutError::Timeout) => Err(io::Error::other("ready timeout")),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(io::Error::other("ready failed")),
        }
    }
}

struct Connection {
    tx: Sender<Value>,
    rx: Receiver<String>,
    handshake: Option<Handshake>,
}

impl Connection {
    fn open(
        mut stdin: impl Write + Send + 'static,
        mut stdout: impl BufRead + Send + 'static,
        hello: Value,
        limit: Duration,
    ) -> Self {
        let started = Arc::new(Mutex::new(Instant::now()));
        let clock = started.clone();
        let (ready, result) = mpsc::channel();
        let (send, rx) = mpsc::sync_channel(1);
        let (tx, recv) = mpsc::channel::<Value>();
        // The reader negotiates first. Stage and signal messages queue in order
        // until ready, even if the host is waiting for a keyboard player.
        thread::spawn(move || {
            let greeting = (|| -> io::Result<()> {
                writeln!(stdin, "{hello}")?;
                stdin.flush()?;
                let mut line = String::new();
                if stdout.read_line(&mut line)? == 0 {
                    return Err(io::Error::other("closed before ready"));
                }
                if clock.lock().unwrap().elapsed() > limit {
                    return Err(io::Error::other("ready timeout"));
                }
                let v = serde_json::from_str::<Value>(&line).unwrap_or(Value::Null);
                if v["type"] != "ready" || !v["name"].is_string() || !v["version"].is_string() {
                    return Err(io::Error::other("invalid ready"));
                }
                Ok(())
            })();
            let accepted = greeting.is_ok();
            if ready.send(greeting).is_err() || !accepted {
                return;
            }
            thread::spawn(move || {
                for value in recv {
                    if writeln!(stdin, "{value}")
                        .and_then(|_| stdin.flush())
                        .is_err()
                    {
                        break;
                    }
                }
            });
            for line in stdout.lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            tx,
            rx,
            handshake: Some(Handshake {
                started,
                limit,
                result,
            }),
        }
    }
    fn ready(&mut self, block: bool) -> io::Result<bool> {
        if let Some(h) = &self.handshake {
            if !h.poll(block)? {
                return Ok(false);
            }
            self.handshake = None;
        }
        Ok(true)
    }
    fn pause(&self, delta: Duration) {
        if let Some(h) = &self.handshake {
            *h.started.lock().unwrap() += delta;
        }
    }
}

pub(super) struct Process {
    child: Child,
    #[cfg(windows)]
    _group: group::Group,
    connection: Connection,
}
impl Process {
    pub fn start(bot: &Bot, log: &Path, hello: Value, ms: u64) -> io::Result<Self> {
        let local = bot.dir.join(&bot.command);
        let exe = if local.is_file() {
            local
        } else {
            let sibling = std::env::current_exe()?.with_file_name(&bot.command);
            if sibling.is_file() {
                sibling
            } else {
                PathBuf::from(&bot.command)
            }
        };
        let mut cmd = Command::new(exe);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000 | 0x00004000);
        }
        let mut child = cmd
            .current_dir(&bot.dir)
            .args(&bot.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(fs::OpenOptions::new().create(true).append(true).open(log)?)
            .spawn()?;
        #[cfg(windows)]
        let group = match group::Group::bind(&child) {
            Ok(g) => g,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
        let connection = Connection::open(
            child.stdin.take().unwrap(),
            BufReader::new(child.stdout.take().unwrap()),
            hello,
            Duration::from_millis(ms),
        );
        Ok(Self {
            child,
            connection,
            #[cfg(windows)]
            _group: group,
        })
    }
    pub fn ready(&mut self, block: bool) -> io::Result<bool> {
        self.connection.ready(block)
    }
    pub fn pause(&self, delta: Duration) {
        self.connection.pause(delta)
    }
    pub fn send(&self, v: Value) {
        let _ = self.connection.tx.send(v);
    }
    pub fn read(&self, time: Duration) -> Result<Value, mpsc::RecvTimeoutError> {
        self.connection
            .rx
            .recv_timeout(time)
            .map(|s| serde_json::from_str(&s).unwrap_or(Value::Null))
    }
    pub fn close(&mut self) {
        if self.connection.handshake.is_some() {
            return;
        }
        for _ in 0..20 {
            if let Ok(Some(_)) = self.child.try_wait() {
                break;
            }
            thread::sleep(Duration::from_millis(2));
        }
    }
    pub fn terminate(&mut self) {
        let _ = self.child.kill();
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        self.terminate();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests;
