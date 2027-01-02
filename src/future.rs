use core::future::Future;

use crate::SortKey;

/// A lock that can be locked in a way that ensures that multiple locks are always locked in the
/// same order..
pub trait AsyncSortableLock {
    /// The type of the lock guard once locked.
    type Guard;

    /// Gets the sort key of the lock.
    fn sort_key(&self) -> SortKey;
    
    /// Lock this lock.
    ///
    /// This method assumes that lock sorting has already been done.
    /// `lock_all` from `LockGroup` should be used if you want to lock with sorting. 
    fn lock_presorted(&self) -> impl Future<Output = Self::Guard>;
}

/// A group of values that can be locked.
pub trait AsyncLockGroup {
    /// The type of the group once locked.
    type Locked;

    /// Lock all items in the group.
    ///
    /// The locking order will be consistent regardless of the order of the locks within in this
    /// group.
    fn lock_all(self) -> impl Future<Output = Self::Locked>;
}

impl <T: AsyncSortableLock> AsyncLockGroup for (T, ) {
    type Locked = T::Guard;

    fn lock_all(self) -> impl Future<Output = Self::Locked> {
        async move {
            self.0.lock_presorted().await
        }
    }
}


impl <T: AsyncSortableLock> AsyncLockGroup for T {
    type Locked = T::Guard;

    fn lock_all(self) -> impl Future<Output = Self::Locked> {
        async move {
            self.lock_presorted().await
        }
    }
}

impl <T1: AsyncSortableLock, T2: AsyncSortableLock> AsyncLockGroup for (T1, T2) {
    type Locked = (T1::Guard, T2::Guard);

    fn lock_all(self) -> impl Future<Output = Self::Locked> {
        async move {
            let mut locks = [(0, self.0.sort_key()), (1, self.1.sort_key())];

            locks.sort_unstable_by_key(|(_, key)| *key);

            let mut guards = (None, None);

            for (i, _) in locks {
                match i {
                    0 => guards.0 = Some(self.0.lock_presorted().await),
                    1 => guards.1 = Some(self.1.lock_presorted().await),
                    _ => unreachable!(),
                }
            }

            (guards.0.unwrap(), guards.1.unwrap())
        }
    }
}

impl <T1: AsyncSortableLock, T2: AsyncSortableLock, T3: AsyncSortableLock> AsyncLockGroup for (T1, T2, T3) {
    type Locked = (T1::Guard, T2::Guard, T3::Guard);

    async fn lock_all(self) -> Self::Locked {
        let mut locks = [(0, self.0.sort_key()), (1, self.1.sort_key()), (2, self.2.sort_key())];

        locks.sort_unstable_by_key(|(_, key)| *key);

        let mut guards = (None, None, None);

        for (i, _) in locks {
            match i {
                0 => guards.0 = Some(self.0.lock_presorted().await),
                1 => guards.1 = Some(self.1.lock_presorted().await),
                2 => guards.2 = Some(self.2.lock_presorted().await),
                _ => unreachable!(),
            }
        }

        (guards.0.unwrap(), guards.1.unwrap(), guards.2.unwrap())
    }
}

impl <T1: AsyncSortableLock, T2: AsyncSortableLock, T3: AsyncSortableLock, T4: AsyncSortableLock> AsyncLockGroup for (T1, T2, T3, T4) {
    type Locked = (T1::Guard, T2::Guard, T3::Guard, T4::Guard);

    async fn lock_all(self) -> Self::Locked {
        let mut locks = [
            (0, self.0.sort_key()),
            (1, self.1.sort_key()),
            (2, self.2.sort_key()),
            (3, self.3.sort_key())
        ];

        locks.sort_unstable_by_key(|(_, key)| *key);

        let mut guards = (None, None, None, None);

        for (i, _) in locks {
            match i {
                0 => guards.0 = Some(self.0.lock_presorted().await),
                1 => guards.1 = Some(self.1.lock_presorted().await),
                2 => guards.2 = Some(self.2.lock_presorted().await),
                3 => guards.3 = Some(self.3.lock_presorted().await),
                _ => unreachable!(),
            }
        }

        (
            guards.0.unwrap(),
            guards.1.unwrap(),
            guards.2.unwrap(),
            guards.3.unwrap()
        )
    }
}

