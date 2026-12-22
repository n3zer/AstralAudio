use crate::console::Device;
use astral_io::apps::AppAudioError;
use astral_io::shm::v2::CABLE_COUNT;
use astral_plugin_host::preset::{Role, SessionPreset};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSelection {
    pub pid: u32,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exe_path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppBinding {
    pub pid: u32,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exe_path: Option<String>,
    /// 0-based virtual cable index (0..8) auto-assigned from the pool.
    pub cable_id: u8,
}

pub trait EndpointRouter {
    fn route_to_cable(&mut self, pid: u32, cable_id: u8) -> Result<(), AppAudioError>;
    fn reset_to_default(&mut self, pid: u32) -> Result<(), AppAudioError>;
    fn find_pids_for_exe(&self, exe_path: &str) -> Vec<u32> {
        let _ = exe_path;
        Vec::new()
    }
}

pub struct WindowsEndpointRouter;

impl EndpointRouter for WindowsEndpointRouter {
    fn route_to_cable(&mut self, pid: u32, cable_id: u8) -> Result<(), AppAudioError> {
        let endpoint_id = astral_io::apps::cable_render_endpoint_id(cable_id)?;
        astral_io::apps::set_app_render_endpoint(pid, Some(&endpoint_id))
    }

    fn reset_to_default(&mut self, pid: u32) -> Result<(), AppAudioError> {
        astral_io::apps::set_app_render_endpoint(pid, None)
    }

    fn find_pids_for_exe(&self, exe_path: &str) -> Vec<u32> {
        astral_io::apps::find_app_session_pids_by_exe(exe_path).unwrap_or_else(|err| {
            eprintln!("[app-pool] Cannot find sessions for {exe_path:?}: {err}");
            Vec::new()
        })
    }
}

fn reset_binding(binding: &AppBinding, router: &mut impl EndpointRouter) -> Result<(), String> {
    let live_pids = binding
        .exe_path
        .as_deref()
        .map(|exe| router.find_pids_for_exe(exe))
        .unwrap_or_default();
    let mut candidates = Vec::with_capacity(live_pids.len() + 1);
    candidates.push((binding.pid, live_pids.contains(&binding.pid)));
    for pid in live_pids {
        if pid != binding.pid {
            candidates.push((pid, true));
        }
    }

    let mut any_live_ok = false;
    let mut primary_ok = false;
    let mut first_live_err: Option<String> = None;
    let mut primary_err: Option<String> = None;

    for (pid, is_live) in candidates {
        let result = router.reset_to_default(pid);
        eprintln!(
            "[app-pool] clear name={:?} pid={pid} live={is_live} exe={:?} -> {result:?}",
            binding.name, binding.exe_path
        );
        match result {
            Ok(()) => {
                if pid == binding.pid {
                    primary_ok = true;
                }
                if is_live {
                    any_live_ok = true;
                }
            }
            Err(err) => {
                let msg = format!("Could not reset {} (PID {pid}): {err}", binding.name);
                if pid == binding.pid {
                    primary_err = Some(msg.clone());
                }
                if is_live && first_live_err.is_none() {
                    first_live_err = Some(msg);
                }
            }
        }
    }

    if let Some(err) = first_live_err {
        return Err(err);
    }
    if primary_ok || any_live_ok {
        return Ok(());
    }
    Err(primary_err.unwrap_or_else(|| format!("Could not reset {}", binding.name)))
}

#[derive(Serialize, Deserialize)]
struct ActiveRoute {
    pid: u32,
    exe_path: Option<String>,
    cable_id: u8,
}

fn write_routes(path: &Path, routes: &[ActiveRoute]) -> io::Result<()> {
    if routes.is_empty() {
        return match fs::remove_file(path) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        };
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&serde_json::to_vec(routes)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, path)
}

#[derive(Default)]
pub struct AppPool {
    bindings: HashMap<u32, AppBinding>,
    journal: Option<PathBuf>,
}

