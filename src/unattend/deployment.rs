//! The `Microsoft-Windows-Deployment` component:

use super::Commands;
use super::setup::run_synchronous;

component! {
    struct Deployment = "Microsoft-Windows-Deployment" {
        #[serde(
            rename = "RunSynchronous",
            skip_serializing_if = "Commands::is_empty",
            serialize_with = "run_synchronous"
        )]
        run_synchronous: Commands,
    }
}
