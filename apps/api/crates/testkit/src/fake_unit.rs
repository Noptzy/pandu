use tokio::sync::OwnedMutexGuard;

type Effect = Box<dyn FnOnce() + Send>;

#[derive(Default)]
pub struct FakeUnit {
    effects: Vec<Effect>,
    _guard: Option<OwnedMutexGuard<()>>,
}

impl FakeUnit {
    #[must_use]
    pub fn locked(guard: OwnedMutexGuard<()>) -> Self {
        Self {
            effects: Vec::new(),
            _guard: Some(guard),
        }
    }

    pub fn on_commit(&mut self, effect: impl FnOnce() + Send + 'static) {
        self.effects.push(Box::new(effect));
    }

    pub fn commit(self) {
        for effect in self.effects {
            effect();
        }
    }
}
