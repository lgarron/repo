use crate::utils::{info, Result, VersionOpt};
use cargo_metadata::{CargoOpt, MetadataCommand};
use clap::Parser;

/// Bump version of crates
#[derive(Debug, Parser)]
pub struct Version {
    #[clap(flatten)]
    version: VersionOpt,
}

pub fn run(version: VersionOpt) -> Result {
    let mut cmd = MetadataCommand::new();

    cmd.features(CargoOpt::AllFeatures);
    cmd.no_deps();

    // if let Some(path) = opt.manifest_path {
    //     cmd.manifest_path(path);
    // }

    let metadata = cmd.exec().unwrap();

    version.do_versioning(&metadata)?;

    info!("success", "ok");
    Ok(())
}

impl Version {
    pub fn run(self) -> Result {
        run(self.version)
    }
}
