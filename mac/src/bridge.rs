//! One local request per socket. Only the editor holds a draft or a pending review.
//! A release build keeps the client's end for `--mcp` and has no draft to share.
use crate::Editor;
use serde_json::Value;
use std::{
    io::{self, Read, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
    time::Duration,
};
#[cfg(any(debug_assertions, test))]
use {
    gpui::{Context, Task, Window},
    homefolio::proposals,
    ring::rand::{SecureRandom, SystemRandom},
    serde_json::json,
    std::{
        fs::{self, File},
        os::unix::{
            fs::{DirBuilderExt, FileTypeExt, PermissionsExt},
            net::UnixListener,
        },
        path::{Path, PathBuf},
    },
};

const DIR: &str = "Library/Caches/Homefolio";
const SOCKET: &str = "draft.sock";
#[cfg(any(debug_assertions, test))]
const OFF: &str = "No shared draft. Open MCP server in Homefolio and choose Share sample draft.";
// A release build has no MCP sheet to point to.
#[cfg(not(any(debug_assertions, test)))]
const OFF: &str = "No shared draft. This version of Homefolio cannot share one.";
type Reply = Result<Value, String>;

#[cfg(any(debug_assertions, test))]
pub(super) struct Share {
    id: String,
    pub(super) last_read: Option<u64>,
    path: PathBuf,
    _lock: File,
    _task: Task<()>,
}

#[cfg(any(debug_assertions, test))]
impl Drop for Share {
    fn drop(&mut self) {
        let _ = remove_socket(&self.path);
    }
}

#[cfg(any(debug_assertions, test))]
fn remove_socket(path: &Path) -> io::Result<()> {
    if path
        .symlink_metadata()
        .is_ok_and(|m| m.file_type().is_socket())
    {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(any(debug_assertions, test))]
fn listen(dir: &Path, cx: &mut Context<Editor>) -> io::Result<Share> {
    if !dir.is_absolute() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    let meta = dir.symlink_metadata()?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("lock"))?;
    lock.try_lock()?;
    let mut random = [0; 16];
    SystemRandom::new()
        .fill(&mut random)
        .map_err(|_| io::ErrorKind::Other)?;
    let id = format!("{:032x}", u128::from_be_bytes(random));
    let path = dir.join(SOCKET);
    // Only the lock holder may clean up a socket left by a previous crash.
    remove_socket(&path)?;
    let listener = UnixListener::bind(&path)?;
    listener.set_nonblocking(true)?;
    let session = id.clone();
    let task = cx.spawn(async move |this, cx| {
        let executor = cx.background_executor().clone();
        loop {
            // Limit all clients together to one request per tick, with socket I/O off the UI thread.
            executor.timer(Duration::from_millis(50)).await;
            let (mut stream, _) = match listener.accept() {
                Ok(pair) => pair,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
                Err(_) => {
                    let _ = this.update(cx, |editor, cx| {
                        editor.revoke();
                        editor.status = "MCP sharing stopped. Try sharing again.".into();
                        cx.notify();
                    });
                    return;
                }
            };
            let Ok((mut stream, (tool, args))) = executor
                .spawn(async move {
                    stream.set_nonblocking(false)?;
                    set_timeouts(&stream)?;
                    let bytes = receive(&mut stream, 128 * 1024)?;
                    let request = serde_json::from_slice::<(String, Value)>(&bytes)?;
                    Ok::<_, io::Error>((stream, request))
                })
                .await
            else {
                continue;
            };
            let Ok(reply) = this.update(cx, |editor, cx| editor.request(&session, &tool, args, cx))
            else {
                return;
            };
            executor
                .spawn(async move {
                    if let Ok(bytes) = serde_json::to_vec(&reply) {
                        let _ = stream.write_all(&bytes);
                    }
                })
                .await;
        }
    });
    Ok(Share {
        id,
        last_read: None,
        path,
        _lock: lock,
        _task: task,
    })
}

fn set_timeouts(stream: &UnixStream) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))
}

fn receive(stream: &mut UnixStream, limit: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stream.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

pub(super) fn call(tool: &str, args: Value) -> Reply {
    let home = std::env::home_dir().ok_or(OFF)?;
    let stream = UnixStream::connect(home.join(DIR).join(SOCKET)).map_err(|_| OFF)?;
    send(stream, tool, args).map_err(|_| "Editor unavailable. Check the draft in Homefolio.")?
}

fn send(mut stream: UnixStream, tool: &str, args: Value) -> io::Result<Reply> {
    set_timeouts(&stream)?;
    stream.write_all(&serde_json::to_vec(&(tool, args))?)?;
    stream.shutdown(Shutdown::Write)?;
    let bytes = receive(&mut stream, 256 * 1024)?;
    Ok(serde_json::from_slice(&bytes)?)
}

impl Editor {
    pub(super) fn revoke(&mut self) {
        self.pending = None;
        self.share = None;
    }
}

#[cfg(any(debug_assertions, test))]
impl Editor {
    pub(super) fn start_sharing(&mut self, cx: &mut Context<Self>) {
        if self.share.is_some() || self.connection.live() || self.connection.busy() {
            return;
        }
        #[cfg(test)]
        let home = self.data_root.path().to_owned();
        #[cfg(not(test))]
        let home = std::env::home_dir().unwrap_or_default();
        match listen(&home.join(DIR), cx) {
            Ok(share) => {
                self.share = Some(share);
                self.status.clear();
            }
            Err(_) => {
                self.status = "Cannot start private sharing. Check permissions and other open copies of Homefolio.".into();
            }
        }
        cx.notify();
    }

    fn request(&mut self, session: &str, tool: &str, args: Value, cx: &mut Context<Self>) -> Reply {
        if self.connection.live() || self.connection.busy() {
            return Err(OFF.into());
        }
        let share = self.share.as_mut().filter(|s| s.id == session).ok_or(OFF)?;
        match tool {
            "read_draft" if args == json!({}) => {
                share.last_read = Some(self.draft.revision());
                cx.notify();
                Ok(proposals::read(&self.draft, session))
            }
            "propose_moves" => {
                if self.pending.is_some() {
                    return Err("Review or dismiss the current proposal in Homefolio first.".into());
                }
                let pending = proposals::prepare(&self.draft, session, args)?;
                let preview = pending.preview();
                self.pending = Some(pending);
                if self.sharing {
                    self.status.clear();
                    self.review = false;
                }
                cx.notify();
                Ok(preview)
            }
            _ => Err("Unsupported tool or arguments.".into()),
        }
    }

    pub(super) fn accept_proposal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.sharing || !self.review {
            return;
        }
        let (Some(share), Some(pending)) = (&self.share, self.pending.take()) else {
            return;
        };
        if self.connection.live() || self.connection.busy() {
            self.revoke();
        } else if let Err(message) = pending.accept(&mut self.draft, &share.id) {
            self.status = message;
        } else {
            self.clear(window, cx);
            self.sync_slots(cx);
            self.jump(self.active, window, cx);
            self.status = "Proposal added to draft · ⌘I to review · ⌘Z to undo".into();
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests;
