// The locks of every case: the standard library's, or `parking_lot`'s when the feature `fast` is on. A lock of the
// standard library tells when a thread panicked while it held it, which no program here goes on from.

#[cfg(not(feature = "fast"))]
mod inner {
    use std::sync::{self, MutexGuard, RwLockReadGuard, RwLockWriteGuard};

    #[derive(Default)]
    pub struct Mutex<T>(sync::Mutex<T>);

    impl<T> Mutex<T> {
        pub fn new(value: T) -> Self {
            Self(sync::Mutex::new(value))
        }

        pub fn lock(&self) -> MutexGuard<'_, T> {
            self.0.lock().unwrap()
        }
    }

    pub struct RwLock<T>(sync::RwLock<T>);

    impl<T> RwLock<T> {
        pub fn new(value: T) -> Self {
            Self(sync::RwLock::new(value))
        }

        pub fn read(&self) -> RwLockReadGuard<'_, T> {
            self.0.read().unwrap()
        }

        pub fn write(&self) -> RwLockWriteGuard<'_, T> {
            self.0.write().unwrap()
        }
    }

    #[derive(Default)]
    pub struct Condvar(sync::Condvar);

    impl Condvar {
        // Takes the lock once `holds` is false.
        pub fn lock_while<'a, T>(&self, mutex: &'a Mutex<T>, holds: impl FnMut(&mut T) -> bool) -> MutexGuard<'a, T> {
            self.0.wait_while(mutex.lock(), holds).unwrap()
        }

        pub fn notify_one(&self) {
            self.0.notify_one();
        }
    }
}

#[cfg(feature = "fast")]
mod inner {
    use parking_lot::MutexGuard;
    pub use parking_lot::{Mutex, RwLock};

    #[derive(Default)]
    pub struct Condvar(parking_lot::Condvar);

    impl Condvar {
        // Takes the lock once `holds` is false.
        pub fn lock_while<'a, T>(&self, mutex: &'a Mutex<T>, holds: impl FnMut(&mut T) -> bool) -> MutexGuard<'a, T> {
            let mut guard = mutex.lock();
            self.0.wait_while(&mut guard, holds);
            guard
        }

        pub fn notify_one(&self) {
            self.0.notify_one();
        }
    }
}

pub use inner::{Condvar, Mutex, RwLock};
