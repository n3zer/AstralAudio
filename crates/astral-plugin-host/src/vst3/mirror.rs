use super::{Result, Vst3Error};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicU64, Ordering},
};

const FRAMES: usize = 256;
const CAPACITY: usize = 16;

struct Block {
    generation: u64,
    rate: u32,
    len: usize,
    left: [f32; FRAMES],
    right: [f32; FRAMES],
}

pub(super) struct Feed {
    // Odd generations enable capture. The ring publishes the samples, so
    // the generation is only an independent validity tag.
    generation: AtomicU64,
    reader: Mutex<Consumer<Block>>,
}

pub(super) struct Tap {
    writer: Producer<Block>,
    pub feed: Arc<Feed>,
}
// Producer is Send but not Sync. Only exclusive access can touch the writer.
// Shared references expose only the atomic gate and control-side reader.
unsafe impl Sync for Tap {}

impl Tap {
    pub fn new() -> Self {
        let (writer, reader) = RingBuffer::new(CAPACITY);
        Self {
            writer,
            feed: Arc::new(Feed {
                generation: AtomicU64::new(0),
                reader: Mutex::new(reader),
            }),
        }
    }
    pub fn stop(&mut self) {
        self.feed.generation.fetch_add(2, Ordering::Relaxed);
    }
    pub fn capture(&mut self, rate: u32, left: &[f32], right: &[f32]) {
        let generation = self.feed.generation.load(Ordering::Relaxed);
        if generation & 1 == 0 || left.len().div_ceil(FRAMES) > self.writer.slots() {
            return;
        }
        // Reserve enough space for the whole callback or skip it without waiting.
        for (l, r) in left.chunks(FRAMES).zip(right.chunks(FRAMES)) {
            let mut block = Block {
                generation,
                rate,
                len: l.len(),
                left: [0.; FRAMES],
                right: [0.; FRAMES],
            };
            block.left[..l.len()].copy_from_slice(l);
            block.right[..r.len()].copy_from_slice(r);
            let _ = self.writer.push(block);
        }
    }
}

pub(super) struct Session<'a> {
    generation: &'a AtomicU64,
    reader: MutexGuard<'a, Consumer<Block>>,
}
impl Feed {
    pub fn open(&self) -> Result<Session<'_>> {
        // Only the control thread acquires this guard, once per editor.
        let mut reader = self
            .reader
            .try_lock()
            .map_err(|_| Vst3Error::Call("editor already open"))?;
        while reader.pop().is_ok() {}
        self.generation.fetch_add(1, Ordering::Relaxed);
        Ok(Session {
            generation: &self.generation,
            reader,
        })
    }
}
impl Drop for Session<'_> {
    fn drop(&mut self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
    }
}

pub(super) fn pump(
    session: Option<&mut Session<'_>>,
    rate: u32,
    left: &mut [f32],
    right: &mut [f32],
    mut render: impl FnMut(u32, &mut [f32], &mut [f32]) -> Result<()>,
) -> Result<()> {
    let mut processed = false;
    if let Some(session) = session {
        // Snapshot the backlog so a fast producer cannot starve window messages.
        for _ in 0..session.reader.slots() {
            let Ok(mut block) = session.reader.pop() else {
                break;
            };
            if block.generation != session.generation.load(Ordering::Relaxed) {
                continue;
            }
            for (l, r) in block.left[..block.len]
                .chunks_mut(left.len())
                .zip(block.right[..block.len].chunks_mut(right.len()))
            {
                render(block.rate, l, r)?;
            }
            processed = true;
        }
    }
    if !processed {
        left.fill(0.);
        right.fill(0.);
        render(rate, left, right)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_drains_stereo_and_discards_old_monitor_audio() -> Result<()> {
        let mut tap = Tap::new();
        let feed = Arc::clone(&tap.feed);
        tap.capture(48000, &[1.; 32], &[2.; 32]);
        assert_eq!(tap.writer.slots(), CAPACITY);
        let mut session = feed.open()?;
        let mut left = [9.; 256];
        let mut right = [9.; 256];
        let mut tick = |session: &mut Session<'_>| {
            let mut received = Vec::new();
            pump(Some(session), 48000, &mut left, &mut right, |rate, l, r| {
                received.push((rate, l.to_vec(), r.to_vec()));
                l.fill(42.);
                r.fill(42.);
                Ok(())
            })?;
            Ok::<_, Vst3Error>(received)
        };
        tap.capture(48000, &[0.25; 256], &[-0.75; 256]);
        tap.capture(48000, &[-0.125; 17], &[0.5; 17]);
        assert_eq!(
            tick(&mut session)?,
            [
                (48000, vec![0.25; 256], vec![-0.75; 256]),
                (48000, vec![-0.125; 17], vec![0.5; 17])
            ]
        );
        let silence = [(48000, vec![0.; 256], vec![0.; 256])];
        assert_eq!(tick(&mut session)?, silence);
        for _ in 0..=CAPACITY {
            tap.capture(48000, &[1.; 256], &[-1.; 256]);
        }
        assert_eq!(tap.writer.slots(), 0);
        tap.stop();
        assert_eq!(tick(&mut session)?, silence);
        tap.capture(44100, &[0.5; 64], &[0.75; 64]);
        assert_eq!(
            tick(&mut session)?,
            [(44100, vec![0.5; 64], vec![0.75; 64])]
        );
        tap.capture(44100, &[1.; 32], &[1.; 32]);
        drop(session);
        assert_eq!(tick(&mut feed.open()?)?, silence);
        Ok(())
    }
}
