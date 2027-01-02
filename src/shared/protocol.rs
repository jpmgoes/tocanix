//! Private, multiplexed stdio. Frame bytes follow the JSON header directly.
// No filesystem socket to discover, no TCP listener and no images on disk.
use super::*;
use crate::{activity::Entry, locale::Language};
use serde::de::DeserializeOwned;
use std::io::{Read, Write};

#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Job {
    Get,
    Remove,
    Restore,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Package {
    pub installed: Installed,
    pub defaults: String,
    pub licensed: bool,
    pub restore: bool,
}

/// File identity and change time of the server's atomic library snapshot.
pub type Revision = (u64, i64, i64, u64);

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    pub revision: Revision,
    pub changed: Option<Vec<Profile>>,
    pub running: Vec<Profile>,
}

#[derive(Serialize, Deserialize)]
pub enum Request {
    Hello,
    Load,
    Scan(Option<Revision>),
    Save(Profile, Box<Option<Profile>>),
    Mute(bool),
    Language(Language),
    Theme(usize),
    Layout(String, bool),
    Package(Engine),
    Latest(Engine),
    Manage(Engine, Job),
    Defaults(Engine, String),
    Start(Profile),
    Extensions(Profile),
    Addon(Profile, Value),
    Stop(Profile),
    Check(String),
    Command(Profile, String, Value, Option<String>),
    Clipboard(Profile, Option<String>, Value),
    Pointer(Profile, Option<String>, u32, u32),
    Favicons(Profile, Vec<String>),
    Frame(Profile, Option<String>),
    Tabs(Profile, Option<String>),
    Thumbnail(Profile, String, bool),
}

#[derive(Serialize, Deserialize)]
pub enum Reply {
    Agent(AgentEvent),
    Log(Entry),
    Step(u64, String),
    Failure(u64, String),
    Data(u64, Value),
    Jpeg(u64, Value, usize),
    Image(u64, Value, u32, u32),
}

pub fn write(out: &mut impl Write, header: &impl Serialize, bytes: &[u8]) -> Result<()> {
    let json = serde_json::to_vec(header)?;
    ensure!(
        json.len() <= 16 * 1024 * 1024 && bytes.len() <= 96 * 1024 * 1024,
        l::incomplete()
    );
    out.write_all(&(json.len() as u32).to_be_bytes())?;
    out.write_all(&json)?;
    out.write_all(bytes)?;
    out.flush()?;
    Ok(())
}
pub fn read<T: DeserializeOwned>(input: &mut impl Read) -> Result<T> {
    let mut len = [0; 4];
    input.read_exact(&mut len)?;
    let n = u32::from_be_bytes(len) as usize;
    ensure!(n <= 16 * 1024 * 1024, l::incomplete());
    let mut json = vec![0; n];
    input.read_exact(&mut json)?;
    Ok(serde_json::from_slice(&json)?)
}
pub fn pixels(input: &mut impl Read, w: u32, h: u32) -> Result<image::RgbaImage> {
    ensure!(
        w > 0 && h > 0 && (w as u64) * (h as u64) <= 24 * 1024 * 1024,
        l::no_image()
    );
    let mut buf = vec![0; (w * h * 4) as usize];
    input.read_exact(&mut buf)?;
    image::RgbaImage::from_raw(w, h, buf).context(l::no_image())
}
