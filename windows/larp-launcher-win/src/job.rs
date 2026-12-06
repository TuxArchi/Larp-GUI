//! Trabajos largos en segundo plano para Windows.

use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use larp_launcher_win_core::detect::CREATE_NO_WINDOW;
use larp_launcher_win_core::Sink;

const MAX_LINES: usize = 8000;

fn log_file() -> &'static Mutex<Option<std::fs::File>> {
    static LOG: OnceLock<Mutex<Option<std::fs::File>>> = OnceLock::new();
    LOG.get_or_init(|| {
        let path = larp_launcher_win_core::settings::log_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        Mutex::new(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .ok(),
        )
    })
}

pub fn append_log(title: &str, line: &str) {
    if let Ok(mut guard) = log_file().lock() {
        if let Some(file) = guard.as_mut() {
            let clean = line.replace('\r', "");
            let _ = writeln!(file, "[{title}] {clean}");
        }
    }
}

pub fn append_header(text: &str) {
    if let Ok(mut guard) = log_file().lock() {
        if let Some(file) = guard.as_mut() {
            let _ = writeln!(file, "\n===== {text} =====");
        }
    }
}

pub fn start_session() {
    let path = larp_launcher_win_core::settings::log_path();
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 1_000_000 {
            if let Ok(text) = std::fs::read_to_string(&path) {
                let lines: Vec<&str> = text.lines().collect();
                let start = lines.len().saturating_sub(4000);
                let _ = std::fs::write(&path, lines[start..].join("\r\n"));
            }
        }
    }
    append_header(&format!("Larp Launcher Win {}", env!("CARGO_PKG_VERSION")));
}

#[derive(Clone)]
pub struct JobSink {
    title: String,
    lines: Arc<Mutex<Vec<String>>>,
    progress: Arc<Mutex<Option<f32>>>,
    stage: Arc<Mutex<String>>,
    cancel: Arc<AtomicBool>,
}

impl JobSink {
    fn push(&self, line: String) {
        append_log(&self.title, &line);
        let mut guard = self.lines.lock().unwrap();
        guard.push(line);
        if guard.len() > MAX_LINES {
            let drop = guard.len() - MAX_LINES;
            guard.drain(..drop);
        }
    }
}

impl Sink for JobSink {
    fn log(&self, line: &str) {
        self.push(line.to_string());
    }

    fn stage(&self, stage: &str) {
        *self.stage.lock().unwrap() = stage.to_string();
    }

    fn progress(&self, fraction: Option<f32>) {
        *self.progress.lock().unwrap() = fraction;
    }

    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}

#[derive(Clone)]
pub struct ScopedSink {
    inner: JobSink,
    start: f32,
    end: f32,
}

impl ScopedSink {
    pub fn new(inner: JobSink, start: f32, end: f32) -> Self {
        Self { inner, start, end }
    }
}

impl Sink for ScopedSink {
    fn log(&self, line: &str) {
        self.inner.log(line);
    }
    fn stage(&self, stage: &str) {
        self.inner.stage(stage);
    }
    fn progress(&self, fraction: Option<f32>) {
        let mapped = fraction.map(|p| {
            let p = p.clamp(0.0, 1.0);
            self.start + (self.end - self.start) * p
        });
        self.inner.progress(mapped);
    }
    fn cancelled(&self) -> bool {
        self.inner.cancelled()
    }
}

#[derive(Clone)]
pub struct Job {
    pub title: String,
    lines: Arc<Mutex<Vec<String>>>,
    running: Arc<AtomicBool>,
    ok: Arc<AtomicBool>,
    pid: Arc<Mutex<Option<u32>>>,
    progress: Arc<Mutex<Option<f32>>>,
    stage: Arc<Mutex<String>>,
    cancel: Arc<AtomicBool>,
}

impl Job {
    pub fn spawn(
        dir: &Path,
        program: &str,
        args: &[String],
        envs: &[(&str, &str)],
        title: impl Into<String>,
    ) -> std::io::Result<Self> {
        let title = title.into();
        let lines = Arc::new(Mutex::new(Vec::new()));
        let running = Arc::new(AtomicBool::new(true));
        let ok = Arc::new(AtomicBool::new(false));
        let pid = Arc::new(Mutex::new(None));
        let progress = Arc::new(Mutex::new(None));
        let stage = Arc::new(Mutex::new(title.clone()));
        let cancel = Arc::new(AtomicBool::new(false));

        let mut cmd = Command::new(program);
        cmd.args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW)
            .envs(envs.iter().copied());
        let mut child = cmd.spawn()?;
        *pid.lock().unwrap() = Some(child.id());
        append_header(&title);

        let sink = JobSink {
            title: title.clone(),
            lines: Arc::clone(&lines),
            progress: Arc::clone(&progress),
            stage: Arc::clone(&stage),
            cancel: Arc::clone(&cancel),
        };

        if let Some(err) = child.stderr.take() {
            let sink = sink.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    sink.push(line);
                }
            });
        }
        let stdout = child.stdout.take();
        let sink_out = sink.clone();
        let running_out = Arc::clone(&running);
        let ok_out = Arc::clone(&ok);
        std::thread::spawn(move || {
            if let Some(out) = stdout {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    sink_out.push(line);
                }
            }
            let status = child.wait();
            ok_out.store(
                status.map(|s| s.success()).unwrap_or(false),
                Ordering::SeqCst,
            );
            running_out.store(false, Ordering::SeqCst);
        });

        Ok(Self {
            title,
            lines,
            running,
            ok,
            pid,
            progress,
            stage,
            cancel,
        })
    }

    pub fn spawn_task<F>(title: impl Into<String>, task: F) -> Self
    where
        F: FnOnce(JobSink) -> bool + Send + 'static,
    {
        let title = title.into();
        let lines = Arc::new(Mutex::new(Vec::new()));
        let running = Arc::new(AtomicBool::new(true));
        let ok = Arc::new(AtomicBool::new(false));
        let pid = Arc::new(Mutex::new(None));
        let progress = Arc::new(Mutex::new(Some(0.0)));
        let stage = Arc::new(Mutex::new(String::new()));
        let cancel = Arc::new(AtomicBool::new(false));
        let sink = JobSink {
            title: title.clone(),
            lines: Arc::clone(&lines),
            progress: Arc::clone(&progress),
            stage: Arc::clone(&stage),
            cancel: Arc::clone(&cancel),
        };
        append_header(&title);
        let running_thread = Arc::clone(&running);
        let ok_thread = Arc::clone(&ok);
        std::thread::spawn(move || {
            let good = task(sink);
            ok_thread.store(good, Ordering::SeqCst);
            running_thread.store(false, Ordering::SeqCst);
        });
        Self {
            title,
            lines,
            running,
            ok,
            pid,
            progress,
            stage,
            cancel,
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn finished_ok(&self) -> Option<bool> {
        if self.is_running() {
            None
        } else {
            Some(self.ok.load(Ordering::SeqCst))
        }
    }

    pub fn progress(&self) -> Option<f32> {
        *self.progress.lock().unwrap()
    }

    pub fn stage(&self) -> String {
        self.stage.lock().unwrap().clone()
    }

    pub fn tail(&self, count: usize) -> Vec<String> {
        let guard = self.lines.lock().unwrap();
        guard[guard.len().saturating_sub(count)..].to_vec()
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        if let Some(pid) = *self.pid.lock().unwrap() {
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/T", "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}
