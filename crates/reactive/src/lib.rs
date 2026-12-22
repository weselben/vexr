use std::collections::VecDeque;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex, RwLock};

#[derive(Clone)]
pub struct StateKey {
    module: Arc<str>,
    component: Arc<str>,
    slot: Arc<str>,
    encoded: Arc<str>,
    hash: u64,
}

impl StateKey {
    pub fn new(module: impl AsRef<str>, component: impl AsRef<str>, slot: impl AsRef<str>) -> Self {
        let module = Arc::from(module.as_ref());
        let component = Arc::from(component.as_ref());
        let slot = Arc::from(slot.as_ref());
        let encoded: Arc<str> = Arc::from(encode(&module, &component, &slot).as_str());
        let mut hasher = Fnv64::default();
        encoded.hash(&mut hasher);

        Self {
            module,
            component,
            slot,
            encoded,
            hash: hasher.finish(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.encoded
    }

    pub fn hash(&self) -> u64 {
        self.hash
    }
}

fn encode(module: &str, component: &str, slot: &str) -> String {
    format!(
        "{:016x}{}{:016x}{}{:016x}{}",
        module.len(),
        module,
        component.len(),
        component,
        slot.len(),
        slot
    )
}

impl fmt::Debug for StateKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("StateKey")
            .field(&self.encoded)
            .finish()
    }
}

impl fmt::Display for StateKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}::{}::{}",
            self.module, self.component, self.slot
        )
    }
}

impl PartialEq for StateKey {
    fn eq(&self, other: &Self) -> bool {
        self.module == other.module && self.component == other.component && self.slot == other.slot
    }
}

impl Eq for StateKey {}

impl Hash for StateKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.hash);
    }
}

struct Fnv64 {
    state: u64,
}

impl Default for Fnv64 {
    fn default() -> Self {
        Self {
            state: 0xcbf2_9ce4_8422_2325,
        }
    }
}

