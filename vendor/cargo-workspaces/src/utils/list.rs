use clap::Parser;

#[derive(Debug, Parser)]
#[clap(next_help_heading = "LIST OPTIONS")]
pub struct ListPublicOpt {
    /// Show extended information
    #[clap(short, long)]
    pub long: bool,

    /// Show information as a JSON array
    #[clap(long, conflicts_with = "long")]
    pub json: bool,
}

#[derive(Debug, Parser)]
#[clap(next_help_heading = "LIST OPTIONS")]
pub struct ListOpt {
    #[clap(flatten)]
    pub list: ListPublicOpt,

    /// Show private crates that are normally hidden
    #[clap(short, long)]
    pub all: bool,
}
