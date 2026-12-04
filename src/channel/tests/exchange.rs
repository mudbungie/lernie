//! **The key exchange is post-quantum first, and a peer without it is still
//! reached** (bl-e800). The seat and the server upgrade separately, so both
//! orders are a handshake this end must complete: a far end that offers only
//! the hybrid group, and one that offers only X25519.

use rustls::NamedGroup;
use rustls::crypto::aws_lc_rs::kx_group::{X25519, X25519MLKEM768};
use rustls::crypto::{CryptoProvider, SupportedKxGroup};
use serde_json::json;
use std::sync::Arc;

use super::{PROTOCOL, answered};
use crate::channel::material::{Whose, read_dir};
use crate::channel::{Channel, tls};
use crate::test_support::server::Server;
use crate::test_support::{Scratch, mint};

/// One ask of a server whose provider offers `only` that key exchange group:
/// the mTLS handshake completes and the answer crosses.
fn answers_a_server_offering(only: &'static dyn SupportedKxGroup) {
    let scratch = Scratch::new();
    mint::material(scratch.path());
    let far = CryptoProvider {
        kx_groups: vec![only],
        ..rustls::crypto::aws_lc_rs::default_provider()
    };
    let _server = Server::offering(
        scratch.path(),
        PROTOCOL,
        vec![vec![answered()]],
        Arc::new(far),
    );
    let held = read_dir(scratch.path(), Whose::Own)
        .expect("readable")
        .expect("provisioned");
    let channel = Channel::open(&held).expect("opened");
    assert_eq!(
        channel.ask(&json!({"op": "workspaces"})),
        Ok(vec![answered()]),
        "a server offering only {:?}",
        only.name()
    );
}

/// What this end offers first is the hybrid group — the order is the
/// preference, and it is read off the one provider every connection takes.
#[test]
fn the_hybrid_post_quantum_group_is_offered_first() {
    assert_eq!(
        tls::provider().kx_groups.first().map(|group| group.name()),
        Some(NamedGroup::X25519MLKEM768)
    );
}

/// A server that will agree nothing but X25519MLKEM768 is reached: this end
/// really offers it, rather than merely listing it.
#[test]
fn a_server_offering_only_the_hybrid_group_is_reached() {
    answers_a_server_offering(X25519MLKEM768);
}

/// A server that has only X25519 — every server before its own upgrade — is
/// reached exactly as before.
#[test]
fn a_server_offering_only_x25519_is_reached() {
    answers_a_server_offering(X25519);
}
