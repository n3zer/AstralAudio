//! Blocking Windows supervisor. Use on a dedicated control thread outside async runtimes.
use crate::protocol::{self, FrameError, Payload, Request, Response};
use std::{
    io,
    os::windows::process::CommandExt,
    path::Path,
    process::{Child, Command, ExitStatus},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::windows::named_pipe::{NamedPipeServer, ServerOptions},
    runtime::{Builder, Runtime},
    time::timeout,
};

const GRACE: Duration = Duration::from_secs(1);

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Frame(#[from] FrameError),
    #[error("worker timed out")]
    Timeout,
    #[error("worker exited unexpectedly: {0}")]
    Exited(ExitStatus),
    #[error("worker session closed")]
    Closed,
    #[error("shutdown was not acknowledged")]
    Shutdown,
}

pub struct Client {
    child: Child,
    pipe: NamedPipeServer,
    runtime: Runtime,
    ready: bool,
}

impl Client {
    pub fn spawn(binary: impl AsRef<Path>, limit: Duration) -> Result<Self, ClientError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        // Only uniqueness within this parent matters.
        let name = format!(
            r"\\.\pipe\astral-vst-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let runtime = Builder::new_current_thread().enable_all().build()?;
        let pipe = {
            let _guard = runtime.enter();
            ServerOptions::new()
                .first_pipe_instance(true)
                .reject_remote_clients(true)
                .create(&name)?
        };
        let child = Command::new(binary.as_ref())
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .args(["--pipe", &name])
            .spawn()?;
        let mut client = Self {
            child,
            pipe,
            runtime,
            ready: false,
        };
        let start = Instant::now();
        loop {
            if let Some(status) = client.child.try_wait()? {
                return Err(ClientError::Exited(status));
            }
            let remaining = limit
                .checked_sub(start.elapsed())
                .ok_or(ClientError::Timeout)?;
            if let Ok(result) = client.runtime.block_on(async {
                timeout(
                    remaining.min(Duration::from_millis(25)),
                    client.pipe.connect(),
                )
                .await
            }) {
                result?;
                client.ready = true;
                return Ok(client);
            }
        }
    }

    pub fn request(&mut self, request: &Request, limit: Duration) -> Result<Response, ClientError> {
        if !self.ready {
            return Err(ClientError::Closed);
        }
        if let Some(status) = self.child.try_wait()? {
            return Err(ClientError::Exited(status));
        }
        let frame = protocol::encode(request)?;
        // Partial reads or writes invalidate the session. Never pair a late reply with a new request.
        self.ready = false;
        let result = self
            .runtime
            .block_on(async { timeout(limit, exchange(&mut self.pipe, &frame)).await });
        match result {
            Ok(Ok(reply)) => {
                self.ready = !matches!(request, Request::Shutdown);
                Ok(reply)
            }
            Ok(Err(e)) => {
                if let Some(status) = self.wait(Duration::from_millis(100))? {
                    return Err(ClientError::Exited(status));
                }
                Err(e.into())
            }
            Err(_) => Err(ClientError::Timeout),
        }
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn check(&mut self) -> Result<(), ClientError> {
        if let Some(status) = self.child.try_wait()? {
            return Err(ClientError::Exited(status));
        }
        Ok(())
    }

    pub fn terminate(&mut self) {
        self.ready = false;
        if self.child.kill().is_ok() {
            let _ = self.child.wait();
        }
    }

    fn wait(&mut self, limit: Duration) -> io::Result<Option<ExitStatus>> {
        let start = Instant::now();
        loop {
            let status = self.child.try_wait()?;
            if status.is_some() || start.elapsed() >= limit {
                return Ok(status);
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn shutdown(mut self) -> Result<ExitStatus, ClientError> {
        if self.request(&Request::Shutdown, GRACE)? != Response::Ok(Payload::Ack) {
            return Err(ClientError::Shutdown);
        }
        self.wait(GRACE)?.ok_or(ClientError::Timeout)
    }
}

async fn exchange(pipe: &mut NamedPipeServer, frame: &[u8]) -> Result<Response, FrameError> {
    pipe.write_all(frame).await?;
    let mut header = [0; 4];
    pipe.read_exact(&mut header).await?;
    let mut body = protocol::buffer(header)?;
    pipe.read_exact(&mut body).await?;
    Ok(serde_json::from_slice(&body)?)
}

impl Drop for Client {
    fn drop(&mut self) {
        if self.ready {
            let _ = self.request(&Request::Shutdown, GRACE);
        }
        if !matches!(self.wait(GRACE), Ok(Some(_))) && self.child.kill().is_ok() {
            let _ = self.child.wait();
        }
    }
}
