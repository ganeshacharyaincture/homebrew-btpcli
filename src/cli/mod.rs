pub mod apps;
pub mod login;
pub mod mgmt;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "btpcli")]
#[command(about = "SAP BTP Cloud Foundry management CLI", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Authenticate with SAP BTP via SSO")]
    Login {
        #[arg(
            long,
            help = "API endpoint URL (e.g., https://api.cf.eu10.hana.ondemand.com)"
        )]
        api: String,
    },

    #[command(about = "Show current user, org, and space")]
    Whoami,

    #[command(about = "Target an org and space")]
    Target {
        #[arg(short, long, help = "Org name or GUID")]
        org: Option<String>,

        #[arg(short, long, help = "Space name or GUID")]
        space: Option<String>,
    },

    #[command(about = "List deployed applications")]
    Apps,

    #[command(about = "Show app details")]
    App {
        #[arg(help = "App name or GUID")]
        name: String,

        #[arg(long, help = "Output as JSON")]
        json: bool,
    },

    #[command(about = "List service instances")]
    Services,

    #[command(about = "Push an application")]
    Push {
        #[arg(short, long, help = "Path to application directory or zip")]
        path: String,

        #[arg(short, long, help = "Application name")]
        name: Option<String>,

        #[arg(short, long, help = "Memory in MB")]
        memory: Option<i32>,

        #[arg(short = 'd', long, help = "Disk in MB")]
        disk: Option<i32>,

        #[arg(short = 'i', long = "instances", help = "Number of instances")]
        instances: Option<i32>,

        #[arg(long, help = "Buildpacks (comma-separated)")]
        buildpacks: Option<String>,
    },

    #[command(about = "Scale an application")]
    Scale {
        #[arg(help = "App name or GUID")]
        name: String,

        #[arg(short, long, help = "Number of instances")]
        instances: Option<i32>,

        #[arg(short, long, help = "Memory in MB")]
        memory: Option<i32>,

        #[arg(short = 'd', long, help = "Disk in MB")]
        disk: Option<i32>,
    },

    #[command(about = "Start an application")]
    Start {
        #[arg(help = "App name or GUID")]
        name: String,
    },

    #[command(about = "Stop an application")]
    Stop {
        #[arg(help = "App name or GUID")]
        name: String,
    },

    #[command(about = "Restart an application")]
    Restart {
        #[arg(help = "App name or GUID")]
        name: String,
    },

    #[command(about = "Restage an application")]
    Restage {
        #[arg(help = "App name or GUID")]
        name: String,
    },

    #[command(about = "Delete an application")]
    Delete {
        #[arg(help = "App name or GUID")]
        name: String,

        #[arg(short, long, help = "Force deletion without confirmation")]
        force: bool,
    },

    #[command(about = "Stream or view application logs")]
    Logs {
        #[arg(help = "App name or GUID")]
        name: String,

        #[arg(long, help = "Show recent logs")]
        recent: bool,

        #[arg(long, help = "Tail (stream) logs")]
        tail: bool,
    },

    #[command(about = "Show application environment variables")]
    Env {
        #[arg(help = "App name or GUID")]
        name: String,
    },

    #[command(about = "Set an environment variable")]
    SetEnv {
        #[arg(help = "App name or GUID")]
        name: String,

        #[arg(help = "Variable name")]
        key: String,

        #[arg(help = "Variable value")]
        value: String,
    },

    #[command(about = "Unset an environment variable")]
    UnsetEnv {
        #[arg(help = "App name or GUID")]
        name: String,

        #[arg(help = "Variable name")]
        key: String,
    },
}