impl Hasher for Fnv64 {
    fn finish(&self) -> u64 {
        self.state
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.state ^= u64::from(*byte);
            self.state = self.state.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
}

type Subscriber<T> = Arc<dyn Fn(&Arc<T>) + Send + Sync>;

struct NotificationState<T> {
    active: bool,
    pending: VecDeque<Arc<T>>,
}

pub struct Signal<T> {
    value: Arc<RwLock<Arc<T>>>,
    notifications: Arc<Mutex<NotificationState<T>>>,
    subscribers: Arc<RwLock<VecDeque<Subscriber<T>>>>,
}

impl<T> Signal<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: Arc::new(RwLock::new(Arc::new(value))),
            notifications: Arc::new(Mutex::new(NotificationState {
                active: false,
                pending: VecDeque::new(),
            })),
            subscribers: Arc::new(RwLock::new(VecDeque::new())),
        }
    }

    pub fn set(&self, new_value: T) {
        let value = Arc::new(new_value);
        let old_value: Option<Arc<T>>;
        let mut dispatch_value: Option<Arc<T>>;

        {
            let mut notifications = self.notifications.lock().expect("notifications poisoned");
            let mut current = self.value.write().expect("signal lock poisoned");
            old_value = Some(std::mem::replace(&mut *current, Arc::clone(&value)));

            if notifications.active {
                notifications.pending.push_back(value);
                dispatch_value = None;
            } else if let Some(next_value) = notifications.pending.pop_front() {
                notifications.pending.push_back(value);
                notifications.active = true;
                dispatch_value = Some(next_value);
            } else {
                notifications.active = true;
                dispatch_value = Some(value);
            }
        }

        let owns_dispatch = dispatch_value.is_some();

        if let Err(payload) = catch_unwind(AssertUnwindSafe(|| drop(old_value))) {
            if owns_dispatch {
                let mut notifications = self.notifications.lock().expect("notifications poisoned");

                if let Some(value) = dispatch_value.take() {
                    notifications.pending.push_front(value);
                }

                notifications.active = false;
                drop(notifications);
            }

            resume_unwind(payload);
        }

        if let Some(value) = dispatch_value {
            self.notify(value);
        }
    }

    fn notify(&self, value: Arc<T>) {
        let mut pending_value = value;
        loop {
            let subscribers: Vec<_> = {
                let subscribers = self
                    .subscribers
                    .read()
                    .expect("signal subscribers poisoned");
                subscribers.iter().cloned().collect()
            };

            for subscriber in subscribers {
                let result = catch_unwind(AssertUnwindSafe(|| subscriber(&pending_value)));

                if let Err(payload) = result {
                    let destructor_payload =
                        catch_unwind(AssertUnwindSafe(|| drop(pending_value))).err();
                    let mut notifications =
                        self.notifications.lock().expect("notifications poisoned");
                    notifications.active = false;
                    drop(notifications);

                    if let Some(destructor_payload) = destructor_payload {
                        resume_unwind(destructor_payload);
                    }

                    resume_unwind(payload);
                }
            }

            let mut notifications = self.notifications.lock().expect("notifications poisoned");
            match notifications.pending.pop_front() {
                Some(next_value) => {
                    drop(notifications);
                    let result = catch_unwind(AssertUnwindSafe(|| drop(pending_value)));

                    if let Err(payload) = result {
                        let mut notifications =
                            self.notifications.lock().expect("notifications poisoned");
                        notifications.pending.push_front(next_value);
                        notifications.active = false;
                        drop(notifications);
                        resume_unwind(payload);
                    }

                    pending_value = next_value;
                }
                None => {
                    notifications.active = false;
                    break;
                }
            }
        }
    }

    fn claim_pending(&self) -> Option<Arc<T>> {
        let mut notifications = self.notifications.lock().expect("notifications poisoned");

        if notifications.active {
            return None;
        }

        match notifications.pending.pop_front() {
            Some(value) => {
                notifications.active = true;
                Some(value)
            }
            None => None,
        }
    }

    pub fn subscribe(&self, subscriber: impl Fn(&Arc<T>) + Send + Sync + 'static) {
        self.subscribers
            .write()
            .expect("signal subscribers poisoned")
            .push_back(Arc::new(subscriber));
        if let Some(value) = self.claim_pending() {
            self.notify(value);
        }
    }
}

impl<T: Clone> Signal<T> {
    /// Returns the committed value without running subscriber callbacks.
    pub fn get(&self) -> T {
        let value = self.value.read().expect("signal lock poisoned").clone();
        T::clone(value.as_ref())
    }

    /// Returns the committed value and synchronously drains queued
    /// notifications when the caller is the first reader to recover them.
    ///
    /// Unlike [`Signal::get`], this method can fail if a notification
    /// subscriber panics.
    pub fn get_recovering_notifications(&self) -> T {
        if let Some(value) = self.claim_pending() {
            self.notify(value);
        }

        self.get()
    }
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            value: Arc::clone(&self.value),
            notifications: Arc::clone(&self.notifications),
            subscribers: Arc::clone(&self.subscribers),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn state_key_is_stable_for_the_same_name() {
        let first = StateKey::new("app::counter", "Counter", "count");
        let second = StateKey::new("app::counter", "Counter", "count");

        assert_eq!(first, second);
        assert_eq!(first.hash(), second.hash());
    }

    #[test]
    fn state_key_fields_do_not_collide() {
        let first = StateKey::new("app::counter", "Counter", "count");
        let second = StateKey::new("app", "counter::Counter", "count");

        assert_ne!(first, second);
        assert_ne!(first.hash(), second.hash());
    }

    #[test]
    fn signal_notifies_subscribers() {
        let signal = Signal::new(0_u32);
        let observed = Signal::new(0_u32);
        let observed_in_closure = observed.clone();
        signal.subscribe(move |value| observed_in_closure.set((**value) + 1));

        signal.set(1);
        signal.set(2);

        assert_eq!(observed.get(), 3);
    }

