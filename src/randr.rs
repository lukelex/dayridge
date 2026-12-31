//! One read per connection: never borrow the session watcher's event stream.
use std::{sync::mpsc, time::Instant};
use x11rb::{
  connection::Connection,
  protocol::randr::{self, ConnectionExt, SetConfig},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Default)]
pub struct Output {
  pub name: String,
  pub primary: bool,
  pub geometry: Option<(u32, u32, i16, i16)>,
}

pub fn query() -> Option<Vec<Output>> {
  outputs(Instant::now() + std::time::Duration::from_secs(2))
}

pub fn outputs(end: Instant) -> Option<Vec<Output>> {
  std::env::var_os("DISPLAY").filter(|s| !s.is_empty())?;
  // Both setup and reply() can block. Keep the caller's original deadline,
  // including when the X server stalls during lock preparation.
  let (tx, rx) = mpsc::channel();
  std::thread::Builder::new()
    .spawn(move || {
      let _ = tx.send(snapshot());
    })
    .ok()?;
  rx.recv_timeout(end.checked_duration_since(Instant::now())?)
    .ok()?
    .ok()
}

fn snapshot() -> Result<Vec<Output>> {
  let (conn, screen) = x11rb::connect(None)?;
  let root = conn.setup().roots[screen].root;
  let version = conn.randr_query_version(1, 3)?.reply()?;
  if (version.major_version, version.minor_version) < (1, 3) {
    return Err("RandR 1.3 unavailable".into());
  }
  let resources = conn.randr_get_screen_resources_current(root)?.reply()?;
  let primary = conn.randr_get_output_primary(root)?.reply()?.output;
  let mut outputs = Vec::new();
  for id in resources.outputs {
    let info = conn
      .randr_get_output_info(id, resources.config_timestamp)?
      .reply()?;
    if info.status != SetConfig::SUCCESS {
      return Err("RandR configuration changed".into());
    }
    if info.connection != randr::Connection::CONNECTED {
      continue;
    }
    let mut output = Output {
      name: String::from_utf8(info.name)?,
      primary: primary == id,
      geometry: None,
    };
    if info.crtc != 0 {
      let crtc = conn
        .randr_get_crtc_info(info.crtc, resources.config_timestamp)?
        .reply()?;
      if crtc.status != SetConfig::SUCCESS || !crtc.outputs.contains(&id) {
        return Err("RandR configuration changed".into());
      }
      output.geometry = Some((crtc.width.into(), crtc.height.into(), crtc.x, crtc.y));
    }
    outputs.push(output);
  }
  Ok(outputs)
}
