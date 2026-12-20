use crate::console::write_atomic;
use std::{
    fs,
    path::{Path, PathBuf},
};

const MAX_SCENE_NAME_LEN: usize = 120;

fn is_reserved_windows_name(stem: &str) -> bool {
    let upper = stem.to_ascii_uppercase();
    if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    if let Some(rest) = upper
        .strip_prefix("COM")
        .or_else(|| upper.strip_prefix("LPT"))
    {
        return rest.len() == 1 && matches!(rest.as_bytes()[0], b'1'..=b'9');
    }
    false
}

/// Sanitize a scene display name into a safe single-component filename stem.
/// Rejects empty names, path traversal/separators, and reserved Windows device names.
pub fn sanitize_scene_name(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Enter a scene name".into());
    }
    if trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
        return Err("Scene name cannot contain path separators or '..'".into());
    }
    let cleaned: String = trimmed
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') && !c.is_control())
        .collect();
    let cleaned = cleaned.trim().trim_end_matches(['.', ' ']).to_owned();
    if cleaned.is_empty() || cleaned == "." {
        return Err("Enter a valid scene name".into());
    }
    let stem = cleaned.split('.').next().unwrap_or(&cleaned);
    if is_reserved_windows_name(stem) {
        return Err("Scene name is reserved by Windows".into());
    }
    if cleaned.chars().count() > MAX_SCENE_NAME_LEN {
        return Err("Scene name is too long".into());
    }
    Ok(cleaned)
}

pub fn scene_path(dir: &Path, name: &str) -> Result<(String, PathBuf), String> {
    let clean = sanitize_scene_name(name)?;
    let path = dir.join(format!("{clean}.json"));
    Ok((clean, path))
}

pub fn existing_scene_path(dir: &Path, name: &str) -> Result<(String, PathBuf), String> {
    let (clean, path) = scene_path(dir, name)?;
    if !path.is_file() {
        return Err(format!("Scene '{clean}' not found"));
    }
    Ok((clean, path))
}

pub fn list_scenes(dir: &Path) -> Result<Vec<String>, String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.to_string()),
    };
    let mut names = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_json = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
        if !is_json {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            names.push(stem.to_owned());
        }
    }
    names.sort_by(|a, b| {
        a.to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b))
    });
    Ok(names)
}

pub fn save_scene(dir: &Path, name: &str, bytes: &[u8]) -> Result<String, String> {
    let (clean, path) = scene_path(dir, name)?;
    write_atomic(&path, bytes).map_err(|err| err.to_string())?;
    Ok(clean)
}

pub fn delete_scene(dir: &Path, name: &str) -> Result<String, String> {
    let (clean, path) = existing_scene_path(dir, name)?;
    fs::remove_file(&path).map_err(|err| err.to_string())?;
    Ok(clean)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_blocks_traversal_strips_invalid_and_rejects_empty() {
        assert!(sanitize_scene_name("").is_err());
        assert!(sanitize_scene_name("   \t\n  ").is_err());
        assert!(sanitize_scene_name(".").is_err());
        assert!(sanitize_scene_name("..").is_err());
        assert!(sanitize_scene_name("../foo").is_err());
        assert!(sanitize_scene_name("..\\foo").is_err());
        assert!(sanitize_scene_name("sub/scene").is_err());
        assert!(sanitize_scene_name("sub\\scene").is_err());
        assert!(sanitize_scene_name("foo..bar").is_err());
        assert!(sanitize_scene_name(":::***???").is_err());
        assert!(sanitize_scene_name("CON").is_err());
        assert!(sanitize_scene_name("nul.bak").is_err());
        assert!(sanitize_scene_name("com1").is_err());
        assert!(sanitize_scene_name(&"a".repeat(MAX_SCENE_NAME_LEN + 1)).is_err());

        assert_eq!(
            sanitize_scene_name("  Live Stream  ").unwrap(),
            "Live Stream"
        );
        assert_eq!(sanitize_scene_name("Mic: A<B>|C*?\".").unwrap(), "Mic ABC");
        assert_eq!(
            sanitize_scene_name("Headphones\0EQ").unwrap(),
            "HeadphonesEQ"
        );
    }
}
