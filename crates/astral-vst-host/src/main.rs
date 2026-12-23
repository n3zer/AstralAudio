#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use astral_plugin_host::{PluginFormat, Vst3Error, Vst3Plugin};
use astral_vst_host::protocol::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    env,
    fs::OpenOptions,
    io::{self, Read, Write},
};

fn error(code: &str, message: impl ToString) -> Response {
    Response::Err {
        code: code.into(),
        message: message.to_string(),
    }
}

fn plugin_error(e: Vst3Error) -> Response {
    error("plugin_error", e)
}

#[cfg(windows)]
mod audio;

#[derive(Default)]
struct Session {
    #[cfg(windows)]
    audio: Option<audio::Audio>,
    plugin: Option<Vst3Plugin>,
    config: (u32, usize),
}

impl Session {
    fn handle(&mut self, request: Request) -> Result<Payload, Response> {
        #[cfg(windows)]
        match request {
            Request::Shutdown | Request::DetachAudio => {
                if let Some(audio) = self.audio.take() {
                    self.plugin = audio.detach();
                }
                return Ok(Payload::Ack);
            }
            Request::Ping => return Ok(Payload::Pong),
            Request::AttachAudio { .. } if self.audio.is_some() => {
                return Err(error("attached", "detach audio first"));
            }
            Request::Load { .. } => {}
            _ => {
                if let Some(audio) = &mut self.audio {
                    return audio.control(request);
                }
            }
        }
        match request {
            Request::Ping => return Ok(Payload::Pong),
            Request::Shutdown => return Ok(Payload::Ack),
            Request::Load {
                path,
                class_id,
                sample_rate,
                block_size,
            } => {
                if PluginFormat::from_path(&path) != Some(PluginFormat::Vst3)
                    || sample_rate == 0
                    || !(1..=i32::MAX as usize).contains(&block_size)
                {
                    return Err(error(
                        "invalid_request",
                        "expected .vst3 path and valid processing configuration",
                    ));
                }
                let mut plugin = Vst3Plugin::load(&path, class_id.as_deref())
                    .map_err(|e| error("load_failed", e))?;
                plugin
                    .try_prepare(sample_rate, block_size)
                    .map_err(|e| error("load_failed", e))?;
                #[cfg(windows)]
                {
                    self.audio = None;
                }
                self.config = (sample_rate, block_size);
                self.plugin = Some(plugin);
                return Ok(Payload::Ack);
            }
            _ => {}
        }
        #[cfg(windows)]
        if matches!(request, Request::AttachAudio { .. }) {
            self.audio = Some(audio::Audio::attach(
                &mut self.plugin,
                self.config,
                &request,
            )?);
            return Ok(Payload::Ack);
        }
        let p = self
            .plugin
            .as_mut()
            .ok_or_else(|| error("not_loaded", "load a plugin first"))?;
        control(p, request, false)
    }
}

fn control(p: &mut Vst3Plugin, request: Request, attached: bool) -> Result<Payload, Response> {
    match request {
        Request::GetInfo => Ok(Payload::Info {
            name: p.info().name.clone(),
            vendor: p.info().vendor.clone(),
            latency_samples: p.current_latency().map_err(plugin_error)?,
            param_count: p.parameters().len(),
            has_sidechain: p.has_sidechain(),
        }),
        Request::ListParams => Ok(Payload::Params(
            p.parameters()
                .iter()
                .map(|x| Param {
                    id: x.id,
                    name: x.name.clone(),
                    min: x.min,
                    max: x.max,
                    default: x.default,
                })
                .collect(),
        )),
        Request::GetParam { id } => p.get_param(id).map(Payload::Value).map_err(plugin_error),
        Request::SetParam { id, value } => {
            p.set_param(id, value).map_err(plugin_error)?;
            if attached && !p.queue_processor_edit(id, value) {
                return Err(error("plugin_error", "invalid processor edit"));
            }
            Ok(Payload::Ack)
        }
        Request::GetState => {
            let s = p.get_state().map_err(plugin_error)?;
            Ok(Payload::State(State {
                component: STANDARD.encode(s.component_state),
                controller: s.controller_state.map(|b| STANDARD.encode(b)),
            }))
        }
        Request::SetState { bytes } => {
            let decode = |s: String| STANDARD.decode(s).map_err(|e| error("invalid_state", e));
            let component = decode(bytes.component)?;
            let controller = bytes.controller.map(decode).transpose()?;
            p.set_state(&component, controller.as_deref())
                .map_err(plugin_error)?;
            Ok(Payload::Ack)
        }
        _ => Err(error("invalid_request", "unsupported command")),
    }
}

fn serve(mut reader: impl Read, mut writer: impl Write) -> Result<(), FrameError> {
    let mut session = Session::default();
    loop {
        let request = match read_frame(&mut reader) {
            Ok(req) => req,
            Err(FrameError::Json(e)) => {
                write_frame(&mut writer, &error("invalid_request", e))?;
                continue;
            }
            Err(FrameError::TooLarge) => {
                return write_frame(&mut writer, &error("too_large", "frame exceeds 16 MiB"));
            }
            Err(e) => return Err(e),
        };
        let shutdown = matches!(request, Request::Shutdown);
        let response = session.handle(request).map_or_else(|e| e, Response::Ok);
        match write_frame(&mut writer, &response) {
            Err(FrameError::TooLarge) => {
                write_frame(&mut writer, &error("too_large", "response exceeds 16 MiB"))?
            }
            result => result?,
        }
        if shutdown {
            return Ok(());
        }
    }
}

#[test]
fn malformed_command_does_not_desynchronize_pipe() -> Result<(), FrameError> {
    let mut input = Vec::new();
    write_frame(&mut input, &"Unknown")?;
    write_frame(&mut input, &Request::Shutdown)?;
    let mut output = Vec::new();
    serve(input.as_slice(), &mut output)?;
    let mut replies = output.as_slice();
    assert!(
        matches!(read_frame::<Response>(&mut replies)?,Response::Err{code,..} if code=="invalid_request")
    );
    assert_eq!(read_frame::<Response>(replies)?, Response::Ok(Payload::Ack));
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let usage = r"usage: astral-vst-host --pipe \\.\pipe\<name>";
    let [flag, path] = args.as_slice() else {
        return Err(usage.into());
    };
    if flag != "--pipe" || !path.to_string_lossy().starts_with(r"\\.\pipe\") {
        return Err(usage.into());
    }
    let pipe = OpenOptions::new().read(true).write(true).open(path)?;
    match serve(&pipe, &pipe) {
        Err(FrameError::Io(e))
            if matches!(
                e.kind(),
                io::ErrorKind::UnexpectedEof
                    | io::ErrorKind::BrokenPipe
                    | io::ErrorKind::ConnectionReset
            ) || matches!(e.raw_os_error(), Some(232 | 233)) =>
        {
            Ok(())
        }
        result => Ok(result?),
    }
}
