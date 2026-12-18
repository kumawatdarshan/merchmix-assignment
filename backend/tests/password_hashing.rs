//! Salt and hashing properties for the argon2id password scheme.
//!
//! `hash_password` returns `(hex digest, salt)` and the salt is stored
//! alongside the digest, so verification always takes both.

mod common;

use assignment::auth::{hash_password, verify_password};
use common::strategies::arbitrary_password;
use proptest::prelude::*;
use rstest::rstest;

const PASSWORD: &str = "Correct-Horse-Battery-9!";

fn hash(password: &str) -> (String, String) {
    hash_password(password).expect("hashing failed")
}

fn verify(password: &str, hash: &str, salt: &str) -> bool {
    verify_password(password, hash, salt).expect("verification failed")
}

#[rstest]
#[case::simple("simple password")]
#[case::unicode("pässwörd ünicode")]
#[case::symbols("!@#$%^&*()_+-=[]{};':\",./<>?")]
#[case::whitespace("   ")]
#[case::empty("")]
fn hash_roundtrips(#[case] password: &str) {
    let (hash, salt) = hash(password);

    assert!(verify(password, &hash, &salt));
    assert!(
        !verify(&format!("{password}x"), &hash, &salt),
        "a different password must not verify"
    );
}

#[rstest]
#[case::simple("same password")]
#[case::unicode("pässwörd")]
fn hashing_is_salted(#[case] password: &str) {
    let (first_hash, first_salt) = hash(password);
    let (second_hash, second_salt) = hash(password);

    assert_ne!(
        first_salt, second_salt,
        "identical passwords must get different salts"
    );
    assert_ne!(first_hash, second_hash);
    assert!(verify(password, &first_hash, &first_salt));
    assert!(verify(password, &second_hash, &second_salt));
}

#[test]
fn verification_uses_the_provided_salt() {
    let (digest, salt) = hash(PASSWORD);
    let (_, other_salt) = hash(PASSWORD);

    assert!(verify(PASSWORD, &digest, &salt));
    assert!(
        !verify(PASSWORD, &digest, &other_salt),
        "verification must not ignore the salt"
    );
}

#[test]
fn stored_hash_is_a_hex_digest_with_a_separate_salt() {
    let (hash, salt) = hash(PASSWORD);

    assert_eq!(hash.len(), 64, "expected a 32-byte hex digest, got {hash}");
    assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(!salt.is_empty());
    assert!(
        !salt.contains('$'),
        "the salt must not be a PHC string: {salt}"
    );
}

#[rstest]
#[case::plain("Sup3rSecret!")]
#[case::unicode("pässwörd")]
fn hash_does_not_contain_the_plaintext(#[case] password: &str) {
    let (hash, _salt) = hash(password);

    assert!(!hash.contains(password));
}

/// Replaces the first character with another valid hex/base64 character.
fn flip_first_char(value: &str) -> String {
    let first = value.chars().next().expect("value is empty");
    let replacement = if first == 'a' { 'b' } else { 'a' };
    format!("{replacement}{}", &value[first.len_utf8()..])
}

#[test]
fn tampered_hash_is_rejected() {
    let (hash, salt) = hash(PASSWORD);
    let tampered = flip_first_char(&hash);

    assert_ne!(tampered, hash);
    assert!(
        !verify(PASSWORD, &tampered, &salt),
        "a tampered hash must not verify"
    );
}

#[test]
fn tampered_salt_is_rejected() {
    let (hash, salt) = hash(PASSWORD);
    let tampered = flip_first_char(&salt);

    // The tampered salt should still be valid base64, but even if it is not,
    // it must never verify.
    assert!(!matches!(
        verify_password(PASSWORD, &hash, &tampered),
        Ok(true)
    ));
}

proptest! {
    // Argon2 is intentionally slow; keep the number of generated cases small.
    #![proptest_config(ProptestConfig::with_cases(8))]

    #[test]
    fn arbitrary_passwords_roundtrip_with_unique_salts(password in arbitrary_password()) {
        let (first_hash, first_salt) = hash_password(&password).expect("hashing failed");
        let (second_hash, second_salt) = hash_password(&password).expect("hashing failed");

        prop_assert!(verify_password(&password, &first_hash, &first_salt).expect("verification failed"));
        prop_assert!(verify_password(&password, &second_hash, &second_salt).expect("verification failed"));
        prop_assert_ne!(first_salt, second_salt);
        prop_assert_ne!(first_hash, second_hash);
    }
}
