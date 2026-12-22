use super::{Result, Vst3Error, check};
use crate::{PluginFormat, PluginInfo};
use ::vst3::{ComPtr, Interface, Steinberg::*};
use libloading::Library;
use std::{
    ffi::{c_char, c_void},
    path::{Path, PathBuf},
    ptr,
};

#[cfg_attr(not(windows), allow(dead_code))]
fn strip_windows_verbatim(raw: &str) -> Option<String> {
    let rest = raw.strip_prefix(r"\\?\")?;
    let bytes = rest.as_bytes();
    let stripped = if matches!(bytes, [b'A'..=b'Z' | b'a'..=b'z', b':', b'\\', ..]) {
        rest.to_owned()
    } else if bytes.len() > 4 && bytes[..4].eq_ignore_ascii_case(br"unc\") {
        format!(r"\\{}", &rest[4..])
    } else {
        return None;
    };
    // Keep verbatim prefix for paths that may exceed legacy Windows MAX_PATH.
    if stripped.encode_utf16().count() >= 260 {
        return None;
    }
    Some(stripped)
}

pub(super) fn normalize_path(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    if let Some(raw) = path.to_str()
        && let Some(stripped) = strip_windows_verbatim(raw)
    {
        return PathBuf::from(stripped);
    }
    path
}

fn binary(path: &Path) -> Result<PathBuf> {
    if !path.is_dir() {
        return Ok(path.to_owned());
    }
    let name = path.file_name().ok_or(Vst3Error::Missing)?;
    let contents = path.join("Contents");
    #[cfg(windows)]
    let file = contents
        .join(match std::env::consts::ARCH {
            "x86" => "x86-win",
            "aarch64" => "arm64-win",
            _ => "x86_64-win",
        })
        .join(name);
    #[cfg(target_os = "macos")]
    let file = contents.join("MacOS").join(name).with_extension("");
    #[cfg(not(any(windows, target_os = "macos")))]
    let file = contents
        .join(format!("{}-linux", std::env::consts::ARCH))
        .join(name)
        .with_extension("so");
    Ok(file)
}

type Exit = unsafe extern "system" fn() -> bool;

struct Loaded {
    exit: Option<Exit>,
    _library: Library,
}
impl Drop for Loaded {
    fn drop(&mut self) {
        // The factory and all its classes have released their references.
        if let Some(exit) = self.exit {
            unsafe { exit() };
        }
    }
}

pub(super) struct Module {
    pub path: PathBuf,
    factory: ComPtr<IPluginFactory>,
    _loaded: Loaded,
}

fn string(bytes: &[c_char]) -> String {
    let bytes: Vec<_> = bytes
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| b as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn is_fx_subcategory(sub_categories: &str) -> bool {
    sub_categories
        .split('|')
        .any(|token| token.eq_ignore_ascii_case("Fx"))
}

fn uid(mut id: TUID) -> String {
    // Windows stores the first three GUID fields in little-endian order.
    if cfg!(windows) {
        id[..4].reverse();
        id[4..6].reverse();
        id[6..8].reverse();
    }
    id.iter().map(|&b| format!("{:02X}", b as u8)).collect()
}

impl Module {
    pub fn open(path: PathBuf) -> Result<Self> {
        let path = normalize_path(path);
        // Only trusted VST3 modules may be opened. Symbols use the SDK ABI
        // and remain mapped until the last COM reference has been released.
        unsafe {
            let library = Library::new(binary(&path)?)?;
            let factory_fn = *library
                .get::<unsafe extern "system" fn() -> *mut IPluginFactory>(b"GetPluginFactory\0")?;
            #[cfg(windows)]
            let (initialized, exit) = (
                library
                    .get::<unsafe extern "system" fn() -> bool>(b"InitDll\0")
                    .map_or(true, |init| init()),
                library.get::<Exit>(b"ExitDll\0").ok().map(|s| *s),
            );
            #[cfg(target_os = "linux")]
            let (initialized, exit, library) = {
                let init = *library
                    .get::<unsafe extern "system" fn(*mut c_void) -> bool>(b"ModuleEntry\0")?;
                let exit = *library.get::<Exit>(b"ModuleExit\0")?;
                let handle = libloading::os::unix::Library::from(library).into_raw();
                let library = Library::from(libloading::os::unix::Library::from_raw(handle));
                (init(handle), Some(exit), library)
            };
            #[cfg(target_os = "macos")]
            let (initialized, exit) = {
                let init = *library
                    .get::<unsafe extern "system" fn(*const c_void) -> bool>(b"bundleEntry\0")
                    .or_else(|_| library.get(b"BundleEntry\0"))?;
                let exit = *library
                    .get::<Exit>(b"bundleExit\0")
                    .or_else(|_| library.get(b"BundleExit\0"))?;
                (enter_bundle(&path, init), Some(exit))
            };
            if !initialized {
                return Err(Vst3Error::Call("module entry"));
            }
            let loaded = Loaded {
                exit,
                _library: library,
            };
            let factory = ComPtr::from_raw(factory_fn()).ok_or(Vst3Error::Missing)?;
            Ok(Self {
                path,
                factory,
                _loaded: loaded,
            })
        }
    }

    pub fn classes(&self) -> Vec<(TUID, PluginInfo)> {
        // The SDK writes fixed-size POD records. Bound string reads even
        // for modules that fill every byte without a trailing NUL.
        unsafe {
            let mut factory: PFactoryInfo = std::mem::zeroed();
            self.factory.getFactoryInfo(&mut factory);
            let vendor = string(&factory.vendor);
            (0..self.factory.countClasses())
                .filter_map(|i| {
                    let mut class: PClassInfo = std::mem::zeroed();
                    if self.factory.getClassInfo(i, &mut class) != kResultOk
                        || string(&class.category) != "Audio Module Class"
                    {
                        return None;
                    }
                    Some((
                        class.cid,
                        PluginInfo {
                            format: PluginFormat::Vst3,
                            path: self.path.clone(),
                            id: uid(class.cid),
                            name: string(&class.name),
                            vendor: vendor.clone(),
                        },
                    ))
                })
                .collect()
        }
    }

    pub fn effect_classes(&self) -> Vec<(TUID, PluginInfo)> {
        // Scanner discovery requires IPluginFactory2 to read subCategories;
        // explicit loading still uses unfiltered classes().
        unsafe {
            let Some(factory2) = self.factory.cast::<IPluginFactory2>() else {
                return Vec::new();
            };
            let mut factory: PFactoryInfo = std::mem::zeroed();
            self.factory.getFactoryInfo(&mut factory);
            let fallback_vendor = string(&factory.vendor);
            (0..self.factory.countClasses())
                .filter_map(|i| {
                    let mut class: PClassInfo2 = std::mem::zeroed();
                    if factory2.getClassInfo2(i, &mut class) != kResultOk
                        || string(&class.category) != "Audio Module Class"
                        || !is_fx_subcategory(&string(&class.subCategories))
                    {
                        return None;
                    }
                    let vendor = string(&class.vendor);
                    Some((
                        class.cid,
                        PluginInfo {
                            format: PluginFormat::Vst3,
                            path: self.path.clone(),
                            id: uid(class.cid),
                            name: string(&class.name),
                            vendor: if vendor.is_empty() {
                                fallback_vendor.clone()
                            } else {
                                vendor
                            },
                        },
                    ))
                })
                .collect()
        }
    }

    pub fn create<I: Interface>(&self, cid: &TUID) -> Result<ComPtr<I>> {
        let mut obj = ptr::null_mut::<c_void>();
        // Success transfers a single owned reference of the requested IID.
        unsafe {
            check(
                self.factory
                    .createInstance(cid.as_ptr(), I::IID.as_ptr().cast(), &mut obj),
                "createInstance",
            )?;
            ComPtr::from_raw(obj.cast()).ok_or(Vst3Error::Missing)
        }
    }
}

#[cfg(target_os = "macos")]
unsafe fn enter_bundle(
    path: &Path,
    entry: unsafe extern "system" fn(*const c_void) -> bool,
) -> bool {
    use std::os::unix::ffi::OsStrExt;
    type Ref = *const c_void;
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFURLCreateFromFileSystemRepresentation(
            allocator: Ref,
            bytes: *const u8,
            len: isize,
            dir: u8,
        ) -> Ref;
        fn CFBundleCreate(allocator: Ref, url: Ref) -> Ref;
        fn CFRelease(value: Ref);
    }
    let bytes = path.as_os_str().as_bytes();
    unsafe {
        let url = CFURLCreateFromFileSystemRepresentation(
            ptr::null(),
            bytes.as_ptr(),
            bytes.len() as isize,
            1,
        );
        if url.is_null() {
            return false;
        }
        let bundle = CFBundleCreate(ptr::null(), url);
        CFRelease(url);
        if bundle.is_null() {
            return false;
        }
        let ok = entry(bundle);
        CFRelease(bundle);
        ok
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn filters_vst3_fx_subcategories() {
        for sub in ["Fx", "Fx|EQ", "Fx|Dynamics", "Instrument|Fx", "fx|eq"] {
            assert!(super::is_fx_subcategory(sub), "expected keep for {sub:?}");
        }
        for sub in ["Instrument", "Instrument|Synth", "", "FxGenerator"] {
            assert!(!super::is_fx_subcategory(sub), "expected skip for {sub:?}");
        }
    }
    #[test]
    fn class_id_uses_portable_sdk_order() {
        assert_eq!(
            super::uid(::vst3::uid(0x01234567, 0x89abcdef, 0x01234567, 0x89abcdef)),
            "0123456789ABCDEF0123456789ABCDEF"
        );
    }
    #[test]
    fn strips_windows_verbatim_prefix_for_drive_and_unc_paths() {
        assert_eq!(
            super::strip_windows_verbatim(
                r"\\?\C:\Program Files\Common Files\VST3\XLN Audio\Addictive Drums 2.vst3"
            )
            .as_deref(),
            Some(r"C:\Program Files\Common Files\VST3\XLN Audio\Addictive Drums 2.vst3")
        );
        assert_eq!(
            super::strip_windows_verbatim(r"\\?\c:\Plugins\Test.vst3").as_deref(),
            Some(r"c:\Plugins\Test.vst3")
        );
        assert_eq!(
            super::strip_windows_verbatim(r"\\?\UNC\server\share\VST3\Test.vst3").as_deref(),
            Some(r"\\server\share\VST3\Test.vst3")
        );
        assert_eq!(
            super::strip_windows_verbatim(r"\\?\unc\server\share\VST3\Test.vst3").as_deref(),
            Some(r"\\server\share\VST3\Test.vst3")
        );
        assert_eq!(
            super::strip_windows_verbatim(
                r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\VST3\Test.vst3"
            ),
            None
        );
        assert_eq!(
            super::strip_windows_verbatim(r"C:\Program Files\Common Files\VST3\Test.vst3"),
            None
        );
        assert_eq!(
            super::strip_windows_verbatim(r"\\server\share\VST3\Test.vst3"),
            None
        );
        let long = format!(r"\\?\C:\{}\Test.vst3", "a".repeat(260));
        assert_eq!(super::strip_windows_verbatim(&long), None);
    }
}
