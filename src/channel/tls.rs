//! **The mTLS half** (REMOTE §1.3, §4): the rustls configuration a seat dials
//! with, built from the material the operator carried here.
//!
//! **Certificates are the entire authentication story.** The server requires a
//! client certificate that chains to the operator CA; this end requires the
//! same of the server and presents its own. There is no password, token or
//! account anywhere in the channel — so there is nothing in it to phish, rotate
//! or leak, and a connection that cannot authenticate gets a **TLS refusal, not
//! a reply**: the handshake fails inside rustls and no byte of the boundary is
//! ever reached.
//!
//! **The provider is named, never defaulted.** `ClientConfig::builder()` reads
//! a process-global default and *panics* when none is installed or when two
//! are — a panic path, which prod does not have. Naming one outright removes
//! the global read and the panic with it, and [`provider`] is the one place
//! it is named: every TLS connection this crate opens, and every one the
//! suite accepts, takes its provider from there.
//!
//! **The key exchange is post-quantum first** (bl-e800, operator ruling
//! 2026-12-03). The provider is `aws-lc-rs` with rustls' `prefer-post-quantum`
//! (`Cargo.toml`), so this end offers the hybrid group X25519MLKEM768 ahead
//! of X25519 and sends a share for each: a server with the hybrid group
//! agrees it, a server with only X25519 agrees X25519, and neither costs a
//! second flight — the seat and the server upgrade in either order. It was
//! `ring` until that ruling; `ring` has no post-quantum group in any version,
//! which is the whole reason the C build `aws-lc-sys` brings is now accepted.
//! The certificates are ML-DSA-87 (yog REMOTE §15.5), which the same provider
//! verifies and signs with; a server still on P-256 is reached the same way.

use std::path::Path;
use std::sync::Arc;

use rustls::crypto::CryptoProvider;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{ClientConfig, RootCertStore};

use super::material::Material;

/// **The one provider**, and so the one statement of which key exchange
/// groups this crate offers and in what order: X25519MLKEM768 first.
pub(crate) fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

/// The seat's end: verify the server against the operator CA, and present this
/// box's own leaf — the certificate that **is** this client's identity.
pub fn client_config(m: &Material) -> Result<Arc<ClientConfig>, String> {
    let (chain, key) = identity(&m.chain, &m.key)?;
    // **The one fault this box can name before it dials** (`super::leaf`). It
    // reads the grade off the leaf already parsed above rather than opening the
    // file again, and it identifies exactly one misconfiguration — it never
    // validates, so nothing rustls would have accepted is refused here.
    if let Some(said) = chain
        .first()
        .and_then(|leaf| super::leaf::refusal(leaf, &m.chain))
    {
        return Err(said);
    }
    let config = ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("tls versions: {e}"))?
        .with_root_certificates(anchors(&m.anchors)?)
        .with_client_auth_cert(chain, key)
        .map_err(|e| format!("{}: client identity: {e}", m.chain.display()))?;
    Ok(Arc::new(config))
}

/// The operator CA as a trust anchor store. Every certificate in the file is an
/// anchor: an operator who put two in meant two.
pub(crate) fn anchors(path: &Path) -> Result<RootCertStore, String> {
    let mut store = RootCertStore::empty();
    for anchor in
        CertificateDer::pem_file_iter(path).map_err(|e| format!("{}: {e}", path.display()))?
    {
        let anchor = anchor.map_err(|e| format!("{}: {e}", path.display()))?;
        store
            .add(anchor)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    if store.is_empty() {
        return Err(format!("{}: no certificate in it", path.display()));
    }
    Ok(store)
}

/// This end's chain and key, read from PEM.
pub(crate) fn identity(
    chain: &Path,
    key: &Path,
) -> Result<(Vec<CertificateDer<'static>>, PrivateKeyDer<'static>), String> {
    let certs: Vec<CertificateDer<'static>> = CertificateDer::pem_file_iter(chain)
        .map_err(|e| format!("{}: {e}", chain.display()))?
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{}: {e}", chain.display()))?;
    if certs.is_empty() {
        return Err(format!("{}: no certificate in it", chain.display()));
    }
    let private =
        PrivateKeyDer::from_pem_file(key).map_err(|e| format!("{}: {e}", key.display()))?;
    Ok((certs, private))
}

#[cfg(test)]
mod tests;
