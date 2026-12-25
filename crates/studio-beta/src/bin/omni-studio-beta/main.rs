//! OmniStudio v1.0.0 Closed Beta Binary
//! Demonstrates crash reporting, onboarding, and update check features.

use studio_execution::{install_crash_hook, get_security_state, AutosaveResult, recover_from_crash};
use studio_identity::SemanticId;

fn main() {
    // Install crash hook - writes crash-logs/<timestamp>.txt on panic/abort
    install_crash_hook();

    // Show security state
    let state = get_security_state();
    eprintln!("OmniStudio v1.0.0 Beta");
    eprintln!("Security state: active={}, secrets_redaction={}", state.active, state.secrets_redaction);
    eprintln!("Grants: fs={}, net={}", state.filesystem_grants.len(), state.network_grants.len());
    eprintln!("Processes: {:?}", state.tracked_processes.len());

    // Demonstrate autosave
    let autosave_result = studio_execution::autosave(
        &[],
        &[],
        &studio_execution::ConstructedEnvironment {
            variables: vec![],
            sealed: false,
        },
        &Vec::new(),
    );
    eprintln!("Autosave: success={}", autosave_result.success);

    // Demonstrate recover
    let recover_result = studio_execution::recover_from_crash();
    eprintln!("Recover: success={}, from_crash={}", recover_result.success, recover_result.recovery);

    eprintln!();
    eprintln!("OmniStudio Beta - press Enter to exit...");
    let _ = std::io::stdin().read_line(&mut String::new());
}