mod api;
mod auth;
mod cli;
mod models;
mod tui;
mod utils;

use clap::Parser;
use cli::Cli;

#[tokio::main]
async fn main() {
    let args = Cli::parse();

    let result = match args.command {
        cli::Commands::Login { api } => cli::login::handle(&api).await,
        cli::Commands::Whoami => cli::mgmt::whoami().await,
        cli::Commands::Target { org, space } => {
            cli::mgmt::target(org, space).await
        }
        cli::Commands::Apps => cli::apps::handle().await,
        cli::Commands::App { name, json } => {
            cli::mgmt::app_details(&name, json).await
        }
        cli::Commands::Services => cli::mgmt::list_services().await,
        cli::Commands::Push {
            path,
            name,
            memory,
            disk,
            instances,
            buildpacks,
        } => {
            cli::mgmt::push(
                &path,
                name.as_deref(),
                memory,
                disk,
                instances,
                buildpacks.as_deref(),
            )
            .await
        }
        cli::Commands::Scale {
            name,
            instances,
            memory,
            disk,
        } => cli::mgmt::scale(&name, instances, memory, disk).await,
        cli::Commands::Start { name } => cli::mgmt::start(&name).await,
        cli::Commands::Stop { name } => cli::mgmt::stop(&name).await,
        cli::Commands::Restart { name } => cli::mgmt::restart(&name).await,
        cli::Commands::Restage { name } => cli::mgmt::restage(&name).await,
        cli::Commands::Delete { name, force } => {
            cli::mgmt::delete(&name, force).await
        }
        cli::Commands::Logs { name, recent, tail } => {
            cli::mgmt::logs(&name, recent, tail).await
        }
        cli::Commands::Env { name } => cli::mgmt::env(&name).await,
        cli::Commands::SetEnv { name, key, value } => {
            cli::mgmt::set_env(&name, &key, &value).await
        }
        cli::Commands::UnsetEnv { name, key } => {
            cli::mgmt::unset_env(&name, &key).await
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {:#}", e);
        std::process::exit(1);
    }
}
