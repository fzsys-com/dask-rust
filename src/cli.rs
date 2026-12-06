
use clap::Parser;

#[derive(Debug, Clone, Default, Parser)]
#[command(
    name = "dask-rust",
    version,
    about = "Parallel computing and task scheduling — port of Dask (Python)"
)]
pub struct Args {
    /// Subcommand
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Number of workers
    #[arg(short, long, default_value_t = 4)]
    pub workers: usize,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Output in JSON format
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Clone, Parser)]
pub enum Command {
    /// Submit a task
    Submit(SubmitArgs),
    /// Run a map operation
    Map(MapArgs),
    /// Run a reduce operation
    Reduce(ReduceArgs),
    /// Show scheduler info
    Info,
    /// Help
    Help,
}

#[derive(Debug, Clone, Parser)]
pub struct SubmitArgs {
    /// Task type (add, mul, custom)
    pub task: String,
    /// Arguments (comma-separated)
    pub args: String,
}

#[derive(Debug, Clone, Parser)]
pub struct MapArgs {
    /// Function name
    pub func: String,
    /// Input data (comma-separated)
    pub data: String,
}

#[derive(Debug, Clone, Parser)]
pub struct ReduceArgs {
    /// Function name
    pub func: String,
    /// Input data (comma-separated)
    pub data: String,
}
