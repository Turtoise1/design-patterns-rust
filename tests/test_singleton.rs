use std::thread;

use design_patterns_rust::singleton::Singleton;

#[test]
fn test_singleton() {
    let mut handles = vec![];

    let s1 = Singleton::get_instance();
    assert_eq!(s1.value(), 0);

    handles.push(thread::spawn(||{
        s1.set_value(42);
    }));

    s1.set_value(3);

    let s2 = Singleton::get_instance();
    assert_eq!(s2.value(), 3);

    handles.push(thread::spawn(||{
        assert_eq!(s2.value(), 42);
    }));

    for handle in handles {
        handle.join().unwrap();
    }
}
