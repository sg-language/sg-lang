//! What the threads that check one program read and change together (choice 4627).

use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// A value changed through a borrow that is shared, as in a `RefCell`, by more than one thread.
/// It is borrowed for one look or one change at a time.
#[derive(Default)]
pub struct Held<T>(RwLock<T>);

impl<T> Held<T> {
    pub fn new(value: T) -> Held<T> {
        Held(RwLock::new(value))
    }

    pub fn borrow(&self) -> RwLockReadGuard<'_, T> {
        self.0.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn borrow_mut(&self) -> RwLockWriteGuard<'_, T> {
        self.0.write().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn into_inner(self) -> T {
        self.0.into_inner().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<T: Default> Held<T> {
    pub fn take(&self) -> T {
        std::mem::take(&mut *self.borrow_mut())
    }
}
