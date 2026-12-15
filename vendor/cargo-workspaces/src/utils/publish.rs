//! Helper functions useful when publishing (or preparing for publishing) crates.

use clap::Parser;

#[derive(Debug, Parser)]
#[clap(next_help_heading = "REGISTRY OPTIONS")]
pub struct RegistryOpt {
    /// The token to use for accessing the registry
    #[clap(long, forbid_empty_values(true))]
    pub token: Option<String>,

    /// The Cargo registry to use
    #[clap(long, forbid_empty_values(true))]
    pub registry: Option<String>,
}
