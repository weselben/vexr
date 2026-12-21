use std::collections::VecDeque;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, RwLock};

#[derive(Clone)]
pub struct StateKey {
    value: Arc<str>,
    hash: u64,
}

impl StateKey {
    pub fn new(module: impl AsRef<str>, component: impl AsRef<str>, slot: impl AsRef<str>) -> Self {
        let value = format!(
            "{}::{}::{}",
            module.as_ref(),
            component.as_ref(),
            slot.as_ref()
        );
        let mut hasher = Fnv64::default();
        value.hash(&mut hasher);
        Self {
            value: Arc::from(value),
            hash: hasher.finish(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }

    pub fn hash(&self) -> u64 {
        self.hash
    }
}

impl fmt::Debug for StateKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("StateKey")
            .field(&self.value)
            .finish()
    }
}

impl fmt::Display for StateKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.value)
    }
}

impl PartialEq for StateKey {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.value == other.value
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

type Subscriber<T> = Box<dyn Fn(&T) + Send + Sync>;

pub struct Signal<T> {
    value: Arc<RwLock<T>>,
    subscribers: Arc<RwLock<VecDeque<Subscriber<T>>>>,
}

impl<T> Signal<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: Arc::new(RwLock::new(value)),
            subscribers: Arc::new(RwLock::new(VecDeque::new())),
        }
    }

    pub fn set(&self, new_value: T) {
        {
            let mut value = self.value.write().expect("signal lock poisoned");
            *value = new_value;
        }

        let subscribers = self
            .subscribers
            .read()
            .expect("signal subscribers poisoned");
        for subscriber in subscribers.iter() {
            subscriber(&*self.value.read().expect("signal lock poisoned"));
        }
    }

    pub fn subscribe(&self, subscriber: impl Fn(&T) + Send + Sync + 'static) {
        self.subscribers
            .write()
            .expect("signal subscribers poisoned")
            .push_back(Box::new(subscriber));
    }
}

impl<T: Clone> Signal<T> {
    pub fn get(&self) -> T {
        self.value.read().expect("signal lock poisoned").clone()
    }
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            value: Arc::clone(&self.value),
            subscribers: Arc::clone(&self.subscribers),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_key_is_stable_for_the_same_name() {
        let first = StateKey::new("app::counter", "Counter", "count");
        let second = StateKey::new("app::counter", "Counter", "count");

        assert_eq!(first, second);
        assert_eq!(first.hash(), second.hash());
    }

    #[test]
    fn signal_notifies_subscribers() {
        let signal = Signal::new(0_u32);
        let observed = Signal::new(0_u32);
        let observed_in_closure = observed.clone();
        signal.subscribe(move |value| observed_in_closure.set(*value));

        signal.set(1);
        signal.set(2);

        assert_eq!(observed.get(), 2);
    }
}
