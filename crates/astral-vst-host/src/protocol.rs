use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    io::{self, Read, Write},
    path::PathBuf,
};

pub const MAX_FRAME: usize = 16 * 1024 * 1024;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum Request {
    Ping,
    AttachAudio {
        shm_name: String,
        work_ready_event: String,
        work_done_event: String,
        max_block_size: u32,
        channels: u32,
    },
    DetachAudio,
    Load {
        path: PathBuf,
        class_id: Option<String>,
        sample_rate: u32,
        block_size: usize,
    },
    OpenEditor,
    CloseEditor,
    EditorStatus,
    GetInfo,
    ListParams,
    GetParam {
        id: u32,
    },
    SetParam {
        id: u32,
        value: f64,
    },
    GetState,
    SetState {
        bytes: State,
    },
    Shutdown,
}

/// Both chunks are standard padded base64. A missing controller differs from an empty chunk.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub component: String,
    pub controller: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Param {
    pub id: u32,
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub default: f64,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum Payload {
    Pong,
    Editor(bool),
    Ack,
    Info {
        name: String,
        vendor: String,
        latency_samples: usize,
        param_count: usize,
        #[serde(default)]
        has_sidechain: bool,
    },
    Params(Vec<Param>),
    Value(f64),
    State(State),
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum Response {
    Ok(Payload),
    Err { code: String, message: String },
}

#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("frame exceeds 16 MiB")]
    TooLarge,
}

pub(crate) fn buffer(header: [u8; 4]) -> Result<Vec<u8>, FrameError> {
    let n = u32::from_le_bytes(header) as usize;
    if n > MAX_FRAME {
        return Err(FrameError::TooLarge);
    }
    Ok(vec![0; n])
}

pub fn read_frame<T: DeserializeOwned>(mut reader: impl Read) -> Result<T, FrameError> {
    let mut header = [0; 4];
    reader.read_exact(&mut header)?;
    let mut data = buffer(header)?;
    reader.read_exact(&mut data)?;
    Ok(serde_json::from_slice(&data)?)
}

pub(crate) fn encode(value: &impl Serialize) -> Result<Vec<u8>, FrameError> {
    let mut frame = vec![0; 4];
    serde_json::to_writer(&mut frame, value)?;
    let len = frame.len() - 4;
    if len > MAX_FRAME {
        return Err(FrameError::TooLarge);
    }
    frame[..4].copy_from_slice(&(len as u32).to_le_bytes());
    Ok(frame)
}

pub fn write_frame(mut writer: impl Write, value: &impl Serialize) -> Result<(), FrameError> {
    writer.write_all(&encode(value)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() -> Result<(), FrameError> {
        let request = Request::SetState {
            bytes: State {
                component: "AP8=".into(),
                controller: None,
            },
        };
        let mut data = Vec::new();
        write_frame(&mut data, &request)?;
        write_frame(&mut data, &Request::Ping)?;
        let mut input = data.as_slice();
        assert_eq!(read_frame::<Request>(&mut input)?, request);
        assert_eq!(input, b"\x06\0\0\0\"Ping\"");
        assert_eq!(read_frame::<Request>(input)?, Request::Ping);
        Ok(())
    }
    #[test]
    fn oversized() {
        assert!(matches!(
            read_frame::<Request>(&u32::MAX.to_le_bytes()[..]),
            Err(FrameError::TooLarge)
        ));
        let mut out = Vec::new();
        assert!(matches!(
            write_frame(&mut out, &"x".repeat(MAX_FRAME)),
            Err(FrameError::TooLarge)
        ));
        assert!(out.is_empty());
    }
    #[test]
    fn truncated() {
        for data in [&b"\x04\0"[..], b"\x04\0\0\0ab"] {
            assert!(
                matches!(read_frame::<Request>(data),Err(FrameError::Io(e)) if e.kind()==io::ErrorKind::UnexpectedEof)
            );
        }
    }
}
