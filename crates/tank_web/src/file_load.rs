use std::time::Duration;

// Longer than egui's default maximum click duration (0.8 s), so a held click still lands first.
const POINTER_RELEASE_GRACE: Duration = Duration::from_millis(1000);

#[derive(Default)]
pub(crate) struct FileLoad {
    generation: u64,
    ready: Option<Result<String, String>>,
    pointer_deadline: Option<f64>,
}

impl FileLoad {
    pub(crate) fn supersede(&mut self) -> u64 {
        self.generation += 1;
        self.ready = None;
        self.generation
    }

    pub(crate) fn is_current(&self, generation: u64) -> bool {
        generation == self.generation
    }

    pub(crate) fn complete(&mut self, generation: u64, result: Result<String, String>) -> bool {
        if !self.is_current(generation) {
            return false;
        }
        self.ready = Some(result);
        self.pointer_deadline = None;
        true
    }

    pub(crate) fn take(
        &mut self,
        now: f64,
        primary_down: bool,
        request_repaint_after: impl FnOnce(Duration),
    ) -> Option<Result<String, String>> {
        self.ready.as_ref()?;
        if primary_down {
            // A canceled touch can leave the pointer down without a release event.
            let deadline = self
                .pointer_deadline
                .get_or_insert_with(|| now + POINTER_RELEASE_GRACE.as_secs_f64());
            if now < *deadline {
                request_repaint_after(Duration::from_secs_f64(*deadline - now));
                return None;
            }
        }
        self.ready.take()
    }
}

#[cfg(test)]
mod tests {
    use super::{FileLoad, POINTER_RELEASE_GRACE};
    use std::time::Duration;

    #[test]
    fn only_the_current_load_can_be_taken() {
        let mut load = FileLoad::default();
        let first = load.supersede();
        let second = load.supersede();
        assert!(load.complete(second, Ok("second save".into())));
        assert!(!load.complete(first, Err("stale error".into())));
        assert_eq!(
            load.take(0.0, false, |_| unreachable!()),
            Some(Ok("second save".into()))
        );

        let pending = load.supersede();
        assert!(load.complete(pending, Ok("pending save".into())));
        assert!(load.take(0.0, true, |_| {}).is_none());
        load.supersede();
        assert!(!load.complete(pending, Ok("late save".into())));
        assert!(load.take(1.0, true, |_| unreachable!()).is_none());
    }

    #[test]
    fn ready_load_waits_for_release_or_grace_deadline() {
        let mut load = FileLoad::default();
        for (time, primary_down) in [(0.25, false), (1.0, true)] {
            let generation = load.supersede();
            assert!(load.complete(generation, Ok("save".into())));
            let mut repaint_after = None;
            assert!(load
                .take(0.0, true, |delay| repaint_after = Some(delay))
                .is_none());
            assert_eq!(repaint_after, Some(POINTER_RELEASE_GRACE));
            assert!(load
                .take(0.25, true, |delay| assert_eq!(
                    delay,
                    Duration::from_millis(750)
                ))
                .is_none());
            assert_eq!(
                load.take(time, primary_down, |_| unreachable!()),
                Some(Ok("save".into()))
            );
        }
    }
}
