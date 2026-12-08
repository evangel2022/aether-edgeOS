//! Request handlers: the only place that knows how to answer each IPC method.

use aether_common::{AetherError, ComponentId, Result};
use aether_ipc::{Method, PeerCred, Request};

use crate::daemon::{ServiceAction, State};
use crate::render;

/// Dispatches a request. Authorization for privileged methods has already
/// been enforced by the IPC server layer; this function re-asserts it as
/// defence in depth so that a future refactor cannot silently drop the check.
///
/// AEOS-004 adds a second, independent gate. The privileged rule (`uid == 0`)
/// is unchanged and still evaluated first; a peer that is neither root nor the
/// dedicated ROS runtime group is refused even for read-only methods. This keeps
/// the read-only surface from becoming an unauthenticated interface while
/// letting the non-root ROS runtime observe system state.
pub fn handle(state: &State, req: &Request, cred: PeerCred) -> Result<String> {
    if req.method.is_privileged() && !cred.is_privileged() {
        return Err(AetherError::permission(format!(
            "'{}' requires root (peer uid {})",
            req.method.name(),
            cred.uid
        )));
    }

    if !cred.may_use_readonly() {
        return Err(AetherError::permission(format!(
            "peer uid {} gid {} is not authorized for the Aether IPC surface",
            cred.uid, cred.gid
        )));
    }

    match &req.method {
        Method::Info => Ok(render::info(state)),
        Method::Health => Ok(render::health(state)),
        Method::SystemSnapshot => Ok(render::system_snapshot(state)),
        Method::ProcessList => Ok(render::process_list()),
        Method::DeviceList => Ok(render::device_list()),
        Method::NetworkList => Ok(render::network_list()),
        Method::StorageList => Ok(render::storage_list()),
        Method::ServiceList => Ok(render::service_table(&state.service_statuses())),
        Method::SettingsGet => Ok(render::settings(state)),
        Method::LogTail(n) => Ok(render::log_tail(*n)),
        Method::ServiceStart(name) => {
            state.service_action(ServiceAction::Start, name)?;
            aether_logging::info!(ComponentId::Runtime, "service {} started via IPC (uid {})",
                                  name, cred.uid);
            Ok(render::service_action_result("started", name))
        }
        Method::ServiceStop(name) => {
            state.service_action(ServiceAction::Stop, name)?;
            aether_logging::info!(ComponentId::Runtime, "service {} stopped via IPC (uid {})",
                                  name, cred.uid);
            Ok(render::service_action_result("stopped", name))
        }
        Method::ServiceRestart(name) => {
            state.service_action(ServiceAction::Restart, name)?;
            aether_logging::info!(ComponentId::Runtime, "service {} restarted via IPC (uid {})",
                                  name, cred.uid);
            Ok(render::service_action_result("restarted", name))
        }
    }
}