impl <T1: AsyncSortableLock, T2: AsyncSortableLock, T3: AsyncSortableLock, T4: AsyncSortableLock, T5: AsyncSortableLock> AsyncLockGroup for (T1, T2, T3, T4, T5) {
    type Locked = (T1::Guard, T2::Guard, T3::Guard, T4::Guard, T5::Guard);

    async fn lock_all(self) -> Self::Locked {
        let mut locks = [
            (0, self.0.sort_key()),
            (1, self.1.sort_key()),
            (2, self.2.sort_key()),
            (3, self.3.sort_key()),
            (4, self.4.sort_key()),
        ];

        locks.sort_unstable_by_key(|(_, key)| *key);

        let mut guards = (None, None, None, None, None);

        for (i, _) in locks {
            match i {
                0 => guards.0 = Some(self.0.lock_presorted().await),
                1 => guards.1 = Some(self.1.lock_presorted().await),
                2 => guards.2 = Some(self.2.lock_presorted().await),
                3 => guards.3 = Some(self.3.lock_presorted().await),
                4 => guards.4 = Some(self.4.lock_presorted().await),
                _ => unreachable!(),
            }
        }

        (
            guards.0.unwrap(),
            guards.1.unwrap(),
            guards.2.unwrap(),
            guards.3.unwrap(),
            guards.4.unwrap()
        )
    }
}

impl <T1: AsyncSortableLock, T2: AsyncSortableLock, T3: AsyncSortableLock, T4: AsyncSortableLock, T5: AsyncSortableLock, T6: AsyncSortableLock> AsyncLockGroup for (T1, T2, T3, T4, T5, T6) {
    type Locked = (T1::Guard, T2::Guard, T3::Guard, T4::Guard, T5::Guard, T6::Guard);

    async fn lock_all(self) -> Self::Locked {
        let mut locks = [
            (0, self.0.sort_key()),
            (1, self.1.sort_key()),
            (2, self.2.sort_key()),
            (3, self.3.sort_key()),
            (4, self.4.sort_key()),
            (5, self.5.sort_key())
        ];

        locks.sort_unstable_by_key(|(_, key)| *key);

        let mut guards = (None, None, None, None, None, None);

        for (i, _) in locks {
            match i {
                0 => guards.0 = Some(self.0.lock_presorted().await),
                1 => guards.1 = Some(self.1.lock_presorted().await),
                2 => guards.2 = Some(self.2.lock_presorted().await),
                3 => guards.3 = Some(self.3.lock_presorted().await),
                4 => guards.4 = Some(self.4.lock_presorted().await),
                5 => guards.5 = Some(self.5.lock_presorted().await),
                _ => unreachable!(),
            }
        }

        (
            guards.0.unwrap(),
            guards.1.unwrap(),
            guards.2.unwrap(),
            guards.3.unwrap(),
            guards.4.unwrap(),
            guards.5.unwrap(),
        )
    }
}

