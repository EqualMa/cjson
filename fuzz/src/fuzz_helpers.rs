use std::num::Wrapping;

use parking_lot::{Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub struct CargoTargetLock {
    counter: Mutex<Wrapping<u8>>,
    lock: RwLock<()>,
}

pub struct CargoTargetLockHoldGuard<'a>(#[expect(unused)] RwLockReadGuard<'a, ()>);

impl CargoTargetLock {
    pub const fn new() -> Self {
        Self {
            counter: Mutex::new(Wrapping(0)),
            lock: RwLock::new(()),
        }
    }

    /// If the counter exceeds max, it will be reset to 0 and `clean` will be run.
    ///
    /// While holding the guard, `clean` will never be run.
    pub fn hold(&self, clean: impl FnOnce()) -> CargoTargetLockHoldGuard<'_> {
        CargoTargetLockHoldGuard(self.hold_impl(clean))
    }
    fn hold_impl(&self, clean: impl FnOnce()) -> RwLockReadGuard<'_, ()> {
        let mut count = self.counter.lock();
        *count += 1;

        // eprintln!("[info] running fuzz compiling {count}");

        if count.0 == 0 {
            // acquire the write lock and clean the target/, then downgrade it to a read lock.
            let lock = self.lock.write();

            clean();

            RwLockWriteGuard::downgrade(lock)
        } else {
            // just read target/
            self.lock.read()
        }
    }
}
