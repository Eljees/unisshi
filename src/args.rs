use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "unisshi")]
#[command(version)]
#[command(author = "mustafaelrasheid")]
#[command(
	about = "A personal diary and logging cli app.",
	long_about = None
)]
pub struct Cli {
	#[command(subcommand)]
	pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
	/// Create today's diary report
	Today {
		/// Replace today's report if it already exists
		#[arg(long)]
		overwrite: bool
	},
	/// Append a thought to today's existing report
	Thought,
	/// Revisit unchecked items in today's report
	Recheck,
}
