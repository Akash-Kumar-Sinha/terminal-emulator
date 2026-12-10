use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;

use portable_pty::{Child, CommandBuilder, ExitStatus, MasterPty, PtySize, native_pty_system};

use crate::event::PtyEvent;

pub type PtyWaker = Arc<dyn Fn() + Send + Sync>;

// INFO: Manages child process lifecycle and bidirectional communication through native OS pseudo-terminals.
pub struct PtySession {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    output_rx: mpsc::Receiver<Vec<u8>>,
    reader_closed: Arc<AtomicBool>,
    wake_pending: Arc<AtomicBool>,
    reader_handle: Option<thread::JoinHandle<()>>,
}

#[cfg(unix)]
fn default_shell() -> String {
    std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string())
}

#[cfg(windows)]
fn default_shell() -> String {
    "cmd.exe".to_string()
}

impl PtySession {
    pub fn spawn(rows: u16, cols: u16) -> anyhow::Result<Self> {
        Self::spawn_in(rows, cols, None)
    }

    pub fn spawn_in(rows: u16, cols: u16, cwd: Option<&std::path::Path>) -> anyhow::Result<Self> {
        Self::spawn_in_with_waker(rows, cols, cwd, None)
    }

    pub fn spawn_in_with_waker(
        rows: u16,
        cols: u16,
        cwd: Option<&std::path::Path>,
        waker: Option<PtyWaker>,
    ) -> anyhow::Result<Self> {
        Self::spawn_shell_in_with_waker(None, &[], rows, cols, cwd, waker)
    }

    pub fn spawn_shell_in_with_waker(
        shell: Option<&str>,
        args: &[String],
        rows: u16,
        cols: u16,
        cwd: Option<&std::path::Path>,
        waker: Option<PtyWaker>,
    ) -> anyhow::Result<Self> {
        let program = shell
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(default_shell);
        let mut cmd = CommandBuilder::new(program);
        for arg in args {
            if !arg.trim().is_empty() {
                cmd.arg(arg);
            }
        }
        cmd.env("TERM", "xterm-256color");
        if let Some(dir) = cwd {
            cmd.cwd(dir);
        }
        Self::spawn_with_waker(cmd, rows, cols, waker)
    }

    pub fn spawn_command(command: &str, rows: u16, cols: u16) -> anyhow::Result<Self> {
        let mut cmd = CommandBuilder::new(default_shell());
        cmd.env("TERM", "xterm-256color");
        #[cfg(unix)]
        cmd.args(["-c", command]);
        #[cfg(windows)]
        cmd.args(["/C", command]);
        Self::spawn_with(cmd, rows, cols)
    }

    pub fn spawn_with(cmd: CommandBuilder, rows: u16, cols: u16) -> anyhow::Result<Self> {
        Self::spawn_with_waker(cmd, rows, cols, None)
    }

    pub fn spawn_with_waker(
        cmd: CommandBuilder,
        rows: u16,
        cols: u16,
        waker: Option<PtyWaker>,
    ) -> anyhow::Result<Self> {
        let pty_system = native_pty_system();
        let pair = pty_system.openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        let child = pair.slave.spawn_command(cmd)?;
        drop(pair.slave);

        let writer = pair.master.take_writer()?;
        let mut reader = pair.master.try_clone_reader()?;

        // INFO: Bounded sync channel (128 chunks of 64KB = 8MB buffer) provides backpressure with low syscall overhead.
        let (tx, output_rx) = mpsc::sync_channel(128);
        let reader_closed = Arc::new(AtomicBool::new(false));
        let wake_pending = Arc::new(AtomicBool::new(false));
        let reader_closed_flag = Arc::clone(&reader_closed);
        let wake_pending_flag = Arc::clone(&wake_pending);
        let reader_handle = thread::Builder::new()
            .name("akssora-pty-reader".to_string())
            .spawn(move || {
                let mut buf = vec![0u8; 65536];
                loop {
                    match reader.read(&mut buf) {
                        Ok(0) => {
                            reader_closed_flag.store(true, Ordering::Release);
                            if let Some(ref wake) = waker {
                                wake();
                            }
                            break;
                        }
                        Ok(n) => {
                            if tx.send(buf[..n].to_vec()).is_err() {
                                break;
                            }
                            // INFO: Coalesce wakeups so burst output sends at most one event-loop wake until drained.
                            if let Some(ref wake) = waker
                                && wake_pending_flag
                                    .compare_exchange(
                                        false,
                                        true,
                                        Ordering::AcqRel,
                                        Ordering::Relaxed,
                                    )
                                    .is_ok()
                            {
                                wake();
                            }
                        }
                        Err(_) => {
                            reader_closed_flag.store(true, Ordering::Release);
                            if let Some(ref wake) = waker {
                                wake();
                            }
                            break;
                        }
                    }
                }
            })?;

        Ok(Self {
            master: pair.master,
            writer,
            child,
            output_rx,
            reader_closed,
            wake_pending,
            reader_handle: Some(reader_handle),
        })
    }

    pub fn write_input(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.writer.write_all(bytes)?;
        self.writer.flush()
    }

    pub fn resize(&self, rows: u16, cols: u16) -> anyhow::Result<()> {
        self.master.resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })?;
        Ok(())
    }

    pub fn poll(&self) -> Option<PtyEvent> {
        self.wake_pending.store(false, Ordering::Release);
        match self.output_rx.try_recv() {
            Ok(data) => Some(PtyEvent::Data(data)),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(PtyEvent::Closed),
        }
    }

    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.reader_closed.store(true, Ordering::Release);
    }

    pub fn try_wait(&mut self) -> anyhow::Result<Option<ExitStatus>> {
        Ok(self.child.try_wait()?)
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn is_reader_closed(&self) -> bool {
        self.reader_closed.load(Ordering::Acquire)
    }

    pub fn process_id(&self) -> Option<u32> {
        self.child.process_id()
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        // INFO: Drop master/writer before joining reader so blocked OS reads unblock cleanly.
        let _ = self.reader_handle.take();
    }
}
