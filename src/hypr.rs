//! One request per Hyprland control socket. Never replay a partially sent action.
use rustix::{
  event::{poll, PollFd, PollFlags},
  net::{connect, socket_with, AddressFamily, SocketAddrUnix, SocketFlags, SocketType},
};
use serde::de::DeserializeOwned;
use std::{
  env,
  io::{self, Read, Write},
  os::unix::net::UnixStream,
  path::{Path, PathBuf},
  time::{Duration, Instant},
};

fn path() -> io::Result<PathBuf> {
  let missing = || io::Error::other("Missing Hyprland session");
  let runtime = PathBuf::from(env::var_os("XDG_RUNTIME_DIR").ok_or_else(missing)?);
  let signature = env::var("HYPRLAND_INSTANCE_SIGNATURE").map_err(|_| missing())?;
  if !runtime.is_absolute()
    || matches!(signature.as_str(), "" | "." | "..")
    || signature.contains('/')
  {
    return Err(missing());
  }
  Ok(runtime.join("hypr").join(signature).join(".socket.sock"))
}

fn remaining(end: Instant) -> io::Result<Duration> {
  end
    .checked_duration_since(Instant::now())
    .filter(|d| !d.is_zero())
    .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "Hyprland IPC timed out"))
}

fn exchange(path: &Path, request: &str, end: Instant) -> io::Result<Vec<u8>> {
  remaining(end)?;
  // On Linux a full AF_UNIX accept queue returns EAGAIN instead of blocking.
  let fd = socket_with(
    AddressFamily::UNIX,
    SocketType::STREAM,
    SocketFlags::NONBLOCK | SocketFlags::CLOEXEC,
    None,
  )?;
  connect(&fd, &SocketAddrUnix::new(path)?)?;
  let mut stream = UnixStream::from(fd);
  let mut pending = request.as_bytes();
  let mut reply = Vec::new();
  let mut buf = [0; 8192];
  loop {
    let events = if pending.is_empty() {
      PollFlags::IN
    } else {
      PollFlags::OUT
    };
    let timeout = remaining(end)?.try_into().map_err(io::Error::other)?;
    match poll(&mut [PollFd::new(&stream, events)], Some(&timeout)) {
      Ok(0) | Err(rustix::io::Errno::INTR) => continue,
      result => result?,
    };
    remaining(end)?;
    let result = if pending.is_empty() {
      stream.read(&mut buf)
    } else {
      stream.write(pending)
    };
    match result {
      Err(e)
        if matches!(
          e.kind(),
          io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock
        ) =>
      {
        continue
      }
      Err(e) => return Err(e),
      Ok(0) if pending.is_empty() && !reply.is_empty() => return Ok(reply),
      Ok(0) => {
        return Err(io::Error::new(
          io::ErrorKind::UnexpectedEof,
          "No Hyprland reply",
        ))
      }
      Ok(n) if !pending.is_empty() => pending = &pending[n..],
      Ok(n) => {
        if reply.len() + n > 8 * 1024 * 1024 {
          return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Oversized Hyprland reply",
          ));
        }
        reply.extend_from_slice(&buf[..n]);
      }
    }
  }
}

pub fn json_until<T: DeserializeOwned>(name: &str, end: Instant) -> io::Result<T> {
  Ok(serde_json::from_slice(&exchange(
    &path()?,
    &format!("j/{name}"),
    end,
  )?)?)
}

pub fn json<T: DeserializeOwned>(name: &str, seconds: u64) -> io::Result<T> {
  json_until(name, Instant::now() + Duration::from_secs(seconds))
}
