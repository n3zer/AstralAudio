pub const DEFAULT_MAX_PDC: usize = 16_384;

/// A zero-length line is a pass-through. Storage is sized only at preparation.
#[derive(Default)]
pub(crate) struct DelayLine {
    frames: Vec<[f32; 2]>,
    cursor: usize,
}

impl DelayLine {
    pub(crate) fn new(samples: usize) -> Self {
        Self {
            frames: vec![[0.; 2]; samples],
            cursor: 0,
        }
    }

    pub(crate) fn inherit(&mut self, old: &mut Self) {
        if self.frames.len() == old.frames.len() {
            std::mem::swap(self, old);
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub(crate) fn tick(&mut self, frame: [f32; 2]) -> [f32; 2] {
        let Some(slot) = self.frames.get_mut(self.cursor) else {
            return frame;
        };
        let out = std::mem::replace(slot, frame);
        self.cursor += 1;
        if self.cursor == self.frames.len() {
            self.cursor = 0;
        }
        out
    }
}
