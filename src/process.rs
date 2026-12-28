use crate::{Error, Result};
use signal_hook::consts::{SIGINT, SIGTERM};
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

mod unix;
pub use unix::capture;

#[derive(Clone, Debug)]
pub struct Signals(Arc<AtomicUsize>);
impl Signals {
    pub fn none() -> Self {
        Self(Arc::new(AtomicUsize::new(0)))
    }
    pub fn install() -> io::Result<Self> {
        let signals = Self::none();
        for signal in [SIGINT, SIGTERM] {
            signal_hook::flag::register_usize(signal, signals.0.clone(), signal as usize)?;
        }
        Ok(signals)
    }
    pub fn received(&self) -> Option<i32> {
        let signal = self.0.load(Ordering::Relaxed);
        (signal != 0).then_some(signal as i32)
    }
    pub fn check(&self) -> Result<()> {
        match self.received() {
            Some(signal) => Err(Error::interrupted(signal)),
            None => Ok(()),
        }
    }
    #[cfg(test)]
    pub(crate) fn pending(signal: i32) -> Self {
        Self(Arc::new(AtomicUsize::new(signal as usize)))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum CaptureFailure {
    Timeout,
    OutputLimit,
    Interrupted(i32),
}
#[derive(Debug)]
pub struct Captured {
    pub output: Vec<u8>,
    pub stderr: Vec<u8>,
    pub returncode: Option<i32>,
    pub failure: Option<CaptureFailure>,
}

#[derive(Clone, Copy)]
pub enum CaptureMode {
    Split,
    Merged,
    MergedWithGrace,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use std::time::Duration;

    #[test]
    fn pending_interrupt_cancels_an_owned_child() {
        let mut child = Command::new(std::env::current_exe().unwrap());
        child.arg("--list");
        let captured = capture(
            &mut child,
            Duration::from_secs(5),
            4096,
            &Signals::pending(2),
            CaptureMode::Merged,
        )
        .unwrap();
        assert_eq!(captured.failure, Some(CaptureFailure::Interrupted(2)));
        assert!(captured.returncode.is_some());
    }
}