impl <
    T1: AsyncSortableLock, T2: AsyncSortableLock, T3: AsyncSortableLock,
    T4: AsyncSortableLock, T5: AsyncSortableLock, T6: AsyncSortableLock,
    T7: AsyncSortableLock> AsyncLockGroup for (T1, T2, T3, T4, T5, T6, T7) {
    type Locked = (T1::Guard, T2::Guard, T3::Guard, T4::Guard, T5::Guard, T6::Guard, T7::Guard);

    async fn lock_all(self) -> Self::Locked {
        let mut locks = [
            (0, self.0.sort_key()),
            (1, self.1.sort_key()),
            (2, self.2.sort_key()),
            (3, self.3.sort_key()),
            (4, self.4.sort_key()),
            (5, self.5.sort_key()),
            (6, self.6.sort_key()),
        ];

        locks.sort_unstable_by_key(|(_, key)| *key);

        let mut guards = (None, None, None, None, None, None, None);

        for (i, _) in locks {
            match i {
                0 => guards.0 = Some(self.0.lock_presorted().await),
                1 => guards.1 = Some(self.1.lock_presorted().await),
                2 => guards.2 = Some(self.2.lock_presorted().await),
                3 => guards.3 = Some(self.3.lock_presorted().await),
                4 => guards.4 = Some(self.4.lock_presorted().await),
                5 => guards.5 = Some(self.5.lock_presorted().await),
                6 => guards.6 = Some(self.6.lock_presorted().await),
                _ => unreachable!(),
            }
        }

        (
            guards.0.unwrap(),
            guards.1.unwrap(),
            guards.2.unwrap(),
            guards.3.unwrap(),
            guards.4.unwrap(),
            guards.5.unwrap(),
            guards.6.unwrap(),
        )
    }
}

impl <
    T1: AsyncSortableLock, T2: AsyncSortableLock, T3: AsyncSortableLock,
    T4: AsyncSortableLock, T5: AsyncSortableLock, T6: AsyncSortableLock,
    T7: AsyncSortableLock, T8: AsyncSortableLock> AsyncLockGroup for (T1, T2, T3, T4, T5, T6, T7, T8) {
    type Locked = (T1::Guard, T2::Guard, T3::Guard, T4::Guard, T5::Guard, T6::Guard, T7::Guard, T8::Guard);

    async fn lock_all(self) -> Self::Locked {
        let mut locks = [
            (0, self.0.sort_key()),
            (1, self.1.sort_key()),
            (2, self.2.sort_key()),
            (3, self.3.sort_key()),
            (4, self.4.sort_key()),
            (5, self.5.sort_key()),
            (6, self.6.sort_key()),
            (7, self.7.sort_key()),
        ];

        locks.sort_unstable_by_key(|(_, key)| *key);

        let mut guards = (None, None, None, None, None, None, None, None);

        for (i, _) in locks {
            match i {
                0 => guards.0 = Some(self.0.lock_presorted().await),
                1 => guards.1 = Some(self.1.lock_presorted().await),
                2 => guards.2 = Some(self.2.lock_presorted().await),
                3 => guards.3 = Some(self.3.lock_presorted().await),
                4 => guards.4 = Some(self.4.lock_presorted().await),
                5 => guards.5 = Some(self.5.lock_presorted().await),
                6 => guards.6 = Some(self.6.lock_presorted().await),
                7 => guards.7 = Some(self.7.lock_presorted().await),
                _ => unreachable!(),
            }
        }

        (
            guards.0.unwrap(),
            guards.1.unwrap(),
            guards.2.unwrap(),
            guards.3.unwrap(),
            guards.4.unwrap(),
            guards.5.unwrap(),
            guards.6.unwrap(),
            guards.7.unwrap(),
        )
    }
}

