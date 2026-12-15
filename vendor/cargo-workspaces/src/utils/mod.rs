mod cargo;
mod changable;
mod config;
mod dev_dep_remover;
mod error;
mod git;
mod list;
mod pkg;
mod publish;
mod version;

pub use cargo::{cargo, change_versions};
pub use changable::{ChangeData, ChangeOpt};
pub use config::{read_config, PackageConfig, WorkspaceConfig};
pub(crate) use error::{debug, info};
pub use error::{get_debug, Error};
pub use git::{git, GitOpt};
pub use pkg::{get_pkgs, Pkg};
pub use version::{Bump, VersionOpt};

pub type Result<T = ()> = std::result::Result<T, Error>;

pub const INTERNAL_ERR: &str = "Internal error message. Please create an issue on https://github.com/pksunkara/cargo-workspaces";

pub fn validate_value_containing_name(value: &str) -> std::result::Result<(), String> {
    if !value.contains("%n") {
        return Err("must contain '%n'\n".to_string());
    }

    Ok(())
}
