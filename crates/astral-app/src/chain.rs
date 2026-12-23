use astral_plugin_host::{
    ClapEditor, ClapError, ClapPlugin, PluginFormat, Vst3Editor, Vst3Plugin, Vst3State,
    preset::{ChainPreset, PresetSlot},
};
use std::path::PathBuf;

pub fn run(mut args: impl Iterator<Item = String>) -> Result<(), Box<dyn std::error::Error>> {
    let mut load = None;
    let mut save = None;
    let mut paths = Vec::new();
    while let Some(flag) = args.next() {
        let path = PathBuf::from(
            args.next()
                .filter(|s| !s.starts_with("--"))
                .ok_or("Missing path")?,
        );
        match flag.as_str() {
            "--save-chain" if save.is_none() => save = Some(path),
            "--load-chain" if load.is_none() => load = Some(path),
            "--open-editor" | "--plugin" => {
                paths.push((path.canonicalize()?, flag == "--open-editor"))
            }
            _ => return Err(format!("Invalid chain option {flag}").into()),
        }
    }
    let mut preset = ChainPreset::default();
    let mut missing = Vec::new();
    let mut edit = Vec::new();
    if let Some(path) = load {
        preset = ChainPreset::load(&path)?;
        edit.resize(preset.slots.len(), false);
        let mut matched = vec![false; preset.slots.len()];
        let index = astral_plugin_host::scan_plugins(None);
        for slot in &mut preset.slots {
            missing.push(
                slot.resolve(&index) == astral_plugin_host::preset::Resolution::MissingPlugin,
            );
        }
        for (path, show) in paths {
            let index = preset
                .slots
                .iter()
                .enumerate()
                .position(|(i, s)| !matched[i] && s.path == path)
                .ok_or("Plugin path missing from preset")?;
            matched[index] = true;
            edit[index] = show;
        }
    } else {
        if paths.is_empty() {
            return Err("Specify --plugin, --open-editor or --load-chain".into());
        }
        for (path, show) in paths {
            preset.slots.push(PresetSlot {
                format: PluginFormat::from_path(&path).ok_or("Expected .clap or .vst3")?,
                path,
                name: String::new(),
                id: String::new(),
                bypass: false,
                wet_dry: 1.0,
                state: None,
                component_state: None,
                controller_state: None,
            });
            edit.push(show);
        }
    }
    for (i, (slot, show)) in preset.slots.iter_mut().zip(edit).enumerate() {
        if missing.get(i) == Some(&true) {
            println!("Missing: {}", slot.name);
            continue;
        }
        instantiate(slot, show, save.is_some())?;
        println!(
            "{} bypass={} wet_dry={}",
            slot.name, slot.bypass, slot.wet_dry
        );
    }
    if let Some(path) = save {
        preset.save(&path)?;
    }
    Ok(())
}
#[derive(Clone)]
pub enum Editor {
    Sandbox(astral_vst_host::insert::Handle),
    Vst3(Vst3Editor, bool),
    Clap(ClapEditor, bool),
}
impl Editor {
    pub fn focus(&self) -> bool {
        match self {
            Self::Sandbox(_) => false,
            Self::Vst3(editor, _) => editor.focus(),
            Self::Clap(editor, _) => editor.focus(),
        }
    }
    pub fn set_owner(&self, owner: Option<isize>) {
        match self {
            Self::Sandbox(_) => {}
            Self::Vst3(editor, _) => editor.set_owner(owner),
            Self::Clap(editor, _) => editor.set_owner(owner),
        }
    }
    pub fn run(
        self,
        slot: &mut PresetSlot,
        rate: u32,
        max: usize,
        owner: Option<isize>,
    ) -> crate::console::Result {
        match self {
            Self::Sandbox(_) => {
                return Err("Use the running worker to open a sandbox editor".into());
            }
            Self::Vst3(editor, _) => {
                let initial = slot
                    .component_state
                    .take()
                    .map(|component_state| Vst3State {
                        component_state,
                        controller_state: slot.controller_state.take(),
                    });
                #[cfg(windows)]
                let data = editor.run_with_owner(initial, rate, max, owner, None)?;
                #[cfg(not(windows))]
                let data = {
                    let _ = owner;
                    editor.run(initial, rate, max)?
                };
                slot.component_state = Some(data.component_state);
                slot.controller_state = data.controller_state;
            }
            Self::Clap(mut editor, _) => {
                editor.open_editor_with_owner(owner)?;
                slot.state = match editor.get_state() {
                    Ok(data) => Some(data),
                    Err(ClapError::NoState) => None,
                    Err(err) => return Err(err.into()),
                };
            }
        }
        Ok(())
    }
}
pub type Loaded = (Box<dyn astral_engine::AudioPlugin>, Editor);
pub fn instantiate(
    slot: &mut PresetSlot,
    show: bool,
    capture: bool,
) -> Result<Loaded, Box<dyn std::error::Error>> {
    let id = (!slot.id.is_empty()).then_some(slot.id.as_str());
    match slot.format {
        PluginFormat::Vst3 => {
            let mut p = Vst3Plugin::load(&slot.path, id)?;
            slot.name.clone_from(&p.info().name);
            slot.id.clone_from(&p.info().id);
            if let Some(bytes) = &slot.component_state {
                p.set_state(bytes, slot.controller_state.as_deref())?;
            }
            if show {
                p.open_editor()?;
            }
            if capture {
                let data = p.get_state()?;
                slot.component_state = Some(data.component_state);
                slot.controller_state = data.controller_state;
            }
            let editor = Editor::Vst3(p.editor(), p.has_sidechain());
            Ok((Box::new(p), editor))
        }
        PluginFormat::Clap => {
            let mut p = ClapPlugin::load(&slot.path, id)?;
            slot.name.clone_from(&p.info().name);
            slot.id.clone_from(&p.info().id);
            if let Some(bytes) = &slot.state {
                p.set_state(bytes)?;
            }
            if show {
                p.open_editor()?;
            }
            if capture {
                slot.state = match p.get_state() {
                    Ok(bytes) => Some(bytes),
                    Err(ClapError::NoState) => {
                        eprintln!("{} has no CLAP state extension", slot.name);
                        None
                    }
                    Err(e) => return Err(e.into()),
                };
            }
            let editor = Editor::Clap(p.editor(), p.has_sidechain());
            Ok((Box::new(p), editor))
        }
    }
}
