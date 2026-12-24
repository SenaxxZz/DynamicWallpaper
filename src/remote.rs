use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct RemoteWallpaper {
    pub index: usize,
    pub title: String,
    pub kind: String,
}

#[derive(Clone, Debug, Default)]
pub struct RemoteSnapshot {
    pub wallpapers: Vec<RemoteWallpaper>,
    pub selected: Option<usize>,
    pub applied: Option<usize>,
    pub auto_rotate: bool,
}

#[derive(Clone, Debug)]
pub enum RemoteCommand {
    Select(usize),
    Apply(usize),
    Stop,
    PlayPlaylist,
    PausePlaylist,
}

pub struct RemoteServer {
    running: Arc<AtomicBool>,
    snapshot: Arc<Mutex<RemoteSnapshot>>,
    commands: Arc<Mutex<VecDeque<RemoteCommand>>>,
    pub url: String,
    thread: Option<JoinHandle<()>>,
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn render_page(snapshot: &RemoteSnapshot) -> String {
    let mut cards = String::new();
    for w in &snapshot.wallpapers {
        let selected = if snapshot.selected == Some(w.index) { " selected" } else { "" };
        let applied = if snapshot.applied == Some(w.index) { "<span class=\"badge\">ON DESKTOP</span>" } else { "" };
        cards.push_str(&format!(
            "<div class=\"card{selected}\"><div class=\"meta\"><div class=\"title\">{}{}</div><div class=\"kind\">{}</div></div><div class=\"actions\"><a class=\"btn\" href=\"/select/{}\">Select</a><a class=\"btn primary\" href=\"/apply/{}\">Apply</a></div></div>",
            html_escape(&w.title),
            applied,
            html_escape(&w.kind),
            w.index,
            w.index
        ));
    }
    let status = match (snapshot.selected, snapshot.applied) {
        (Some(s), Some(a)) => format!("Selected #{s} · Desktop #{a}"),
        (Some(s), None) => format!("Selected #{s} · Desktop idle"),
        (None, Some(a)) => format!("Desktop #{a}"),
        (None, None) => "No wallpaper selected".to_string(),
    };
    let playlist_label = if snapshot.auto_rotate { "Pause playlist" } else { "Play playlist" };
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>DynamicWallpaper Remote</title><style>\
        :root{{color-scheme:dark}}*{{box-sizing:border-box}}body{{margin:0;background:#0e1921;color:#eaf2f6;font-family:Segoe UI,system-ui,sans-serif;padding:18px}}\
        h1{{font-size:22px;margin:0 0 4px}}p.sub{{color:#8fa6b3;font-size:13px;margin:0 0 16px}}\
        .bar{{display:flex;gap:8px;flex-wrap:wrap;margin-bottom:16px}}.btn{{display:inline-block;padding:9px 14px;border-radius:8px;background:#22343f;color:#eaf2f6;text-decoration:none;font-weight:600;font-size:13px;border:1px solid #2a4352}}\
        .btn.primary{{background:#6ea0b9;color:#fff;border-color:#6ea0b9}}.btn.danger{{background:#7a2e35;border-color:#9a3a43}}\
        .card{{display:flex;align-items:center;justify-content:space-between;gap:12px;background:#121a20;border:1px solid #1d303b;border-radius:10px;padding:12px;margin-bottom:8px}}\
        .card.selected{{border-color:#6ea0b9;background:#182b37}}.title{{font-weight:600;font-size:14px}}.kind{{color:#7f95a1;font-size:11px;margin-top:2px}}\
        .badge{{display:inline-block;margin-left:8px;padding:2px 6px;border-radius:5px;background:#6ea0b9;color:#fff;font-size:9px;vertical-align:middle}}\
        .actions{{display:flex;gap:6px;flex-shrink:0}}.status{{color:#a9bac4;font-size:12px;margin-bottom:12px}}\
        </style></head><body><h1>DynamicWallpaper</h1><p class=\"sub\">Local remote · same Wi-Fi only</p>\
        <div class=\"status\">{}</div><div class=\"bar\"><a class=\"btn\" href=\"/play\">{}</a><a class=\"btn danger\" href=\"/stop\">Stop desktop wallpaper</a></div>{}</body></html>",
        html_escape(&status),
        playlist_label,
        cards
    )
}

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn redirect(stream: &mut TcpStream, location: &str) {
    let response = format!("HTTP/1.1 303 See Other\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn handle_connection(stream: &mut TcpStream, snapshot: &Arc<Mutex<RemoteSnapshot>>, commands: &Arc<Mutex<VecDeque<RemoteCommand>>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
    let mut buf = [0u8; 4096];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let first = req.lines().next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    if method != "GET" {
        respond(stream, "405 Method Not Allowed", "text/plain", "Method not allowed");
        return;
    }
    let path_only = path.split('?').next().unwrap_or("/");
    if path_only == "/" {
        let snap = snapshot.lock().map(|s| s.clone()).unwrap_or_default();
        let page = render_page(&snap);
        respond(stream, "200 OK", "text/html; charset=utf-8", &page);
        return;
    }
    if path_only == "/favicon.ico" {
        respond(stream, "204 No Content", "text/plain", "");
        return;
    }
    let push = |cmd: RemoteCommand| {
        if let Ok(mut q) = commands.lock() {
            q.push_back(cmd);
        }
    };
    if let Some(rest) = path_only.strip_prefix("/select/") {
        if let Ok(idx) = rest.parse::<usize>() {
            push(RemoteCommand::Select(idx));
            redirect(stream, "/");
            return;
        }
    }
    if let Some(rest) = path_only.strip_prefix("/apply/") {
        if let Ok(idx) = rest.parse::<usize>() {
            push(RemoteCommand::Apply(idx));
            redirect(stream, "/");
            return;
        }
    }
    match path_only {
        "/stop" => {
            push(RemoteCommand::Stop);
            redirect(stream, "/");
        }
        "/play" => {
            push(RemoteCommand::PlayPlaylist);
            redirect(stream, "/");
        }
        "/pause" => {
            push(RemoteCommand::PausePlaylist);
            redirect(stream, "/");
        }
        _ => respond(stream, "404 Not Found", "text/plain", "Not found"),
    }
}

impl RemoteServer {
    pub fn start(preferred_port: u16) -> Result<Self, String> {
        let mut listener = None;
        let mut port = preferred_port;
        for p in preferred_port..preferred_port + 12 {
            if let Ok(l) = TcpListener::bind(("0.0.0.0", p)) {
                listener = Some(l);
                port = p;
                break;
            }
        }
        let listener = listener.ok_or_else(|| "Could not bind a local port for the remote".to_string())?;
        listener.set_nonblocking(true).map_err(|e| format!("set_nonblocking failed: {e}"))?;
        let ip = crate::platform::local_ip().unwrap_or_else(|| "127.0.0.1".to_string());
        let running = Arc::new(AtomicBool::new(true));
        let snapshot = Arc::new(Mutex::new(RemoteSnapshot::default()));
        let commands = Arc::new(Mutex::new(VecDeque::new()));
        let running_thread = running.clone();
        let snapshot_thread = snapshot.clone();
        let commands_thread = commands.clone();
        let thread = thread::Builder::new()
            .name("dw-remote".to_string())
            .spawn(move || {
                while running_thread.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((mut stream, _)) => handle_connection(&mut stream, &snapshot_thread, &commands_thread),
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(25)),
                        Err(_) => thread::sleep(Duration::from_millis(50)),
                    }
                }
            })
            .map_err(|e| format!("spawn remote thread failed: {e}"))?;
        Ok(Self {
            running,
            snapshot,
            commands,
            url: format!("http://{ip}:{port}"),
            thread: Some(thread),
        })
    }

    pub fn update_snapshot(&self, snapshot: RemoteSnapshot) {
        if let Ok(mut s) = self.snapshot.lock() {
            *s = snapshot;
        }
    }

    pub fn poll_commands(&self) -> Vec<RemoteCommand> {
        let mut out = Vec::new();
        if let Ok(mut q) = self.commands.lock() {
            while let Some(c) = q.pop_front() {
                out.push(c);
            }
        }
        out
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for RemoteServer {
    fn drop(&mut self) {
        self.stop();
    }
}