impl AppPool {
    pub fn recover(path: PathBuf, router: &mut impl EndpointRouter) -> Self {
        let pool = Self {
            journal: Some(path.clone()),
            ..Self::default()
        };
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return pool,
            Err(err) => {
                eprintln!("[app-pool] Cannot read {}: {err}", path.display());
                return pool;
            }
        };
        match serde_json::from_slice::<Vec<ActiveRoute>>(&bytes) {
            Ok(routes) => {
                for route in routes {
                    let binding = AppBinding {
                        pid: route.pid,
                        name: "previous app".into(),
                        exe_path: route.exe_path,
                        cable_id: route.cable_id,
                    };
                    if let Err(err) = reset_binding(&binding, router) {
                        eprintln!("[app-pool] Recovery failed: {err}");
                    }
                }
            }
            Err(err) => eprintln!("[app-pool] Ignoring invalid {}: {err}", path.display()),
        }
        pool.update_journal(None);
        pool
    }

    fn update_journal(&self, pending: Option<ActiveRoute>) {
        let Some(path) = &self.journal else { return };
        let routes: Vec<_> = self
            .bindings
            .values()
            .map(|binding| ActiveRoute {
                pid: binding.pid,
                exe_path: binding.exe_path.clone(),
                cable_id: binding.cable_id,
            })
            .chain(pending)
            .collect();
        if let Err(err) = write_routes(path, &routes) {
            eprintln!("[app-pool] Cannot update {}: {err}", path.display());
        }
    }

    pub fn get(&self, channel_id: u32) -> Option<&AppBinding> {
        self.bindings.get(&channel_id)
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }

    fn pick_cable(
        &self,
        channel_id: u32,
        session: &SessionPreset,
        devices: &HashMap<u32, Device>,
    ) -> Result<u8, String> {
        let mut used_render = HashSet::new();
        let mut used_capture = HashSet::new();
        for ch in &session.channels {
            let Some(dev) = devices.get(&ch.id) else {
                continue;
            };
            if !dev.expose_as_virtual_device {
                continue;
            }
            let Some(id) = dev.virtual_cable_id else {
                continue;
            };
            if ch.role == Role::Input {
                if ch.id != channel_id || !self.bindings.contains_key(&channel_id) {
                    used_render.insert(id);
                }
            } else {
                used_capture.insert(id);
            }
        }
        for (&cid, binding) in &self.bindings {
            if cid != channel_id {
                used_render.insert(binding.cable_id);
            }
        }
        if let Some(existing) = self.bindings.get(&channel_id)
            && usize::from(existing.cable_id) < CABLE_COUNT
            && !used_render.contains(&existing.cable_id)
        {
            return Ok(existing.cable_id);
        }
        // Prefer cables whose capture side is also free to avoid confusing duplex labels.
        (0..CABLE_COUNT as u8)
            .find(|id| !used_render.contains(id) && !used_capture.contains(id))
            .or_else(|| (0..CABLE_COUNT as u8).find(|id| !used_render.contains(id)))
            .ok_or_else(|| {
                "All 8 virtual cables are in use. Free a manual cable or clear another app source."
                    .into()
            })
    }

    pub fn plan_assign(
        &self,
        channel_id: u32,
        app: &AppSelection,
        session: &SessionPreset,
        devices: &HashMap<u32, Device>,
    ) -> Result<u8, String> {
        if let Some((other_id, _)) = self
            .bindings
            .iter()
            .find(|(cid, binding)| **cid != channel_id && binding.pid == app.pid)
        {
            let other_name = session
                .channels
                .iter()
                .find(|c| c.id == *other_id)
                .map_or("another input", |c| c.name.as_str());
            return Err(format!("{} is already assigned to {other_name}", app.name));
        }

        self.pick_cable(channel_id, session, devices)
    }

    pub fn assign_on_cable(
        &mut self,
        channel_id: u32,
        app: AppSelection,
        cable_id: u8,
        router: &mut impl EndpointRouter,
        bind_device: impl FnOnce(Device) -> Result<(), String>,
    ) -> Result<(AppBinding, Option<String>), String> {
        let prev = self.bindings.get(&channel_id).cloned();

        // Keep both sides of a swap recoverable until the old endpoint is reset.
        self.update_journal(Some(ActiveRoute {
            pid: app.pid,
            exe_path: app.exe_path.clone(),
            cable_id,
        }));
        let route_result = router.route_to_cable(app.pid, cable_id);
        eprintln!(
            "[app-pool] set name={:?} pid={} exe={:?} cable=C{} -> {route_result:?}",
            app.name,
            app.pid,
            app.exe_path,
            cable_id + 1
        );
        if let Err(err) = route_result {
            self.update_journal(None);
            return Err(format!("Failed to route {}: {err}", app.name));
        }

        let device = Device {
            virtual_cable_id: Some(cable_id),
            expose_as_virtual_device: true,
            virtual_device_name: Some(app.name.clone()),
            ..Default::default()
        };
        if let Err(err) = bind_device(device) {
            if prev.as_ref().is_none_or(|old| old.pid != app.pid) {
                let _ = router.reset_to_default(app.pid);
            }
            if let Some(old) = &prev {
                let _ = router.route_to_cable(old.pid, old.cable_id);
            }
            self.update_journal(None);
            return Err(err);
        }

        let warning = if let Some(old) = prev
            && old.pid != app.pid
        {
            reset_binding(&old, router).err()
        } else {
            None
        };

        let binding = AppBinding {
            pid: app.pid,
            name: app.name,
            exe_path: app.exe_path,
            cable_id,
        };
        if self.bindings.insert(channel_id, binding.clone()).is_some() {
            self.update_journal(None);
        }
        Ok((binding, warning))
    }

    pub fn release(
        &mut self,
        channel_id: u32,
        router: &mut impl EndpointRouter,
    ) -> Result<Option<AppBinding>, String> {
        let Some(binding) = self.bindings.remove(&channel_id) else {
            return Ok(None);
        };
        let result = reset_binding(&binding, router);
        self.update_journal(None);
        result?;
        Ok(Some(binding))
    }

    pub fn release_all(&mut self, router: &mut impl EndpointRouter) -> Vec<u32> {
        let mut released: Vec<(u32, AppBinding)> = self.bindings.drain().collect();
        released.sort_by_key(|(cid, _)| *cid);
        let mut ids = Vec::with_capacity(released.len());
        for (cid, binding) in released {
            if let Err(err) = reset_binding(&binding, router) {
                eprintln!("Failed to reset {} on exit: {err}", binding.name);
            }
            ids.push(cid);
        }
        self.update_journal(None);
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::{channel, initial};
    use astral_plugin_host::preset::Role;

    #[derive(Default)]
    struct MockRouter {
        routes: HashMap<u32, u8>,
        resets: Vec<u32>,
        fail_route_pid: Option<u32>,
        fail_reset_pids: HashSet<u32>,
        exe_pids: HashMap<String, Vec<u32>>,
    }

    impl EndpointRouter for MockRouter {
        fn route_to_cable(&mut self, pid: u32, cable_id: u8) -> Result<(), AppAudioError> {
            if self.fail_route_pid == Some(pid) {
                return Err(AppAudioError::CableEndpointNotFound(cable_id + 1));
            }
            self.routes.insert(pid, cable_id);
            Ok(())
        }
        fn reset_to_default(&mut self, pid: u32) -> Result<(), AppAudioError> {
            if self.fail_reset_pids.contains(&pid) {
                return Err(AppAudioError::Com {
                    op: "SetPersistedDefaultAudioEndpoint",
                    code: 0x8007_0057,
                });
            }
            self.routes.remove(&pid);
            self.resets.push(pid);
            Ok(())
        }
        fn find_pids_for_exe(&self, exe_path: &str) -> Vec<u32> {
            self.exe_pids.get(exe_path).cloned().unwrap_or_default()
        }
    }

    fn app(pid: u32, name: &str) -> AppSelection {
        AppSelection {
            pid,
            name: name.into(),
            exe_path: Some(format!(r"C:\Apps\{name}.exe")),
        }
    }

    fn journal_path(case: &str) -> PathBuf {
        std::env::temp_dir().join(format!("astral-routes-{}-{case}.json", std::process::id()))
    }

    #[test]
    fn journal_tracks_assign_swap_rollback_and_release() -> Result<(), String> {
        let path = journal_path("updates");
        let read =
            || serde_json::from_slice::<serde_json::Value>(&fs::read(&path).unwrap()).unwrap();
        let mut router = MockRouter::default();
        let mut pool = AppPool::recover(path.clone(), &mut router);
        pool.assign_on_cable(1, app(10, "A"), 2, &mut router, |_| Ok(()))?;
        let first = serde_json::json!([{"pid":10, "exe_path":r"C:\Apps\A.exe", "cable_id":2}]);
        assert_eq!(read(), first);
        assert!(
            pool.assign_on_cable(1, app(20, "B"), 2, &mut router, |_| {
                assert_eq!(read().as_array().unwrap().len(), 2);
                Err("bind failed".into())
            })
            .is_err()
        );
        assert_eq!(read(), first);
        pool.assign_on_cable(1, app(20, "B"), 2, &mut router, |_| Ok(()))?;
        let swapped = serde_json::json!([{"pid":20, "exe_path":r"C:\Apps\B.exe", "cable_id":2}]);
        assert_eq!(read(), swapped);
        pool.assign_on_cable(2, app(30, "C"), 3, &mut router, |_| Ok(()))?;
        pool.release(2, &mut router)?;
        assert_eq!(read(), swapped);
        pool.release_all(&mut router);
        assert!(!path.exists());
        Ok(())
    }

    #[test]
    fn recovery_continues_after_errors_and_never_restores_routes() -> io::Result<()> {
        let path = journal_path("recover");
        fs::write(
            &path,
            r#"[{"pid":10,"exe_path":null,"cable_id":1},
            {"pid":20,"exe_path":"B.exe","cable_id":2}]"#,
        )?;
        let mut router = MockRouter::default();
        router.fail_reset_pids.insert(10);
        router.exe_pids.insert("B.exe".into(), vec![20, 21, 22]);
        let pool = AppPool::recover(path.clone(), &mut router);
        assert_eq!(router.resets, [20, 21, 22]);
        assert!(router.routes.is_empty());
        assert!(pool.is_empty());
        assert!(!path.exists());
        Ok(())
    }

    #[test]
    fn corrupt_journal_is_discarded_without_resets() -> io::Result<()> {
        let path = journal_path("corrupt");
        fs::write(&path, b"[{")?;
        let mut router = MockRouter::default();
        assert!(AppPool::recover(path.clone(), &mut router).is_empty());
        assert!(router.resets.is_empty());
        assert!(!path.exists());
        Ok(())
    }

    fn manual(cable_id: u8) -> Device {
        Device {
            virtual_cable_id: Some(cable_id),
            expose_as_virtual_device: true,
            virtual_device_name: None,
            ..Default::default()
        }
    }

    fn assign_to(
        pool: &mut AppPool,
        channel_id: u32,
        app: AppSelection,
        session: &SessionPreset,
        devices: &mut HashMap<u32, Device>,
        router: &mut MockRouter,
    ) -> Result<(AppBinding, Option<String>), String> {
        let cable_id = pool.plan_assign(channel_id, &app, session, devices)?;
        pool.assign_on_cable(channel_id, app, cable_id, router, |dev| {
            devices.insert(channel_id, dev);
            Ok(())
        })
    }

    #[test]
    fn pool_skips_manual_and_prefers_unused_capture_cables() -> Result<(), String> {
        let mut session = initial();
        session.channels.push(channel(4, Role::Input, "Input 2"));
        let mut devices = HashMap::new();
        // Manual render cable on Input 2 takes C1; Virtual Mic on Master takes C2 capture.
        devices.insert(4, manual(0));
        devices.insert(3, manual(1));

        let mut pool = AppPool::default();
        let mut router = MockRouter::default();
        let (binding, warn) = assign_to(
            &mut pool,
            1,
            app(100, "Spotify"),
            &session,
            &mut devices,
            &mut router,
        )?;
        assert_eq!(binding.cable_id, 2);
        assert!(warn.is_none());
        assert_eq!(router.routes.get(&100), Some(&2));
        Ok(())
    }

    #[test]
    fn hot_swap_reuses_cable_and_resets_previous_app() -> Result<(), String> {
        let session = initial();
        let mut devices = HashMap::new();
        let mut pool = AppPool::default();
        let mut router = MockRouter::default();

        let (first, _) = assign_to(
            &mut pool,
            1,
            app(100, "Spotify"),
            &session,
            &mut devices,
            &mut router,
        )?;
        assert_eq!(first.cable_id, 0);

        // Hot-swap App A -> App B reuses Cable 1 and resets App A.
        let (second, warn) = assign_to(
            &mut pool,
            1,
            app(200, "VLC"),
            &session,
            &mut devices,
            &mut router,
        )?;
        assert!(warn.is_none());
        assert_eq!(second.cable_id, 0);
        assert_eq!(devices[&1].virtual_cable_id, Some(0));
        assert_eq!(router.routes.get(&100), None);
        assert_eq!(router.routes.get(&200), Some(&0));
        assert_eq!(router.resets, vec![100]);

        // Failing to route App C preserves App B untouched.
        router.fail_route_pid = Some(300);
        let cable_id = pool.plan_assign(1, &app(300, "Broken"), &session, &devices)?;
        assert!(
            pool.assign_on_cable(1, app(300, "Broken"), cable_id, &mut router, |_| Ok(()))
                .is_err()
        );
        assert_eq!(pool.get(1).map(|b| b.pid), Some(200));
        assert_eq!(router.routes.get(&200), Some(&0));

        // Failing device bind rolls back new app and restores previous app.
        router.fail_route_pid = None;
        let cable_id = pool.plan_assign(1, &app(300, "RateFail"), &session, &devices)?;
        assert!(
            pool.assign_on_cable(1, app(300, "RateFail"), cable_id, &mut router, |_| {
                Err("48 kHz required".into())
            })
            .is_err()
        );
        assert_eq!(router.routes.get(&300), None);
        assert_eq!(router.routes.get(&200), Some(&0));
        assert_eq!(pool.get(1).map(|b| b.pid), Some(200));

        // Clean exit resets remaining bound app and returns released channel IDs.
        let released = pool.release_all(&mut router);
        assert_eq!(released, vec![1]);
        assert!(pool.is_empty());
        assert!(router.routes.is_empty());
        Ok(())
    }

    #[test]
    fn pool_errors_when_all_eight_cables_are_taken() {
        let mut session = initial();
        let mut devices = HashMap::new();
        for idx in 0..CABLE_COUNT as u8 {
            let cid = 10 + u32::from(idx);
            session
                .channels
                .push(channel(cid, Role::Input, &format!("Manual {idx}")));
            devices.insert(cid, manual(idx));
        }
        let pool = AppPool::default();
        let err = pool
            .plan_assign(1, &app(100, "Spotify"), &session, &devices)
            .unwrap_err();
        assert!(err.contains("All 8 virtual cables"));
        assert!(pool.is_empty());
    }

    #[test]
    fn rejects_duplicate_app_across_two_buses() -> Result<(), String> {
        let mut session = initial();
        session.channels.push(channel(4, Role::Input, "Input 2"));
        let mut devices = HashMap::new();
        let mut pool = AppPool::default();
        let mut router = MockRouter::default();
        assign_to(
            &mut pool,
            1,
            app(100, "Spotify"),
            &session,
            &mut devices,
            &mut router,
        )?;
        let err = pool
            .plan_assign(4, &app(100, "Spotify"), &session, &devices)
            .unwrap_err();
        assert!(err.contains("already assigned to Input"));
        Ok(())
    }

    #[test]
    fn falls_back_to_duplex_cable_when_all_others_busy() -> Result<(), String> {
        let mut session = initial();
        let mut devices = HashMap::new();
        for idx in 0..7u8 {
            let cid = 10 + u32::from(idx);
            session
                .channels
                .push(channel(cid, Role::Input, &format!("Manual {idx}")));
            devices.insert(cid, manual(idx));
        }
        // Master uses Cable 8 capture side; render side is still available.
        devices.insert(3, manual(7));
        let mut pool = AppPool::default();
        let mut router = MockRouter::default();
        let (binding, _) = assign_to(
            &mut pool,
            1,
            app(100, "Spotify"),
            &session,
            &mut devices,
            &mut router,
        )?;
        assert_eq!(binding.cable_id, 7);
        Ok(())
    }

    #[test]
    fn hot_swap_recovers_stale_pid_via_exe_path_and_resets_multi_process_app() -> Result<(), String>
    {
        let session = initial();
        let mut devices = HashMap::new();
        let mut pool = AppPool::default();
        let mut router = MockRouter::default();

        assign_to(
            &mut pool,
            1,
            app(100, "Spotify"),
            &session,
            &mut devices,
            &mut router,
        )?;
        // Simulate Spotify rotating its audio-session PID from 100 (now dead) to 150 and 151.
        router.fail_reset_pids.insert(100);
        router.routes.insert(150, 0);
        router.routes.insert(151, 0);
        router
            .exe_pids
            .insert(r"C:\Apps\Spotify.exe".into(), vec![150, 151]);

        let (second, warn) = assign_to(
            &mut pool,
            1,
            app(200, "Brave"),
            &session,
            &mut devices,
            &mut router,
        )?;
        assert!(warn.is_none());
        assert_eq!(second.cable_id, 0);
        assert_eq!(router.routes.get(&150), None);
        assert_eq!(router.routes.get(&151), None);
        assert_eq!(router.routes.get(&200), Some(&0));
        assert_eq!(router.resets, vec![150, 151]);

        // Stale PID with no live session matching exe_path surfaces an error.
        router.fail_reset_pids.insert(200);
        assert!(pool.release(1, &mut router).is_err());
        Ok(())
    }
}
