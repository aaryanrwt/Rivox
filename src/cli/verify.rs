use clap::Args;
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct VerifyArgs {
    /// Path to rivox.toml manifest
    #[arg(short, long, default_value = "rivox.toml")]
    pub manifest_path: PathBuf,

    /// Path to rivox.lock lockfile
    #[arg(short, long, default_value = "rivox.lock")]
    pub lockfile_path: PathBuf,

    /// Enforce Sigstore Rekor transparency log signature verification
    #[arg(long, default_value_t = true)]
    pub check_signatures: bool,
}