impl <
    T1: AsyncSortableLock, T2: AsyncSortableLock, T3: AsyncSortableLock,
    T4: AsyncSortableLock, T5: AsyncSortableLock, T6: AsyncSortableLock,
    T7: AsyncSortableLock, T8: AsyncSortableLock, T9: AsyncSortableLock> AsyncLockGroup for (T1, T2, T3, T4, T5, T6, T7, T8, T9) {
    type Locked = (T1::Guard, T2::Guard, T3::Guard, T4::Guard, T5::Guard, T6::Guard, T7::Guard, T8::Guard, T9::Guard);

    async fn lock_all(self) -> Self::Locked {
        let mut locks = [
            (0, self.0.sort_key()),
            (1, self.1.sort_key()),
            (2, self.2.sort_key()),
            (3, self.3.sort_key()),
            (4, self.4.sort_key()),
            (5, self.5.sort_key()),
            (6, self.6.sort_key()),
            (7, self.7.sort_key()),
            (8, self.8.sort_key()),
        ];

        locks.sort_unstable_by_key(|(_, key)| *key);

        let mut guards = (None, None, None, None, None, None, None, None, None);

        for (i, _) in locks {
            match i {
                0 => guards.0 = Some(self.0.lock_presorted().await),
                1 => guards.1 = Some(self.1.lock_presorted().await),
                2 => guards.2 = Some(self.2.lock_presorted().await),
                3 => guards.3 = Some(self.3.lock_presorted().await),
                4 => guards.4 = Some(self.4.lock_presorted().await),
                5 => guards.5 = Some(self.5.lock_presorted().await),
                6 => guards.6 = Some(self.6.lock_presorted().await),
                7 => guards.7 = Some(self.7.lock_presorted().await),
                8 => guards.8 = Some(self.8.lock_presorted().await),
                _ => unreachable!(),
            }
        }

        (
            guards.0.unwrap(),
            guards.1.unwrap(),
            guards.2.unwrap(),
            guards.3.unwrap(),
            guards.4.unwrap(),
            guards.5.unwrap(),
            guards.6.unwrap(),
            guards.7.unwrap(),
            guards.8.unwrap(),
        )
    }
}

impl <
    T1: AsyncSortableLock, T2: AsyncSortableLock, T3: AsyncSortableLock,
    T4: AsyncSortableLock, T5: AsyncSortableLock, T6: AsyncSortableLock,
    T7: AsyncSortableLock, T8: AsyncSortableLock, T9: AsyncSortableLock,
    T10: AsyncSortableLock> AsyncLockGroup for (T1, T2, T3, T4, T5, T6, T7, T8, T9, T10) {
    type Locked = (T1::Guard, T2::Guard, T3::Guard, T4::Guard, T5::Guard, T6::Guard, T7::Guard, T8::Guard, T9::Guard, T10::Guard);

    async fn lock_all(self) -> Self::Locked {
        let mut locks = [
            (0, self.0.sort_key()),
            (1, self.1.sort_key()),
            (2, self.2.sort_key()),
            (3, self.3.sort_key()),
            (4, self.4.sort_key()),
            (5, self.5.sort_key()),
            (6, self.6.sort_key()),
            (7, self.7.sort_key()),
            (8, self.8.sort_key()),
            (9, self.9.sort_key()),
        ];

        locks.sort_unstable_by_key(|(_, key)| *key);

        let mut guards = (None, None, None, None, None, None, None, None, None, None);

        for (i, _) in locks {
            match i {
                0 => guards.0 = Some(self.0.lock_presorted().await),
                1 => guards.1 = Some(self.1.lock_presorted().await),
                2 => guards.2 = Some(self.2.lock_presorted().await),
                3 => guards.3 = Some(self.3.lock_presorted().await),
                4 => guards.4 = Some(self.4.lock_presorted().await),
                5 => guards.5 = Some(self.5.lock_presorted().await),
                6 => guards.6 = Some(self.6.lock_presorted().await),
                7 => guards.7 = Some(self.7.lock_presorted().await),
                8 => guards.8 = Some(self.8.lock_presorted().await),
                9 => guards.9 = Some(self.9.lock_presorted().await),
                _ => unreachable!(),
            }
        }

        (
            guards.0.unwrap(),
            guards.1.unwrap(),
            guards.2.unwrap(),
            guards.3.unwrap(),
            guards.4.unwrap(),
            guards.5.unwrap(),
            guards.6.unwrap(),
            guards.7.unwrap(),
            guards.8.unwrap(),
            guards.9.unwrap(),
        )
    }
}