    #[test]
    fn notification_releases_signal_locks() {
        let signal = Signal::new(0_u32);
        let signal_in_callback = signal.clone();

        signal.subscribe(move |_value| {
            let _ = signal_in_callback.get();
            let subscriber_signal = signal_in_callback.clone();
            subscriber_signal.subscribe(|_| {});
        });

        signal.set(1);
    }

    #[test]
    fn concurrent_sets_keep_their_subscription_order() {
        let signal = Signal::new(0_u32);
        let observed = Signal::new(Vec::<u32>::new());
        signal.subscribe({
            let observed = observed.clone();
            move |value| {
                let mut values = observed.get();
                values.push(**value);
                observed.set(values);
            }
        });
        let setters = (0..4)
            .map(|_| {
                let signal = signal.clone();
                std::thread::spawn(move || {
                    for _ in 0..16 {
                        signal.set(1_u32);
                    }
                })
            })
            .collect::<Vec<_>>();

        for thread in setters {
            thread.join().expect("observer thread");
        }

        assert_eq!(observed.get(), vec![1; 64]);
    }

    #[test]
    fn recovery_reclaims_dispatch_ownership_before_notifying() {
        let signal = Signal::new(0_u32);
        let signal_for_callback = signal.clone();
        let saw_active = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let saw_active_in_callback = saw_active.clone();

        signal.subscribe(move |_| {
            saw_active_in_callback.store(
                signal_for_callback
                    .notifications
                    .lock()
                    .expect("lock")
                    .active,
                std::sync::atomic::Ordering::SeqCst,
            );
        });

        let signal_for_panicking_callback = signal.clone();
        signal.subscribe(move |value| {
            if **value == 1 {
                signal_for_panicking_callback.set(2);
                panic!("subscriber panic");
            }
        });

        assert!(catch_unwind(AssertUnwindSafe(|| signal.set(1))).is_err());
        signal.set(3);

        assert!(saw_active.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[test]
    fn replaced_value_drops_after_runtime_locks_release() {
        #[derive(Clone, Default)]
        struct ReentrantDrop {
            signal: Arc<Mutex<Option<Signal<ReentrantDrop>>>>,
        }

        impl Drop for ReentrantDrop {
            fn drop(&mut self) {
                if let Some(signal) = self.signal.lock().expect("holder lock").as_ref() {
                    assert!(signal.value.try_write().is_ok());
                    assert!(signal.notifications.try_lock().is_ok());
                }
            }
        }

        let holder = Arc::new(Mutex::new(None));
        let signal = Signal::new(ReentrantDrop {
            signal: holder.clone(),
        });
        *holder.lock().expect("holder lock") = Some(signal.clone());

        signal.set(ReentrantDrop {
            signal: holder.clone(),
        });

        let retained_signal = holder.lock().expect("holder lock").take();
        drop(retained_signal);
    }

    #[test]
    fn queued_setter_destructor_panic_preserves_dispatch_ownership() {
        #[derive(Clone)]
        struct Payload {
            id: u32,
            panic_on_drop: bool,
        }

        impl Drop for Payload {
            fn drop(&mut self) {
                if self.panic_on_drop {
                    panic!("payload destructor panic");
                }
            }
        }

        let signal = Signal::new(Payload {
            id: 1,
            panic_on_drop: false,
        });
        *signal.value.write().expect("signal lock") = Arc::new(Payload {
            id: 2,
            panic_on_drop: true,
        });
        signal
            .notifications
            .lock()
            .expect("notifications lock")
            .active = true;

        let queued = catch_unwind(AssertUnwindSafe(|| {
            signal.set(Payload {
                id: 3,
                panic_on_drop: false,
            });
        }));

        assert!(queued.is_err());

        let notifications = signal.notifications.lock().expect("notifications lock");
        assert!(notifications.active);
        assert_eq!(notifications.pending.front().map(|value| value.id), Some(3));
    }

    #[test]
    fn claimed_dispatch_destructor_panic_preserves_notification() {
        #[derive(Clone)]
        struct Payload {
            id: u32,
            panic_on_drop: Arc<std::sync::atomic::AtomicBool>,
        }

        impl Drop for Payload {
            fn drop(&mut self) {
                if self.panic_on_drop.load(std::sync::atomic::Ordering::SeqCst) {
                    panic!("payload destructor panic");
                }
            }
        }

        let signal = Signal::new(Payload {
            id: 1,
            panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        });
        let observed = Arc::new(Mutex::new(Vec::<u32>::new()));
        let observed_in_callback = observed.clone();
        signal.subscribe(move |value| {
            observed_in_callback
                .lock()
                .expect("observed lock")
                .push(value.id);
        });

        signal
            .value
            .read()
            .expect("signal lock")
            .panic_on_drop
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let claimed = catch_unwind(AssertUnwindSafe(|| {
            signal.set(Payload {
                id: 2,
                panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            });
        }));
        assert!(claimed.is_err());
        assert!(
            !signal
                .notifications
                .lock()
                .expect("notifications lock")
                .active
        );

        signal.set(Payload {
            id: 3,
            panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        });

        assert_eq!(*observed.lock().expect("observed lock"), vec![2, 3]);
    }

    #[test]
    fn drain_destructor_panic_preserves_next_notification() {
        #[derive(Clone)]
        struct Payload {
            id: u32,
            panic_on_drop: Arc<std::sync::atomic::AtomicBool>,
        }

        impl Drop for Payload {
            fn drop(&mut self) {
                if self.panic_on_drop.load(std::sync::atomic::Ordering::SeqCst) {
                    panic!("payload destructor panic");
                }
            }
        }

        let signal = Signal::new(Payload {
            id: 0,
            panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        });
        let observed = Arc::new(Mutex::new(Vec::<u32>::new()));
        let observed_in_callback = observed.clone();
        let signal_in_callback = signal.clone();

        signal.subscribe(move |value| {
            observed_in_callback
                .lock()
                .expect("observed lock")
                .push(value.id);

            if value.id == 1 {
                signal_in_callback.set(Payload {
                    id: 2,
                    panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                });
                value
                    .panic_on_drop
                    .store(true, std::sync::atomic::Ordering::SeqCst);
            }
        });

        let drained = catch_unwind(AssertUnwindSafe(|| {
            signal.set(Payload {
                id: 1,
                panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            });
        }));
        assert!(drained.is_err());
        assert!(
            !signal
                .notifications
                .lock()
                .expect("notifications lock")
                .active
        );

        signal.set(Payload {
            id: 3,
            panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        });

        assert_eq!(*observed.lock().expect("observed lock"), vec![1, 2, 3]);
    }

    #[test]
    fn subscriber_panic_releases_notification_ownership_and_preserves_queue() {
        let signal = Signal::new(0_u32);
        let observed = Signal::new(Vec::<u32>::new());
        let observed_in_callback = observed.clone();
        let signal_in_callback = signal.clone();

        signal.subscribe(move |value| match **value {
            1 => {
                signal_in_callback.set(2);
                panic!("subscriber panic");
            }
            value => {
                let mut values = observed_in_callback.get();
                values.push(value);
                observed_in_callback.set(values);
            }
        });

        let result = catch_unwind(AssertUnwindSafe(|| signal.set(1)));
        assert!(result.is_err());

        signal.set(3);

        assert_eq!(observed.get(), vec![2, 3]);
    }

    #[test]
    fn subscriber_panic_recovers_queued_updates_after_pending_drop() {
        #[derive(Clone)]
        struct Payload {
            id: u32,
            panic_on_drop: Arc<std::sync::atomic::AtomicBool>,
        }

        impl Drop for Payload {
            fn drop(&mut self) {
                if self.panic_on_drop.load(std::sync::atomic::Ordering::SeqCst) {
                    panic!("payload destructor panic");
                }
            }
        }

        let signal = Signal::new(Payload {
            id: 0,
            panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        });
        let observed = Arc::new(Mutex::new(Vec::<u32>::new()));
        let observed_in_callback = observed.clone();
        let signal_in_callback = signal.clone();

        signal.subscribe(move |value| {
            observed_in_callback
                .lock()
                .expect("observed lock")
                .push(value.id);

            if value.id == 1 {
                signal_in_callback.set(Payload {
                    id: 2,
                    panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                });
                value
                    .panic_on_drop
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                panic!("subscriber panic");
            }
        });

        let result = catch_unwind(AssertUnwindSafe(|| {
            signal.set(Payload {
                id: 1,
                panic_on_drop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            });
        }));
        assert!(result.is_err());

        let current = signal.get();
        assert_eq!(current.id, 2);
        assert_eq!(*observed.lock().expect("observed lock"), vec![1]);

        let recovered = signal.get_recovering_notifications();
        assert_eq!(recovered.id, 2);
        assert_eq!(*observed.lock().expect("observed lock"), vec![1, 2]);
    }

    #[test]
    fn get_clones_without_holding_the_value_lock() {
        struct ReentrantClone {
            signal: Arc<Mutex<Option<Signal<ReentrantClone>>>>,
        }

        impl Clone for ReentrantClone {
            fn clone(&self) -> Self {
                if let Some(signal) = self.signal.lock().expect("holder lock").as_ref() {
                    signal.set(ReentrantClone {
                        signal: self.signal.clone(),
                    });
                }

                Self {
                    signal: self.signal.clone(),
                }
            }
        }

        let holder = Arc::new(Mutex::new(None));
        let signal = Signal::new(ReentrantClone {
            signal: holder.clone(),
        });
        *holder.lock().expect("holder lock") = Some(signal.clone());

        let value = signal.get();
        assert!(holder.lock().expect("holder lock").is_some());
        let _ = value;
    }

    #[test]
    fn get_drains_pending_notifications_before_cloning_value() {
        struct TrackedClone {
            id: u32,
            events: Arc<Mutex<Vec<&'static str>>>,
        }

        impl Clone for TrackedClone {
            fn clone(&self) -> Self {
                self.events.lock().expect("events lock").push("clone");
                Self {
                    id: self.id,
                    events: self.events.clone(),
                }
            }
        }

        let events = Arc::new(Mutex::new(Vec::<&'static str>::new()));
        let signal = Signal::new(TrackedClone {
            id: 0,
            events: events.clone(),
        });
        let observed = events.clone();
        let signal_in_callback = signal.clone();

        signal.subscribe(move |value| {
            observed.lock().expect("events lock").push("notify");

            if value.id == 1 {
                signal_in_callback.set(TrackedClone {
                    id: 2,
                    events: value.events.clone(),
                });
            }

            if value.id != 0 {
                panic!("subscriber panic");
            }
        });

        let result = catch_unwind(AssertUnwindSafe(|| {
            signal.set(TrackedClone {
                id: 1,
                events: events.clone(),
            });
        }));
        assert!(result.is_err());
        events
            .lock()
            .expect("events lock")
            .retain(|event| *event != "notify");

        let result = catch_unwind(AssertUnwindSafe(|| signal.get_recovering_notifications()));
        assert!(result.is_err());
        assert!(!events.lock().expect("events lock").contains(&"clone"));
    }

    #[test]
    fn notifications_allow_same_signal_reentrancy() {
        let signal = Signal::new(0_u32);
        let signal_in_callback = signal.clone();
        let observed = Arc::new(Mutex::new(Vec::<u32>::new()));
        let observed_in_callback = observed.clone();

        signal.subscribe(move |value| {
            let value = **value;
            observed_in_callback
                .lock()
                .expect("observed lock")
                .push(value);

            if value == 0 {
                let _ = signal_in_callback.get();
                signal_in_callback.subscribe(|_| {});
                signal_in_callback.set(1);
            }
        });

        signal.set(0);

        assert_eq!(*observed.lock().expect("observed lock"), vec![0, 1]);
    }
}
