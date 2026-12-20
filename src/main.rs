//! The egress agent.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use egress::agent::{self, Metrics};
use egress::crd;
use kube::CustomResourceExt;
use sliplib_config::mesh_object::Mesh;
use sliplib_kube::ApiTimeouts;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

/// Well inside the kubelet's default grace period of 30 s.
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Parser)]
#[command(version, about = "The egress agent")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print the CRD of `kind`, as `deploy/` holds it.
    Crd { kind: Kind },
    /// Resolve every `Egress` that names this node, the node named by `NODE_NAME`.
    Run {
        /// Where `/metrics` is served.
        #[arg(long)]
        metrics: SocketAddr,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Kind {
    Egress,
    Mesh,
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Crd { kind } => {
            let crd = match kind {
                Kind::Egress => crd::Egress::crd(),
                Kind::Mesh => Mesh::crd(),
            };
            print!("{}", sliplib_yaml::to_string(&crd)?);
        }
        Command::Run { metrics } => run(metrics)?,
    }
    Ok(())
}

#[tokio::main]
async fn run(listen: SocketAddr) -> Result<()> {
    let timeouts = ApiTimeouts::default();
    sliplib_runtime::init_tracing();
    tracing::info!("{} {}", env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"));
    sliplib_kube::run(
        "egress",
        SHUTDOWN_TIMEOUT,
        timeouts,
        move |agent, shutdown| async move {
            let metrics = Arc::new(Metrics::default());
            let scraped = Arc::clone(&metrics);
            sliplib_runtime::metrics::serve(listen, move || {
                std::future::ready(Ok::<_, Infallible>(scraped.registry()))
            })
            .with_context(|| format!("failed to bind the metrics socket to {listen}"))?;
            agent::run(agent, shutdown, &timeouts, metrics).await
        },
    )
    .await?;
    Ok(())
}
