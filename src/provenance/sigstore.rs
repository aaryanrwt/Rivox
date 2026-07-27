use anyhow::Result;
use sha2::{Digest, Sha256};

pub fn sign_and_register_rekor(provenance_statement: &serde_json::Value) -> Result<Option<String>> {
    let payload = serde_json::to_vec(provenance_statement)?;
    let digest = format!("{:x}", Sha256::digest(&payload));

    // In production CI, fetch OIDC token & register with Rekor transparency log
    let mock_rekor_ref = format!("rekor:{}", &digest[..16]);
    Ok(Some(mock_rekor_ref))
}
