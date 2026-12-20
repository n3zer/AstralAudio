use super::{ChainError, FxChain};
use arc_swap::ArcSwapOption;
use rtrb::{Consumer, Producer, PushError, RingBuffer};
use std::sync::Arc;

type Chain = Arc<FxChain>;

/// Flush edits and collect retired chains on each UI tick.
pub struct ChainControl {
    publisher: ChainPublisher,
    ready: Producer<Chain>,
    retired: Consumer<Chain>,
}

#[derive(Clone)]
pub struct ChainPublisher {
    pending: Arc<ArcSwapOption<FxChain>>,
    config: (u32, usize),
}

/// Move this back to the control thread for destruction after stopping the stream.
pub struct AudioChain {
    pub(super) handoff: Handoff<Chain>,
}

pub(super) struct Handoff<T> {
    pub(super) active: T,
    ready: Consumer<T>,
    retired: Producer<T>,
    deferred: Option<T>,
}

impl ChainControl {
    pub fn new(initial: FxChain) -> (Self, AudioChain) {
        let config = (initial.sample_rate, initial.dry_left.len());
        let (send, receive, handoff) = Handoff::new(Arc::new(initial));
        (
            Self {
                publisher: ChainPublisher::new(config),
                ready: send,
                retired: receive,
            },
            AudioChain { handoff },
        )
    }

    pub fn publisher(&self) -> ChainPublisher {
        self.publisher.clone()
    }

    pub fn collect_retired(&mut self) -> Option<Chain> {
        self.retired.pop().ok()
    }
}

impl ChainPublisher {
    pub(crate) fn new(config: (u32, usize)) -> Self {
        Self {
            pending: Arc::new(ArcSwapOption::empty()),
            config,
        }
    }

    pub(crate) fn take(&self) -> Option<Chain> {
        self.pending.swap(None)
    }

    /// Multiple control threads may publish. Superseded edits are freed here.
    pub fn publish(&self, mut next: Chain) -> Result<(), ChainError> {
        if (next.sample_rate, next.dry_left.len()) != self.config {
            return Err(ChainError::Incompatible);
        }
        // No other owner can create a new reference after this check.
        Arc::get_mut(&mut next).ok_or(ChainError::Shared)?;
        self.pending.store(Some(next));
        Ok(())
    }
}

impl ChainControl {
    pub fn flush(&mut self) {
        // ArcSwap may initialize thread-local storage, so only the UI touches it.
        if !self.ready.is_full()
            && let Some(next) = self.publisher.take()
        {
            // Only this producer can fill the queue.
            debug_assert!(!self.ready.is_full());
            let _ = self.ready.push(next);
        }
    }
}

impl<T> Handoff<T> {
    pub(super) fn new(active: T) -> (Producer<T>, Consumer<T>, Self) {
        let (send, ready) = RingBuffer::new(1);
        let (retired, receive) = RingBuffer::new(1);
        (
            send,
            receive,
            Self {
                active,
                ready,
                retired,
                deferred: None,
            },
        )
    }

    pub(super) fn update(&mut self) {
        self.update_with(|_, _| {});
    }

    pub(super) fn update_with(&mut self, activate: impl FnOnce(&mut T, &mut T)) {
        if !self.retired.is_full() {
            let old = self.deferred.take().or_else(|| {
                self.ready.pop().ok().map(|mut next| {
                    activate(&mut self.active, &mut next);
                    std::mem::replace(&mut self.active, next)
                })
            });
            // Preserve ownership even if a return fails. Never drop a PushError here.
            if let Some(chain) = old
                && let Err(PushError::Full(chain)) = self.retired.push(chain)
            {
                self.deferred = Some(chain);
            }
        }
    }
}

impl AudioChain {
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) -> Result<(), ChainError> {
        self.handoff.update();
        Arc::get_mut(&mut self.handoff.active)
            .ok_or(ChainError::Shared)?
            .process(left, right)
    }
}
