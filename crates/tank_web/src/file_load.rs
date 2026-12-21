#[derive(Default)]
pub(crate) struct FileLoad {
    generation: u64,
    ready: Option<Result<String, String>>,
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
        true
    }

    pub(crate) fn take(&mut self) -> Option<Result<String, String>> {
        self.ready.take()
    }
}

#[cfg(test)]
mod tests {
    use super::FileLoad;

    #[test]
    fn only_the_current_load_can_be_taken() {
        let mut load = FileLoad::default();
        let first = load.supersede();
        let second = load.supersede();
        assert!(load.complete(second, Ok("second save".into())));
        assert!(!load.complete(first, Err("stale error".into())));
        assert_eq!(load.take(), Some(Ok("second save".into())));

        let pending = load.supersede();
        assert!(load.complete(pending, Ok("pending save".into())));
        load.supersede();
        assert!(!load.complete(pending, Ok("late save".into())));
        assert!(load.take().is_none());
    }
}
