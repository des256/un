use compute::store::{Digest, Store};

// SHA-256("") = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
// SHA-256("hello") = 2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824

// [compute::store::Digest::of.1]
#[test]
fn digest_of_empty_is_sha256_of_empty() {
    let digest = Digest::of(&[]);
    let expected = Digest([
        0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f, 0xb9,
        0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b, 0x78, 0x52,
        0xb8, 0x55,
    ]);
    assert_eq!(digest, expected);
}

// [compute::store::Digest::of.1]
#[test]
fn digest_of_hello_is_sha256_of_hello() {
    let digest = Digest::of(b"hello");
    let expected = Digest([
        0x2c, 0xf2, 0x4d, 0xba, 0x5f, 0xb0, 0xa3, 0x0e, 0x26, 0xe8, 0x3b, 0x2a, 0xc5, 0xb9, 0xe2,
        0x9e, 0x1b, 0x16, 0x1e, 0x5c, 0x1f, 0xa7, 0x42, 0x5e, 0x73, 0x04, 0x33, 0x62, 0x93, 0x8b,
        0x98, 0x24,
    ]);
    assert_eq!(digest, expected);
}

// [compute::store::Digest::of.1]
#[test]
fn digest_of_is_deterministic() {
    let data = b"determinism check";
    assert_eq!(Digest::of(data), Digest::of(data));
}

// [compute::store::Digest::of.1]
#[test]
fn digest_of_differs_for_different_inputs() {
    assert_ne!(Digest::of(b"foo"), Digest::of(b"bar"));
}

// [compute::store::Store::put.1]
#[test]
fn store_put_returns_digest_of_bytes() {
    let store = Store::new();
    let data = b"some bytes";
    let digest = store.put(data);
    assert_eq!(digest, Digest::of(data));
}

// [compute::store::Store::put.1]
#[test]
fn store_put_stores_bytes() {
    let store = Store::new();
    let data = b"put stores bytes";
    let digest = store.put(data);
    let retrieved = store.get(digest).unwrap();
    assert_eq!(&*retrieved, data);
}

// [compute::store::Store::put.2]
#[test]
fn store_put_same_bytes_returns_same_digest() {
    let store = Store::new();
    let data = b"repeated bytes";
    let d1 = store.put(data);
    let d2 = store.put(data);
    assert_eq!(d1, d2);
}

// [compute::store::Store::put.2]
#[test]
fn store_put_same_bytes_data_unchanged() {
    let store = Store::new();
    let data = b"idempotency test data";
    store.put(data);
    store.put(data);
    let digest = Digest::of(data);
    let retrieved = store.get(digest).unwrap();
    assert_eq!(&*retrieved, data);
}

// [compute::store::Store::get.1]
#[test]
fn store_get_returns_stored_bytes() {
    let store = Store::new();
    let data = b"hello world";
    let digest = store.put(data);
    let retrieved = store.get(digest).unwrap();
    assert_eq!(&*retrieved, data);
}

// [compute::store::Store::get.1]
#[test]
fn store_get_returns_none_when_not_stored() {
    let store = Store::new();
    let digest = Digest::of(b"not in store");
    assert!(store.get(digest).is_none());
}

// [compute::store::Store::contains.1]
#[test]
fn store_contains_true_after_put() {
    let store = Store::new();
    let data = b"contains test data";
    let digest = store.put(data);
    assert!(store.contains(digest));
}

// [compute::store::Store::contains.1]
#[test]
fn store_contains_false_when_not_stored() {
    let store = Store::new();
    let digest = Digest::of(b"never stored");
    assert!(!store.contains(digest));
}

// [compute::store::Store::contains.1]
#[test]
fn store_contains_consistent_with_get() {
    let store = Store::new();
    let data = b"consistency check";
    let digest = store.put(data);
    assert_eq!(store.contains(digest), store.get(digest).is_some());
    let absent = Digest::of(b"absent data 12345");
    assert_eq!(store.contains(absent), store.get(absent).is_some());
}

// [compute::store::Store.1]
#[test]
fn store_clone_sees_blobs_from_original() {
    let store = Store::new();
    let data = b"shared blob forward";
    let digest = store.put(data);
    let clone = store.clone();
    assert!(clone.contains(digest));
    let retrieved = clone.get(digest).unwrap();
    assert_eq!(&*retrieved, data);
}

// [compute::store::Store.1]
#[test]
fn store_original_sees_blobs_from_clone() {
    let store = Store::new();
    let clone = store.clone();
    let data = b"put in clone";
    let digest = clone.put(data);
    assert!(store.contains(digest));
    let retrieved = store.get(digest).unwrap();
    assert_eq!(&*retrieved, data);
}
