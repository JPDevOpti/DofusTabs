//! Vigilancia de las ventanas del juego: detecta cambios entre dos lecturas y avisa.
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use dofustabs_core::{GameWindow, PlatformError, PlatformEvent};

#[derive(Debug, Clone, Default)]
pub struct WatchStopper {
    stopped: Arc<(Mutex<bool>, Condvar)>,
}

impl WatchStopper {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stop(&self) {
        let (stopped, waiters) = &*self.stopped;
        *stopped.lock().unwrap_or_else(PoisonError::into_inner) = true;
        waiters.notify_all();
    }

    // Espera interrumpible
    pub(crate) fn wait(&self, timeout: Duration) -> bool {
        let (stopped, waiters) = &*self.stopped;
        let guard = stopped.lock().unwrap_or_else(PoisonError::into_inner);
        let (guard, _) = waiters
            .wait_timeout_while(guard, timeout, |stopped| !*stopped)
            .unwrap_or_else(PoisonError::into_inner);
        *guard
    }
}

// Cambio en el conjunto de ventanas o en algún título
pub(crate) fn windows_changed(previous: &[GameWindow], current: &[GameWindow]) -> bool {
    let known = |window: &GameWindow| {
        previous.iter().any(|other| {
            other.id == window.id && other.pid == window.pid && other.title == window.title
        })
    };
    previous.len() != current.len() || !current.iter().all(known)
}

// Lecturas periódicas hasta que piden parar
pub(crate) fn poll(
    stopper: &WatchStopper,
    interval: Duration,
    mut snapshot: impl FnMut() -> Result<Vec<GameWindow>, PlatformError>,
    mut on_event: impl FnMut(PlatformEvent),
) -> Result<(), PlatformError> {
    let mut known = snapshot()?;
    while !stopper.wait(interval) {
        let current = snapshot()?;
        if windows_changed(&known, &current) {
            known = current;
            on_event(PlatformEvent::WindowsChanged);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::thread;
    use std::time::Instant;

    const LONG: Duration = Duration::from_secs(30);

    fn window(id: &str, pid: u32, title: &str) -> GameWindow {
        GameWindow {
            id: id.to_owned(),
            pid,
            class: "Dofus".to_owned(),
            title: title.to_owned(),
        }
    }

    // Vigilancia sobre lecturas preparadas que para al agotarlas
    fn events_of(snapshots: Vec<Vec<GameWindow>>) -> Vec<PlatformEvent> {
        let stopper = WatchStopper::new();
        let mut pending = VecDeque::from(snapshots);
        let mut last = Vec::new();
        let mut events = Vec::new();
        let outcome = poll(
            &stopper,
            Duration::ZERO,
            || {
                match pending.pop_front() {
                    Some(next) => last = next,
                    None => stopper.stop(),
                }
                Ok(last.clone())
            },
            |event| events.push(event),
        );
        assert_eq!(outcome, Ok(()));
        events
    }

    #[test]
    fn sees_an_added_window() {
        let before = [window("10", 1, "Dofus")];
        let after = [window("10", 1, "Dofus"), window("20", 2, "Dofus")];
        assert!(windows_changed(&before, &after));
        assert!(windows_changed(&[], &before));
    }

    #[test]
    fn sees_a_removed_window() {
        let before = [window("10", 1, "Dofus"), window("20", 2, "Dofus")];
        let after = [window("20", 2, "Dofus")];
        assert!(windows_changed(&before, &after));
        assert!(windows_changed(&after, &[]));
    }

    #[test]
    fn sees_a_changed_title() {
        let before = [window("10", 1, "Dofus 3.1.2.3 - Release")];
        let after = [window("10", 1, "Ana - Feca - 3.1.2.3 - Release")];
        assert!(windows_changed(&before, &after));
    }

    #[test]
    fn sees_a_window_replaced_by_another() {
        let before = [window("10", 1, "Dofus")];
        assert!(windows_changed(&before, &[window("30", 1, "Dofus")]));
        assert!(windows_changed(&before, &[window("10", 7, "Dofus")]));
    }

    #[test]
    fn sees_no_change_in_the_same_windows() {
        let before = [window("10", 1, "Dofus"), window("20", 2, "Ana - Feca")];
        let reordered = [window("20", 2, "Ana - Feca"), window("10", 1, "Dofus")];
        assert!(!windows_changed(&before, &before));
        assert!(!windows_changed(&before, &reordered));
        assert!(!windows_changed(&[], &[]));
    }

    #[test]
    fn reports_each_change_between_two_polls() {
        let one = vec![window("10", 1, "Dofus")];
        let two = vec![window("10", 1, "Dofus"), window("20", 2, "Dofus")];
        let renamed = vec![window("10", 1, "Ana - Feca"), window("20", 2, "Dofus")];
        let events = events_of(vec![
            one.clone(),
            one.clone(),
            two.clone(),
            two,
            renamed,
            one,
        ]);
        assert_eq!(events, [PlatformEvent::WindowsChanged; 3]);
    }

    #[test]
    fn reports_nothing_while_the_windows_stay_the_same() {
        let one = vec![window("10", 1, "Dofus")];
        assert_eq!(events_of(vec![one.clone(), one.clone(), one]), []);
        assert_eq!(events_of(Vec::new()), []);
    }

    #[test]
    fn ends_with_the_error_of_a_failed_poll() {
        let stopper = WatchStopper::new();
        let mut polls = 0;
        let mut events = Vec::new();
        let outcome = poll(
            &stopper,
            Duration::ZERO,
            || {
                polls += 1;
                if polls < 3 {
                    Ok(Vec::new())
                } else {
                    Err(PlatformError::Io("EnumWindows".to_owned()))
                }
            },
            |event| events.push(event),
        );
        assert_eq!(outcome, Err(PlatformError::Io("EnumWindows".to_owned())));
        assert_eq!(events, []);
    }

    #[test]
    fn stops_a_waiting_watch_from_another_thread() {
        let stopper = WatchStopper::new();
        let remote = stopper.clone();
        let started = Instant::now();
        let watcher = thread::spawn(move || poll(&remote, LONG, || Ok(Vec::new()), |_| {}));
        stopper.stop();
        assert_eq!(watcher.join().ok(), Some(Ok(())));
        assert!(started.elapsed() < LONG);
    }

    #[test]
    fn stays_stopped_once_asked() {
        let stopper = WatchStopper::new();
        assert!(!stopper.wait(Duration::ZERO));
        stopper.stop();
        assert!(stopper.wait(LONG));
        assert!(stopper.clone().wait(LONG));
    }
}
