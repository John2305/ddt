use super::*;
use std::io::Read;

const READY: &str = r#"{"type":"ready","name":"Test","version":"1"}"#;
const LIMIT: Duration = Duration::from_secs(10);

// A controllable pipe lets the test withhold ready without sleeping or
// launching another executable. Each flush records exactly one host message.
struct Replies(Receiver<String>);
impl Read for Replies {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let Ok(line) = self.0.recv() else {
            return Ok(0);
        };
        let len = line.len();
        buf[..len].copy_from_slice(line.as_bytes());
        buf[len] = b'\n';
        Ok(len + 1)
    }
}

struct Requests(Sender<Value>, Vec<u8>);
impl Write for Requests {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.1.extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        let msg = serde_json::from_slice(&self.1).unwrap();
        self.1.clear();
        self.0.send(msg).map_err(io::Error::other)
    }
}

fn connection() -> (Connection, Sender<String>, Receiver<Value>) {
    let (send, replies) = mpsc::channel();
    let (requests, receive) = mpsc::channel();
    let c = Connection::open(
        Requests(requests, vec![]),
        BufReader::new(Replies(replies)),
        json!({"type":"hello"}),
        LIMIT,
    );
    assert_eq!(receive.recv_timeout(LIMIT).unwrap()["type"], "hello");
    (c, send, receive)
}

#[test]
fn pending_ready_does_not_block_or_consume_a_turn_reply() {
    let (mut c, send, receive) = connection();
    c.tx.send(json!({"type":"stage"})).unwrap();
    c.tx.send(json!({"type":"signal"})).unwrap();
    assert!(!c.ready(false).unwrap());
    assert!(receive.try_recv().is_err());
    // Simulate a pause longer than the entire greeting budget.
    *c.handshake.as_ref().unwrap().started.lock().unwrap() -= LIMIT * 2;
    c.pause(LIMIT * 2);
    assert!(!c.ready(false).unwrap());
    send.send(READY.into()).unwrap();
    assert_eq!(receive.recv_timeout(LIMIT).unwrap()["type"], "stage");
    assert_eq!(receive.recv_timeout(LIMIT).unwrap()["type"], "signal");
    assert!(c.ready(true).unwrap());
    assert!(c.ready(false).unwrap());
    send.send("first action".into()).unwrap();
    assert_eq!(c.rx.recv_timeout(LIMIT).unwrap(), "first action");
}

#[test]
fn bad_ready_or_closed_pipe_fails_without_flushing_the_queue() {
    for response in [None, Some("bad"), Some(r#"{"type":"ready"}"#)] {
        let (mut c, send, receive) = connection();
        c.tx.send(json!({"type":"stage"})).unwrap();
        if let Some(line) = response {
            send.send(line.into()).unwrap();
        }
        drop(send);
        assert!(c.ready(true).is_err());
        assert!(matches!(
            receive.recv_timeout(LIMIT),
            Err(mpsc::RecvTimeoutError::Disconnected)
        ));
    }
}

#[test]
fn expired_startup_rejects_missing_and_late_ready() {
    let (mut c, send, receive) = connection();
    *c.handshake.as_ref().unwrap().started.lock().unwrap() -= LIMIT * 2;
    assert!(c.ready(false).is_err());
    send.send(READY.into()).unwrap();
    assert!(matches!(
        receive.recv_timeout(LIMIT),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
    assert!(c.ready(true).is_err());
}

#[test]
fn discovery_reports_manifest_errors_and_keeps_valid_bots() {
    let root = PathBuf::from(format!("logs/discovery-{}", std::process::id()));
    fs::create_dir_all("logs").unwrap();
    fs::create_dir(&root).unwrap();
    let bots = root.join("bots");
    let valid = bots.join("valid");
    let invalid = bots.join("invalid");
    let local = root.join("bots.local.toml");
    fs::create_dir_all(&valid).unwrap();
    fs::create_dir(&invalid).unwrap();
    let manifest = "name='Test'\ncommand='example'\nauthor='Test'\nversion='1'\n";
    fs::write(valid.join("bot.toml"), manifest).unwrap();
    fs::write(invalid.join("bot.toml"), format!("{manifest}argz=[]\n")).unwrap();
    fs::write(&local, "folders=['missing']").unwrap();
    let (found, errors) = discover_in(&root);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "Test");
    assert_eq!(errors.len(), 2);
    assert!(errors[0].contains("bot.toml") && errors[0].contains("argz"));
    assert!(errors[1].contains("missing") && errors[1].contains("bot.toml"));
    fs::write(&local, "folders=2").unwrap();
    fs::write(invalid.join("bot.toml"), manifest.replace("example", " ")).unwrap();
    let (found, errors) = discover_in(&root);
    assert_eq!(found.len(), 1);
    assert_eq!(errors.len(), 2);
    assert!(errors[0].contains("bots.local.toml") && errors[0].contains("folders"));
    assert!(errors[1].contains("bot.toml") && errors[1].contains("command"));
    fs::write(invalid.join("bot.toml"), manifest).unwrap();
    let (found, errors) = discover_in(&root);
    assert_eq!(found.len(), 1);
    assert!(errors.iter().any(|s| s.contains("duplicate name Test")));
    for dir in [valid, invalid] {
        fs::remove_file(dir.join("bot.toml")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    fs::remove_file(local).unwrap();
    fs::remove_dir(bots).unwrap();
    fs::remove_dir(root).unwrap();
}
