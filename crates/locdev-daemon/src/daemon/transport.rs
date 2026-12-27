//! Subdomain transport: `locdev-subdomains` reads the project and writes only
//! the plan that was reviewed.

use locdev_core::model::{Project, Stack};
use locdev_core::protocol::{Request, Response};
use locdev_core::transport::TransportPlan;
use locdev_core::{AppError, ErrorCode};
use locdev_subdomains::Inputs;
use tracing::info;

use super::Daemon;

fn error(message: String) -> AppError {
    let conflict = ["already ", "review it again"]
        .iter()
        .any(|part| message.contains(part));
    let code = if conflict {
        ErrorCode::Conflict
    } else {
        ErrorCode::InvalidInput
    };
    AppError::new(code, message)
}

async fn blocking(
    project: Project,
    stack: Stack,
    work: impl FnOnce(&Inputs) -> Result<TransportPlan, String> + Send + 'static,
) -> Result<TransportPlan, AppError> {
    tokio::task::spawn_blocking(move || {
        work(&Inputs {
            root: &project.path,
            stack: &stack,
            rules: &project.subdomains,
        })
    })
    .await
    .map_err(|e| AppError::new(ErrorCode::Internal, e.to_string()))?
    .map_err(error)
}

impl Daemon {
    pub(super) async fn transport_request(&self, request: Request) -> Result<Response, AppError> {
        let plan = match request {
            Request::SubdomainTransport { name, config } => {
                let project = self.project(&name).await?;
                let stack = self.stack_of(&project);
                blocking(project, stack, move |inputs| {
                    locdev_subdomains::plan(inputs, config.as_ref())
                })
                .await?
            }
            Request::SubdomainTransportApply { name, config, hash } => {
                let project = self.project(&name).await?;
                let stack = self.stack_of(&project);
                let plan = blocking(project, stack, move |inputs| {
                    locdev_subdomains::apply(inputs, &config, &hash)
                })
                .await?;
                info!(site = %name, routes = plan.config.routes.len(), "subdomain transport written");
                plan
            }
            _ => unreachable!("not a subdomain transport request"),
        };
        Ok(Response::SubdomainTransport(plan))
    }
}
