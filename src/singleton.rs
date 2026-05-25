use std::sync::{OnceLock, RwLock};

struct SingletonState {
    value: i32,
}

pub struct Singleton(RwLock<SingletonState>);

impl Singleton {

    pub fn get_instance() -> &'static Singleton {
        static INSTANCE: OnceLock<Singleton> = OnceLock::new();
        INSTANCE.get_or_init(|| Singleton::new())
    }

    pub fn value(&self) -> i32 {
        self.data().value
    }

    pub fn set_value(&self, value: i32) {
        self.data_mut().value = value;
    }

    fn new() -> Self {
        Self(RwLock::new(SingletonState { value: 0 }))
    }

    fn data(&self) -> std::sync::RwLockReadGuard<'_, SingletonState> {
        self.0.read().expect("failed to read singleton state")
    }

    fn data_mut(&self) -> std::sync::RwLockWriteGuard<'_, SingletonState> {
        self.0.write().expect("failed to write singleton state")
    }

}
