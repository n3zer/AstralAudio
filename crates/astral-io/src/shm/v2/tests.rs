use super::*;

#[test]
fn cable_ids_are_bounded() {
    for index in 0..=u8::MAX {
        assert_eq!(
            CableId::new(index).map(CableId::index),
            (index < 8).then_some(index as usize)
        );
    }
}

#[test]
fn offsets_match_c_assertions() {
    let header = include_str!("../../../../../driver/shared/astral_shm.h");
    macro_rules! fields {
        ($rust:ty, $c:ident, $($field:ident),+) => {
            $(assert!(header.contains(&format!("ASTRAL_FIELD({}, {}, {});",
                stringify!($c), stringify!($field), offset_of!($rust, $field)))));+
        };
    }
    fields!(
        Pool,
        AstralShmV2,
        magic,
        abi_version,
        sample_rate,
        channels,
        frame_capacity,
        cable_count,
        slot_stride,
        mapping_size,
        pool_flags,
        reserved,
        slots
    );
    fields!(
        Slot,
        AstralCableSlot,
        render_write_pos,
        render_read_pos,
        capture_write_pos,
        capture_read_pos,
        heartbeat,
        active_flags,
        xrun_count,
        command,
        render_ack,
        capture_ack,
        render_samples,
        capture_samples
    );
    assert!(header.contains(&format!(
        "#define ASTRAL_SLOT_STRIDE {}u",
        size_of::<Slot>()
    )));
    assert!(header.contains(&format!(
        "#define ASTRAL_MAPPING_SIZE_V2 {}u",
        size_of::<Pool>()
    )));
}

#[cfg(windows)]
mod windows {
    use super::*;
    const A: CableId = CableId(0);
    const B: CableId = CableId(7);

    #[test]
    fn ownership_validation_and_read_only_probe() -> Result<(), ShmError> {
        let _guard = SECTION.lock().map_err(|_| ShmError::Busy)?;
        let server = MockServer::create()?;
        assert!(matches!(MockServer::create(), Err(ShmError::Busy)));
        let pool = server.0.shared();
        for field in [
            &pool.magic,
            &pool.abi_version,
            &pool.sample_rate,
            &pool.channels,
            &pool.frame_capacity,
            &pool.cable_count,
            &pool.slot_stride,
            &pool.mapping_size,
        ] {
            let saved = field.swap(crate::shm::ABI_VERSION, AcqRel);
            assert!(matches!(probe(), Err(ShmError::Incompatible)));
            assert!(matches!(Client::open(), Err(ShmError::Incompatible)));
            field.store(saved, Release);
        }
        assert_eq!(probe()?.pool_flags, SERVER);
        assert_eq!(probe()?.owner_pid, 0);
        let mut client = Client::open()?;
        client.set_enabled(A, true);
        let before = probe()?;
        assert_eq!(before.pool_flags, SERVER | CLIENT);
        assert_eq!(before.owner_pid, std::process::id());
        assert!(matches!(Client::open(), Err(ShmError::Busy)));
        assert_eq!(probe()?, before);
        drop(client);
        assert_eq!(probe()?.pool_flags, SERVER);
        assert_eq!(probe()?.slots[0].command & ENABLED, 0);
        let client = Client::open()?;
        drop(server);
        assert_eq!(probe()?.pool_flags, CLIENT);
        drop(client);
        Ok(())
    }

