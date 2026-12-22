use vexr_reactive::{Signal, StateKey};

#[test]
fn state_key_contract_is_stable_across_clones() {
    let original = StateKey::new("app::badge", "Badge", "label");
    let cloned = original.clone();

    assert_eq!(original, cloned);
    assert_eq!(original.hash(), cloned.hash());
    assert_eq!(original.as_str(), cloned.as_str());
}

#[test]
fn state_key_contract_is_unique_for_changed_fields() {
    let base = StateKey::new("app", "Badge", "label");
    let changed_slot = StateKey::new("app", "Badge", "value");
    let changed_component = StateKey::new("app", "BadgeText", "label");

    assert_ne!(base, changed_slot);
    assert_ne!(base, changed_component);
}

#[test]
fn signal_contract_notifies_existing_and_future_clones() {
    let signal = Signal::new(Vec::<u32>::new());
    let observed = Signal::new(Vec::<u32>::new());
    let observed_in_closure = observed.clone();

    signal.subscribe(move |value| {
        let mut values = observed_in_closure.get();
        values.extend_from_slice(value);
        observed_in_closure.set(values);
    });

    signal.set(vec![1]);
    signal.clone().set(vec![2]);

    assert_eq!(observed.get(), vec![1, 2]);
}
