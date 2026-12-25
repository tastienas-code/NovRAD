//! Minimal binary for OmniStudio v1.0.0 Closed Beta.
//! Demonstrates key features: crash reporting, onboarding, update check.

use studio_execution::{install_crash_hook, get_security_state, AutosaveResult, recover_from_crash};
use studio_identity::SemanticId;

fn main() {
    // Install crash hook - will write crash-logs/<timestamp>.txt on panic/abort
    install_crash_hook();

    // Show security state
    let state = get_security_state();
    eprintln!("OmniStudio v1.0.0");
    eprintln!("Security state: active={}, secrets_redaction={}", state.active, state.secrets_redaction);
    eprintln!(" filesystem_grants: {:?}", state.filesystem_grants.len());
    eprintln!(" network_grants: {:?}", state.network_grants.len());
    eprintln!(" tracked_processes: {:?}", state.tracked_processes.len());

    // Demonstrate autosave/recover
    let autosave_result = studio_execution::autosave(
        &[],
        &[],
        &studio_execution::ConstructedEnvironment {
            variables: vec![],
            sealed: false,
        },
        &[],
    );
    eprintln!("Autosave result: success={}", autosave_result.success);

    // Demonstrate recover_from_crash
    let recover_result = studio_execution::recover_from_crash();
    eprintln!("Recover result: success={}, recovery={}", recover_result.success, recover_result.recovery);

    eprintln!();
    eprintln!("OmniStudio closed beta binary - press Enter to exit...");
    let _ = std::io::stdin().read_line(&mut String::new());
}