    #[test]
    fn all_eight_duplex_rings_wrap_and_isolate_xruns() -> Result<(), ShmError> {
        let _guard = SECTION.lock().map_err(|_| ShmError::Busy)?;
        let mut server = MockServer::create()?;
        let mut client = Client::open()?;
        for i in 0..8 {
            let id = CableId(i);
            let s = &server.0.shared().slots[id.index()];
            for cursor in [
                &s.render_write_pos,
                &s.render_read_pos,
                &s.capture_write_pos,
                &s.capture_read_pos,
            ] {
                cursor.0.store(u32::MAX, Release);
            }
            client.set_enabled(id, true);
            let n = f32::from(i) + 1.0;
            assert_eq!(server.write_render_frames(id, &[n, -n, n, n]), 2);
            assert_eq!(server.read_capture_frames(id, &mut []), 0);
            assert_eq!(client.write_capture_frames(id, &[-n, n, n, -n]), 2);
        }
        let queued = probe()?;
        for i in (0..8).rev() {
            let id = CableId(i);
            let slot = &queued.slots[id.index()];
            assert_eq!((slot.render_write_pos, slot.capture_write_pos), (1, 1));
            let n = f32::from(i) + 1.0;
            let mut out = [9.0; 5];
            assert_eq!(client.read_render_frames(id, &mut out), 2);
            assert_eq!(out, [n, -n, n, n, 0.0]);
            assert_eq!(server.read_capture_frames(id, &mut out), 2);
            assert_eq!(out, [-n, n, n, -n, 0.0]);
        }
        let full = [1.0; CAPACITY * CHANNELS + 2];
        assert_eq!(server.write_render_frames(A, &full), CAPACITY);
        assert_eq!(client.write_capture_frames(A, &full), CAPACITY);
        assert_eq!(client.capture_free_frames(A), 0);
        let mut out = [9.0; 2];
        assert_eq!(server.read_capture_frames(B, &mut out), 0);
        assert_eq!(out, [0.0; 2]);
        assert_eq!(
            probe()?.slots.map(|s| s.xrun_count),
            [2, 0, 0, 0, 0, 0, 0, 1]
        );
        Ok(())
    }

    #[test]
    fn disabled_and_rapid_transitions_gate_each_direction() -> Result<(), ShmError> {
        let _guard = SECTION.lock().map_err(|_| ShmError::Busy)?;
        let mut server = MockServer::create()?;
        let mut client = Client::open()?;
        let stale = [1.0, -1.0];
        let fresh = [0.5, -0.5];
        let mut out = stale;
        assert_eq!(server.write_render_frames(A, &stale), 0);
        assert_eq!(client.write_capture_frames(A, &stale), 0);
        assert_eq!(server.read_capture_frames(A, &mut out), 0);
        assert_eq!(out, [0.0; 2]);
        server.0.shared().slots[0]
            .command
            .0
            .store(u32::MAX - 1, Release);
        client.set_enabled(A, true);
        assert_eq!(probe()?.slots[0].command, 1);
        assert_eq!(server.write_render_frames(A, &stale), 1);
        server.read_capture_frames(A, &mut []);
        assert_eq!(client.write_capture_frames(A, &stale), 1);
        client.set_enabled(A, false);
        client.set_enabled(A, true);
        client.set_enabled(A, true);
        out = stale;
        assert_eq!(client.read_render_frames(A, &mut out), 0);
        assert_eq!(out, [0.0; 2]);
        assert_eq!(server.write_render_frames(A, &fresh), 1);
        let s = &probe()?.slots[0];
        assert_eq!((s.command, s.render_ack, s.capture_ack), (5, 5, 1));
        assert_eq!(client.write_capture_frames(A, &stale), 0);
        assert_eq!(client.read_render_frames(A, &mut out), 1);
        assert_eq!(out, fresh);
        assert_eq!(server.read_capture_frames(A, &mut out), 0);
        assert_eq!(out, [0.0; 2]);
        assert_eq!(client.write_capture_frames(A, &fresh), 1);
        assert_eq!(server.read_capture_frames(A, &mut out), 1);
        assert_eq!(out, fresh);

        server.write_render_frames(A, &stale);
        client.write_capture_frames(A, &stale);
        drop(client);
        let mut next = Client::open()?;
        next.set_enabled(A, true);
        assert_eq!(server.read_capture_frames(A, &mut out), 0);
        assert_eq!(out, [0.0; 2]);
        assert_eq!(next.write_capture_frames(A, &fresh), 1);
        assert_eq!(next.read_render_frames(A, &mut out), 0);
        server.write_render_frames(A, &[]);
        assert_eq!(next.read_render_frames(A, &mut out), 0);
        assert_eq!(probe()?.slots[0].xrun_count, 0);
        Ok(())
    }
}
