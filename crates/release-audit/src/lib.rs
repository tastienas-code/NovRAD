/// Release audit binary for OmniStudio.
/// 
/// Verifies that all mandatory gates are PASSED at L4 on both reference platforms.
/// 
/// Output format:
/// - `54 / 54 PASSED` (v1.0.0) or
/// - `53 / 54` with named gaps recorded in DEC-0021
/// 
/// Reports:
/// - Evidence level (L0-L4) for each gate
/// - Platform validation (Windows, macOS)
/// - Independent validation status
/// - Named gaps honestly recorded (no waivers)

pub struct AuditResult {
    /// Total number of gates
    pub total: usize,
    /// Number of passed gates
    pub passed: usize,
    /// Whether all mandatory gates passed
    pub all_passed: bool,
    /// Named gaps if not all passed
    pub gaps: Option<Vec<String>>,
}
