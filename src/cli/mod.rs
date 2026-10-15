use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "scout",
    version,
    about = "SCOUT - Local-first developer-native marketing intelligence engine",
    long_about = "SCOUT is a local-first developer-native marketing intelligence engine."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Initialize SCOUT in the current directory.
    Init,

    /// Display SCOUT installation and runtime status.
    Status,

    /// Display the SCOUT version.
    Version,

    /// Run the SCOUT Intercept engine.
    Intercept,

    /// Diagnose persisted SCOUT events or the current local project.
    Diagnose {
    /// Diagnose the current project and local runtime environment.
    #[arg(long)]
    local: bool,

    /// Run an explicit local command and capture its failure evidence.
    #[arg(long)]
    command: Option<String>,
},

    /// Connect SCOUT to Meta and inspect available marketing data.
    Meta {
        /// Meta access token.
        #[arg(long)]
        token: Option<String>,
    },

    /// Inspect a real GitHub issue using the read-only GitHub connector.
    GitHub {
    /// GitHub repository owner.
    #[arg(long)]
    owner: String,

    /// GitHub repository name.
    #[arg(long)]
    repo: String,

    /// GitHub issue number.
    #[arg(long, conflicts_with = "open")]
    issue: Option<u64>,

    #[arg(long)]
    observe_comment: Option<u64>,

    #[arg(long)]
    comment: Option<String>,

    /// Read currently open issues instead of a specific issue.
    #[arg(long, conflicts_with = "issue")]
    open: bool,

    /// Optional GitHub personal access token.
    #[arg(long)]
    token: Option<String>,
},

    /// Inspect a persisted SCOUT event.
    Inspect {
        /// Optional event ID to inspect.
        id: Option<String>,
    },

    /// Run the SCOUT Audit engine.
    Audit,

    /// Inspect persisted SCOUT evidence and provenance.
    Evidence,


    /// Convert SCOUT diagnoses into actionable opportunities.
    Opportunity,

    /// Convert SCOUT opportunities into concrete solution actions.
    Action,

    /// Process SCOUT opportunities through legitimate delivery surfaces.
    Delivery,

    /// Manage the SCOUT Ledger.
    Ledger,

    /// Run the SCOUT Sandbox engine.
    Sandbox,

    /// Run the SCOUT Link engine.
    Link,

    /// Run the SCOUT Forge engine.
    Forge,
}